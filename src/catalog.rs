use serde::{Deserialize, Serialize};

/// Un réglage du catalogue GoPro Labs (tel que présent dans settings.json du firmware).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub mode: String,
    pub path: String,
    pub id: i64,
    pub display_name: String,
    pub options: Vec<Option_>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Option_ {
    pub name: String,
    pub value: String,
}

/// Catalogue complet des commandes Labs pour une version de firmware.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub source: String,
    pub verified_for_hero7: bool,
    pub settings: Vec<Setting>,
}

impl Catalog {
    /// Charge le catalogue embarqué au moment de la compilation.
    pub fn embedded() -> Result<Self, serde_json::Error> {
        serde_json::from_str(include_str!("../data/labs_catalog.json"))
    }

    pub fn find(&self, mode: &str, path: &str) -> Option<&Setting> {
        self.settings
            .iter()
            .find(|s| s.mode == mode && s.path == path)
    }
}
