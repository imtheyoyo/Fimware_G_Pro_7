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

    /// Charge le catalogue v2.0 (chopes) extrait du firmware.
    pub fn embedded_v2() -> Result<Self, serde_json::Error> {
        serde_json::from_str(include_str!("../data/labs_catalog_v2.json"))
    }

    /// Charge le catalogue v3.0 (tavarua) extrait du firmware.
    pub fn embedded_v3() -> Result<Self, serde_json::Error> {
        serde_json::from_str(include_str!("../data/labs_catalog_v3.json"))
    }

    pub fn find(&self, mode: &str, path: &str) -> Option<&Setting> {
        self.settings
            .iter()
            .find(|s| s.mode == mode && s.path == path)
    }
}

/// Les deux catalogues v2.0 (chopes) et v3.0 (tavarua) côte à côte.
#[derive(Debug)]
pub struct DualCatalog {
    pub v2: Catalog,
    pub v3: Catalog,
}

impl DualCatalog {
    pub fn load() -> Result<Self, serde_json::Error> {
        Ok(DualCatalog {
            v2: Catalog::embedded_v2()?,
            v3: Catalog::embedded_v3()?,
        })
    }
}
