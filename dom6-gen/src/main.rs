use clap::Parser;
use dom6_gen::data::{load_base_nations, load_mod_file};
use dom6_gen::format::format_assignments;
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig, Nation};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "dom6-gen", about = "Dominions 6 random nation generator")]
struct Cli {
    /// Player names
    #[arg(long, num_args = 1..)]
    players: Option<Vec<String>>,

    /// Number of players (used if --players not given)
    #[arg(long)]
    num_players: Option<usize>,

    /// Eras to include (early, middle, late). Defaults to all.
    #[arg(long, value_delimiter = ',')]
    era: Option<Vec<String>>,

    /// Nations to ban
    #[arg(long, num_args = 1..)]
    ban: Option<Vec<String>>,

    /// Mod file paths to load
    #[arg(long = "mod", num_args = 1..)]
    mods: Option<Vec<PathBuf>>,

    /// Max aquatic nations per player
    #[arg(long)]
    max_aquatic: Option<u32>,

    /// Max underground nations per player
    #[arg(long)]
    max_underground: Option<u32>,

    /// Max special (aquatic + underground) nations per player
    #[arg(long)]
    max_special: Option<u32>,

    /// Run in interactive mode
    #[arg(long, short)]
    interactive: bool,
}

fn prompt(msg: &str) -> String {
    eprint!("{}", msg);
    io::stderr().flush().unwrap();
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line).unwrap();
    line.trim().to_string()
}

fn parse_eras(era_strs: &[String]) -> Result<Vec<Era>, String> {
    era_strs
        .iter()
        .map(|s| match s.to_lowercase().as_str() {
            "early" | "ea" => Ok(Era::Early),
            "middle" | "ma" => Ok(Era::Middle),
            "late" | "la" => Ok(Era::Late),
            "all" => Err("__all__".into()),
            other => Err(format!("Unknown era: '{}'. Use early, middle, late, or all.", other)),
        })
        .collect::<Result<Vec<_>, String>>()
        .or_else(|e| {
            if e == "__all__" {
                Ok(vec![Era::Early, Era::Middle, Era::Late])
            } else {
                Err(e)
            }
        })
}

fn run_interactive_mode() -> Result<(), String> {
    let mut nations = load_base_nations();

    // Mods
    let mod_input = prompt("Load mod files? Enter paths comma-separated (or press Enter to skip): ");
    if !mod_input.is_empty() {
        for path_str in mod_input.split(',') {
            let path = PathBuf::from(path_str.trim());
            let mod_file = load_mod_file(&path)?;
            eprintln!("Loaded mod: {} ({} nations)", mod_file.name, mod_file.nations.len());
            nations.extend(mod_file.nations);
        }
    }

    // Eras
    let era_input = prompt("Which eras? (early/middle/late/all) [all]: ");
    let eras = if era_input.is_empty() || era_input.eq_ignore_ascii_case("all") {
        vec![Era::Early, Era::Middle, Era::Late]
    } else {
        parse_eras(&era_input.split(',').map(|s| s.trim().to_string()).collect::<Vec<_>>())?
    };
    let single_era = eras.len() == 1;

    // Players
    let player_input = prompt("Enter player names comma-separated, or a number for count: ");
    let players = match player_input.parse::<usize>() {
        Ok(count) => (1..=count).map(|i| format!("Player {}", i)).collect(),
        Err(_) => player_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>(),
    };
    if players.is_empty() {
        return Err("No players specified.".into());
    }

    // Show available nations and prompt for bans
    let available: Vec<&Nation> = nations
        .iter()
        .filter(|n| eras.contains(&n.era))
        .collect();
    eprintln!("\nAvailable nations ({}):", available.len());
    for nation in &available {
        let mut tags = Vec::new();
        if nation.aquatic {
            tags.push("aquatic");
        }
        if nation.underground {
            tags.push("underground");
        }
        let tag_str = if tags.is_empty() {
            String::new()
        } else {
            format!(" [{}]", tags.join(", "))
        };
        if single_era {
            eprintln!("  {}{}", nation.name, tag_str);
        } else {
            eprintln!("  {} ({}){}", nation.name, nation.era, tag_str);
        }
    }

    let ban_input = prompt("\nBan nations? Enter names comma-separated (or press Enter to skip): ");
    let bans: Vec<String> = if ban_input.is_empty() {
        vec![]
    } else {
        ban_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    };

    // Constraints
    let aq_input = prompt("Max aquatic per player? (Enter to skip): ");
    let max_aquatic = aq_input.parse::<u32>().ok();

    let ug_input = prompt("Max underground per player? (Enter to skip): ");
    let max_underground = ug_input.parse::<u32>().ok();

    let sp_input = prompt("Max special (aquatic+underground) per player? (Enter to skip): ");
    let max_special = sp_input.parse::<u32>().ok();

    let config = GeneratorConfig {
        players,
        eras,
        bans,
        max_aquatic,
        max_underground,
        max_special,
    };

    let gen = Generator::new(nations, config);
    let assignments = gen.generate()?;
    println!("{}", format_assignments(&assignments, single_era));

    Ok(())
}

fn run_flag_mode(cli: Cli) -> Result<(), String> {
    // Load nations
    let mut nations = load_base_nations();

    if let Some(mod_paths) = &cli.mods {
        for path in mod_paths {
            let mod_file = load_mod_file(path)?;
            eprintln!("Loaded mod: {} ({} nations)", mod_file.name, mod_file.nations.len());
            nations.extend(mod_file.nations);
        }
    }

    // Parse eras
    let eras = match &cli.era {
        Some(era_strs) => parse_eras(era_strs)?,
        None => vec![Era::Early, Era::Middle, Era::Late],
    };
    let single_era = eras.len() == 1;

    // Determine players
    let players = match (&cli.players, cli.num_players) {
        (Some(names), _) => names.clone(),
        (None, Some(count)) => (1..=count).map(|i| format!("Player {}", i)).collect(),
        (None, None) => return Err("Specify --players or --num-players.".into()),
    };

    let config = GeneratorConfig {
        players,
        eras,
        bans: cli.ban.unwrap_or_default(),
        max_aquatic: cli.max_aquatic,
        max_underground: cli.max_underground,
        max_special: cli.max_special,
    };

    let gen = Generator::new(nations, config);
    let assignments = gen.generate()?;
    println!("{}", format_assignments(&assignments, single_era));

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    if cli.interactive || (cli.players.is_none() && cli.num_players.is_none() && cli.era.is_none())
    {
        if let Err(e) = run_interactive_mode() {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
        return;
    }

    if let Err(e) = run_flag_mode(cli) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
