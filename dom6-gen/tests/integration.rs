use dom6_gen::data::load_base_nations;
use dom6_gen::format::format_assignments;
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig};

#[test]
fn test_full_early_age_generation() {
    let nations = load_base_nations();
    let ea_count = nations.iter().filter(|n| n.era == Era::Early).count();

    // Find a player count that divides evenly
    let num_players = if ea_count % 5 == 0 {
        5
    } else if ea_count % 3 == 0 {
        3
    } else {
        panic!(
            "EA nation count {} doesn't divide by 3 or 5 — update test with bans",
            ea_count
        );
    };

    let config = GeneratorConfig {
        players: (1..=num_players)
            .map(|i| format!("Player {}", i))
            .collect(),
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: Some(2),
        max_underground: Some(1),
        max_special: Some(2),
    };

    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    assert_eq!(assignments.len(), num_players);
    for a in &assignments {
        assert_eq!(a.nations.len(), ea_count / num_players);
        let aq = a.nations.iter().filter(|n| n.aquatic).count();
        let ug = a.nations.iter().filter(|n| n.underground).count();
        let sp = a.nations.iter().filter(|n| n.is_special()).count();
        assert!(aq <= 2, "Aquatic constraint violated for {}", a.player);
        assert!(ug <= 1, "Underground constraint violated for {}", a.player);
        assert!(sp <= 2, "Special constraint violated for {}", a.player);
    }

    let output = format_assignments(&assignments, true);
    assert!(output.contains("## Dom6 Random Nations"));
    assert!(output.contains("**Player 1**"));
}
