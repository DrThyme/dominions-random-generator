use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Era {
    Early,
    Middle,
    Late,
}

impl fmt::Display for Era {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Era::Early => write!(f, "EA"),
            Era::Middle => write!(f, "MA"),
            Era::Late => write!(f, "LA"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nation {
    pub name: String,
    pub era: Era,
    #[serde(default)]
    pub aquatic: bool,
    #[serde(default)]
    pub underground: bool,
}

impl Nation {
    pub fn is_special(&self) -> bool {
        self.aquatic || self.underground
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Assignment {
    pub player: String,
    pub nations: Vec<Nation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModFile {
    pub name: String,
    pub nations: Vec<Nation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorConfig {
    pub players: Vec<String>,
    pub eras: Vec<Era>,
    pub bans: Vec<String>,
    pub max_aquatic: Option<u32>,
    pub max_underground: Option<u32>,
    pub max_special: Option<u32>,
}
