//! Catalogue des réglages et commandes, extrait du firmware (data/labs_catalog.json).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Option_ {
    pub display_name: String,
    pub value: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Setting {
    pub mode: String,
    pub path: String,
    pub id: i64,
    pub display_name: String,
    #[serde(default)]
    pub options: Vec<Option_>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Command {
    pub key: String,
    pub display_name: Option<String>,
    pub url: Option<String>,
    pub widget_type: Option<String>,
    #[serde(default)]
    pub deprecated: bool,
}

#[derive(Debug, Deserialize)]
pub struct Catalog {
    pub source: String,
    pub verified_for_hero7: bool,
    pub settings: Vec<Setting>,
    pub commands: Vec<Command>,
}

impl Catalog {
    /// Charge le catalogue depuis le JSON embarqué au moment de la compilation.
    pub fn embedded() -> Result<Self, serde_json::Error> {
        serde_json::from_str(include_str!("../data/labs_catalog.json"))
    }

    pub fn find_setting(&self, mode: &str, path: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.mode == mode && s.path == path)
    }
}
