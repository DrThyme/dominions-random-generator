use dom6_gen::format::format_assignments;
use dom6_gen::model::{Assignment, Era, Nation};

#[test]
fn test_format_single_era_no_suffix() {
    let assignments = vec![Assignment {
        player: "Alice".into(),
        nations: vec![Nation {
            name: "Ermor".into(),
            era: Era::Early,
            aquatic: false,
            underground: false,
        }],
    }];
    let output = format_assignments(&assignments, true);
    assert!(output.contains("Ermor"));
    assert!(!output.contains("(EA)"));
}

#[test]
fn test_format_multi_era_has_suffix() {
    let assignments = vec![Assignment {
        player: "Alice".into(),
        nations: vec![
            Nation {
                name: "Ermor".into(),
                era: Era::Early,
                aquatic: false,
                underground: false,
            },
            Nation {
                name: "Ulm".into(),
                era: Era::Middle,
                aquatic: false,
                underground: false,
            },
        ],
    }];
    let output = format_assignments(&assignments, false);
    assert!(output.contains("Ermor (EA)"));
    assert!(output.contains("Ulm (MA)"));
}

#[test]
fn test_format_contains_player_names() {
    let assignments = vec![
        Assignment {
            player: "Alice".into(),
            nations: vec![],
        },
        Assignment {
            player: "Bob".into(),
            nations: vec![],
        },
    ];
    let output = format_assignments(&assignments, true);
    assert!(output.contains("**Alice**"));
    assert!(output.contains("**Bob**"));
}

#[test]
fn test_format_has_header() {
    let assignments = vec![Assignment {
        player: "Alice".into(),
        nations: vec![],
    }];
    let output = format_assignments(&assignments, true);
    assert!(output.contains("## Dom6 Random Nations"));
}
