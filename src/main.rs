use clap::Parser;
use dom6_gen::data::{load_base_nations, load_mod_file};
use dom6_gen::format::format_assignments;
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig};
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
        // Interactive mode (Task 7)
        eprintln!("Interactive mode not yet implemented. Use flags — see --help.");
        std::process::exit(1);
    }

    if let Err(e) = run_flag_mode(cli) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
