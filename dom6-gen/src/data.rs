use crate::model::{ModFile, Nation};
use std::path::Path;

const BASE_NATIONS_TOML: &str = include_str!("../data/base_nations.toml");
const DOMINIONS_ENHANCED_TOML: &str = include_str!("../data/dominions_enhanced.toml");

pub fn load_base_nations() -> Vec<Nation> {
    let mod_file: ModFile =
        toml::from_str(BASE_NATIONS_TOML).expect("embedded base nations TOML should be valid");
    mod_file.nations
}

pub fn load_dominions_enhanced() -> Vec<Nation> {
    let mod_file: ModFile =
        toml::from_str(DOMINIONS_ENHANCED_TOML).expect("embedded DE nations TOML should be valid");
    mod_file.nations
}

pub fn parse_mod_content(content: &str) -> Result<ModFile, String> {
    let mod_file: ModFile = toml::from_str(content)
        .map_err(|e| format!("Failed to parse mod content: {}", e))?;
    Ok(mod_file)
}

pub fn load_mod_file(path: &Path) -> Result<ModFile, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read mod file '{}': {}", path.display(), e))?;
    let mod_file: ModFile = toml::from_str(&content)
        .map_err(|e| format!("Failed to parse mod file '{}': {}", path.display(), e))?;
    Ok(mod_file)
}
