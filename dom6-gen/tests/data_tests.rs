use dom6_gen::data::{load_base_nations, load_mod_file, parse_mod_content};
use dom6_gen::model::Era;
use std::path::Path;

#[test]
fn test_base_nations_load() {
    let nations = load_base_nations();
    assert!(!nations.is_empty(), "Base nations should not be empty");
}

#[test]
fn test_base_nations_have_all_eras() {
    let nations = load_base_nations();
    let has_early = nations.iter().any(|n| n.era == Era::Early);
    let has_middle = nations.iter().any(|n| n.era == Era::Middle);
    let has_late = nations.iter().any(|n| n.era == Era::Late);
    assert!(has_early, "Should have Early Age nations");
    assert!(has_middle, "Should have Middle Age nations");
    assert!(has_late, "Should have Late Age nations");
}

#[test]
fn test_base_nations_have_aquatic() {
    let nations = load_base_nations();
    let aquatic_count = nations.iter().filter(|n| n.aquatic).count();
    assert!(aquatic_count > 0, "Should have aquatic nations");
}

#[test]
fn test_base_nations_have_underground() {
    let nations = load_base_nations();
    let underground_count = nations.iter().filter(|n| n.underground).count();
    assert!(underground_count > 0, "Should have underground nations");
}

#[test]
fn test_no_duplicate_nations() {
    let nations = load_base_nations();
    let mut seen = std::collections::HashSet::new();
    for nation in &nations {
        let key = (nation.name.clone(), nation.era);
        assert!(seen.insert(key.clone()), "Duplicate nation: {} ({:?})", nation.name, nation.era);
    }
}

#[test]
fn test_dominions_enhanced_loads() {
    let mod_file = load_mod_file(Path::new("data/dominions_enhanced.toml")).unwrap();
    assert_eq!(mod_file.name, "Dominions Enhanced");
    assert!(!mod_file.nations.is_empty());
}

#[test]
fn test_parse_mod_content() {
    let toml = r#"
name = "Test Mod"

[[nations]]
name = "TestNation"
era = "early"
aquatic = true
underground = false
"#;
    let mod_file = parse_mod_content(toml).unwrap();
    assert_eq!(mod_file.name, "Test Mod");
    assert_eq!(mod_file.nations.len(), 1);
    assert_eq!(mod_file.nations[0].name, "TestNation");
    assert!(mod_file.nations[0].aquatic);
}

#[test]
fn test_parse_mod_content_invalid() {
    let result = parse_mod_content("this is not valid toml [[[");
    assert!(result.is_err());
}
