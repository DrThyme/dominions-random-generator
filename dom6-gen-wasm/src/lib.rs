use wasm_bindgen::prelude::*;

use dom6_gen::data::{load_base_nations, load_dominions_enhanced, parse_mod_content};
use dom6_gen::generator::Generator;
use dom6_gen::model::{Era, GeneratorConfig};

#[wasm_bindgen]
pub fn get_base_nations() -> String {
    let nations = load_base_nations();
    serde_json::to_string(&nations).unwrap()
}

#[wasm_bindgen]
pub fn get_dominions_enhanced() -> String {
    let nations = load_dominions_enhanced();
    serde_json::to_string(&nations).unwrap()
}

#[wasm_bindgen]
pub fn parse_mod_file(toml_content: &str) -> String {
    match parse_mod_content(toml_content) {
        Ok(mod_file) => {
            let result = serde_json::json!({ "ok": mod_file.nations });
            serde_json::to_string(&result).unwrap()
        }
        Err(e) => {
            let result = serde_json::json!({ "error": e });
            serde_json::to_string(&result).unwrap()
        }
    }
}

#[wasm_bindgen]
pub fn generate(config_json: &str) -> String {
    let config: WasmConfig = match serde_json::from_str(config_json) {
        Ok(c) => c,
        Err(e) => {
            let result = serde_json::json!({ "error": format!("Invalid config: {}", e) });
            return serde_json::to_string(&result).unwrap();
        }
    };

    let eras: Vec<Era> = config
        .eras
        .iter()
        .filter_map(|s| match s.as_str() {
            "early" => Some(Era::Early),
            "middle" => Some(Era::Middle),
            "late" => Some(Era::Late),
            _ => None,
        })
        .collect();

    let mut nations = load_base_nations();
    for mod_nations_json in &config.mod_nations {
        if let Ok(mod_nations) =
            serde_json::from_str::<Vec<dom6_gen::model::Nation>>(mod_nations_json)
        {
            nations.extend(mod_nations);
        }
    }

    let gen_config = GeneratorConfig {
        players: config.players,
        eras,
        bans: config.bans,
        max_aquatic: config.max_aquatic,
        max_underground: config.max_underground,
        max_special: config.max_special,
    };

    let gen = Generator::new(nations, gen_config);
    match gen.generate() {
        Ok(assignments) => {
            let result = serde_json::json!({ "ok": assignments });
            serde_json::to_string(&result).unwrap()
        }
        Err(e) => {
            let result = serde_json::json!({ "error": e });
            serde_json::to_string(&result).unwrap()
        }
    }
}

#[derive(serde::Deserialize)]
struct WasmConfig {
    players: Vec<String>,
    eras: Vec<String>,
    #[serde(default)]
    bans: Vec<String>,
    #[serde(default)]
    mod_nations: Vec<String>,
    max_aquatic: Option<u32>,
    max_underground: Option<u32>,
    max_special: Option<u32>,
}
