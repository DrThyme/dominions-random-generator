use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig, Nation};

fn make_nations(count: usize) -> Vec<Nation> {
    (0..count)
        .map(|i| Nation {
            name: format!("Nation{}", i),
            era: Era::Early,
            aquatic: false,
            underground: false,
        })
        .collect()
}

fn make_aquatic(name: &str) -> Nation {
    Nation {
        name: name.to_string(),
        era: Era::Early,
        aquatic: true,
        underground: false,
    }
}

fn make_underground(name: &str) -> Nation {
    Nation {
        name: name.to_string(),
        era: Era::Early,
        aquatic: false,
        underground: true,
    }
}

#[test]
fn test_valid_config() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_ok());
}

#[test]
fn test_uneven_distribution_fails() {
    let nations = make_nations(7);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let result = gen.validate();
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("evenly"));
}

#[test]
fn test_bans_reduce_pool() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec!["Nation0".into()],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let result = gen.validate();
    assert!(result.is_err()); // 5 nations / 2 players is not even
}

#[test]
fn test_era_filter() {
    let mut nations = make_nations(4); // all Early
    nations.push(Nation {
        name: "MiddleNation".into(),
        era: Era::Middle,
        aquatic: false,
        underground: false,
    });
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_ok()); // only 4 Early nations, 4/2=2
}

#[test]
fn test_zero_players_fails() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec![],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_err());
}

#[test]
fn test_empty_pool_fails() {
    let nations = make_nations(0);
    let config = GeneratorConfig {
        players: vec!["Alice".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    assert!(gen.validate().is_err());
}

#[test]
fn test_generate_assigns_all_nations() {
    let nations = make_nations(6);
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    assert_eq!(assignments.len(), 2);
    assert_eq!(assignments[0].nations.len(), 3);
    assert_eq!(assignments[1].nations.len(), 3);

    let all_assigned: Vec<&str> = assignments
        .iter()
        .flat_map(|a| a.nations.iter().map(|n| n.name.as_str()))
        .collect();
    assert_eq!(all_assigned.len(), 6);
}

#[test]
fn test_generate_respects_max_aquatic() {
    let mut nations = make_nations(4);
    nations.push(make_aquatic("Aqua1"));
    nations.push(make_aquatic("Aqua2"));
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: Some(1),
        max_underground: None,
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    for assignment in &assignments {
        let aquatic_count = assignment.nations.iter().filter(|n| n.aquatic).count();
        assert!(
            aquatic_count <= 1,
            "Player {} got {} aquatic nations, expected <= 1",
            assignment.player,
            aquatic_count,
        );
    }
}

#[test]
fn test_generate_respects_max_underground() {
    let mut nations = make_nations(4);
    nations.push(make_underground("Cave1"));
    nations.push(make_underground("Cave2"));
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: Some(1),
        max_special: None,
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    for assignment in &assignments {
        let ug_count = assignment.nations.iter().filter(|n| n.underground).count();
        assert!(
            ug_count <= 1,
            "Player {} got {} underground nations, expected <= 1",
            assignment.player,
            ug_count,
        );
    }
}

#[test]
fn test_generate_respects_max_special() {
    let mut nations = make_nations(4);
    nations.push(make_aquatic("Aqua1"));
    nations.push(make_underground("Cave1"));
    let config = GeneratorConfig {
        players: vec!["Alice".into(), "Bob".into()],
        eras: vec![Era::Early],
        bans: vec![],
        max_aquatic: None,
        max_underground: None,
        max_special: Some(1),
    };
    let gen = Generator::new(nations, config);
    let assignments = gen.generate().unwrap();

    for assignment in &assignments {
        let special_count = assignment.nations.iter().filter(|n| n.is_special()).count();
        assert!(
            special_count <= 1,
            "Player {} got {} special nations, expected <= 1",
            assignment.player,
            special_count,
        );
    }
}
