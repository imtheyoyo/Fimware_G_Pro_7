// GoPro Labs QR — générateur de QR Codes pour GoPro HERO7 Black.
//
// FICHIER UNIQUE : toute la logique métier (payload Labs, catalogue firmware,
// rendu QR), l'interface graphique (eframe/egui) et le CLI tiennent dans ce
// seul fichier. Pas d'arguments => GUI ; arguments => CLI (list/raw/make/diff).
//
// Version portable : tout (log, presets, état, QR exportés) vit dans datas\
// à côté de l'exécutable.
use crate::{catalog::Catalog, labs::Payload};
use eframe::egui;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::process::ExitCode;

// ======================= Logique métier =======================

mod labs {
/// Constructeur de payload GoPro Labs (format documenté officiellement :
/// https://gopro.github.io/labs/control/tech).
///
/// Les commandes Labs sont une chaîne ASCII unique sans délimiteur ; chaque
/// groupe commence par une minuscule ou un caractère spécial. L'ordre compte :
/// les commandes s'exécutent séquentiellement comme des menus.
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum LabsError {
    EmptyPayload,
    InvalidValue(String),
}

impl fmt::Display for LabsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LabsError::EmptyPayload => write!(f, "payload vide"),
            LabsError::InvalidValue(v) => write!(f, "valeur invalide : {v}"),
        }
    }
}
impl std::error::Error for LabsError {}

/// Formate un f32 sans zéros inutiles : 0.5 -> ".5", 1.0 -> "1".
fn trim_dec(v: f32) -> String {
    let s = format!("{v}");
    if s.contains('.') {
        let t = s.trim_end_matches('0').trim_end_matches('.');
        if t.starts_with("0.") {
            format!(".{}", &t[2..])
        } else if t.starts_with('.') {
            t.to_string()
        } else {
            t.to_string()
        }
    } else {
        s
    }
}

/// Payload Labs fluide : enchaîne les commandes dans l'ordre.
#[derive(Debug, Clone, Default)]
pub struct Payload {
    parts: Vec<String>,
}

#[allow(dead_code)]
impl Payload {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute un groupe brut tel quel (ex: "mV", "r4", "$BITR=150", "!S").
    pub fn push(mut self, s: &str) -> Result<Self, LabsError> {
        if s.is_empty() {
            return Err(LabsError::EmptyPayload);
        }
        self.parts.push(s.to_string());
        Ok(self)
    }

    /// Mode caméra : mV (video), mP (photo), mT (timelapse), mTW (timeWarp)...
    pub fn mode(self, m: &str) -> Result<Self, LabsError> {
        self.push(&format!("m{m}"))
    }

    /// Résolution : r4 (4K 16:9), r4T (4:3), r1080, r27...
    pub fn resolution(self, code: &str) -> Result<Self, LabsError> {
        self.push(&format!("r{code}"))
    }

    /// Fréquence d'images : p24, p30, p60, p120...
    pub fn fps(self, fps: u32) -> Result<Self, LabsError> {
        match fps {
            24 | 25 | 30 | 50 | 60 | 100 | 120 | 200 | 240 => {
                self.push(&format!("p{fps}"))
            }
            other => Err(LabsError::InvalidValue(format!(
                "fps non supporté : {other}"
            ))),
        }
    }

    /// Compensation de exposition EV : x0, x-.5, x1, x-2...
    pub fn ev(self, ev: f32) -> Result<Self, LabsError> {
        // Format Labs : x0, x-.5, x.5, x-1, x1, x-2, x2 (pas de double signe,
        // pas de zéro devant pour les entiers).
        let s = if ev < 0.0 {
            let abs = -ev;
            if abs == abs.floor() {
                format!("x-{}", abs as i32)
            } else {
                format!("x-{}", trim_dec(abs))
            }
        } else if ev == 0.0 {
            "x0".to_string()
        } else {
            format!("x{}", trim_dec(ev))
        };
        self.push(&s)
    }

    /// Action immédiate : !S start, !E end, !R repeat, !nN sleep n secondes.
    pub fn action(self, a: &str) -> Result<Self, LabsError> {
        if !a.starts_with('!') {
            return Err(LabsError::InvalidValue(format!(
                "action sans '!' : {a}"
            )));
        }
        self.push(a)
    }

    /// Commande d'option caméra : oV1B4D2 (volume/brightness/LED)...
    pub fn option(self, o: &str) -> Result<Self, LabsError> {
        if !o.starts_with('o') {
            return Err(LabsError::InvalidValue(format!(
                "option sans 'o' : {o}"
            )));
        }
        self.push(o)
    }

    /// Paramètre avancé : $BITR=150, $LEVL=6...
    pub fn param(self, p: &str) -> Result<Self, LabsError> {
        if !p.starts_with('$') {
            return Err(LabsError::InvalidValue(format!(
                "paramètre sans '$' : {p}"
            )));
        }
        self.push(p)
    }

    /// Construit la chaîne finale (aucun délimiteur, format officiel).
    pub fn build(self) -> String {
        self.parts.concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_4k_60_ev() {
        let p = Payload::new()
            .mode("V")
            .unwrap()
            .resolution("4")
            .unwrap()
            .fps(60)
            .unwrap()
            .ev(-0.5)
            .unwrap();
        assert_eq!(p.build(), "mVr4p60x-.5");
    }

    #[test]
    fn ev_positive_and_zero() {
        assert_eq!(Payload::new().ev(0.0).unwrap().build(), "x0");
        assert_eq!(Payload::new().ev(1.0).unwrap().build(), "x1");
        // Format officiel Labs : pas de zéro devant la virgule (x-.5, pas x-0.5)
        assert_eq!(Payload::new().ev(-0.5).unwrap().build(), "x-.5");
        assert_eq!(Payload::new().ev(0.5).unwrap().build(), "x.5");
        assert_eq!(Payload::new().ev(-1.5).unwrap().build(), "x-1.5");
    }

    #[test]
    fn actions_and_params() {
        let p = Payload::new()
            .mode("P")
            .unwrap()
            .action("!S")
            .unwrap()
            .param("$BITR=150")
            .unwrap();
        assert_eq!(p.build(), "mP!S$BITR=150");
    }

    #[test]
    fn rejects_bad_values() {
        assert!(Payload::new().fps(65).is_err());
        assert!(Payload::new().push("").is_err());
        assert!(Payload::new().action("S").is_err());
    }
}
}

mod catalog {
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

    #[allow(dead_code)]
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
}

mod qr {
/// Rendu QR en SVG (texte pur, sans dépendance graphique).
use qrcode::{QrCode, EcLevel};
use std::fmt;

#[derive(Debug)]
pub enum RenderError {
    Content(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Content(c) => write!(f, "contenu QR invalide : {c}"),
        }
    }
}
impl std::error::Error for RenderError {}

/// Génère un SVG : module_px pixels par module, quiet zones incluses.
pub fn to_svg(content: &str, module_px: u32, quiet: u32) -> Result<String, RenderError> {
    let code = QrCode::with_error_correction_level(content, EcLevel::M)
        .map_err(|_| RenderError::Content(content.to_string()))?;
    let n = code.width() as u32 + 2 * quiet;
    let size = n * module_px;

    let mut svg = String::with_capacity(size as usize * 8);
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 {n} {n}\">"
    ));
    svg.push_str(&format!(
        "<rect width=\"{n}\" height=\"{n}\" fill=\"white\"/>"
    ));
    let w = code.width();
    for y in 0..w {
        for x in 0..w {
            if code[(x, y)] == qrcode::Color::Dark {
                svg.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"1\" height=\"1\" fill=\"black\"/>",
                    x + quiet as usize,
                    y + quiet as usize
                ));
            }
        }
    }
    svg.push_str("</svg>");
    Ok(svg)
}
}

// ======================= Interface graphique =======================

/// Dossier de l'exécutable (version portable : tout vit à côté du .exe).
fn exe_dir() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

/// Sous-dossier "datas" du programme : logs, state, QR exportés.
/// Créé au démarrage ; tout ce que le programme écrit vit ici.
fn datas_dir() -> std::path::PathBuf {
    let d = exe_dir().join("datas");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Journal de débogage : <dossier du programme>\datas\gui.log
fn log_path() -> std::path::PathBuf {
    datas_dir().join("gui.log")
}

fn log(msg: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path())
    {
        let _ = writeln!(f, "{msg}");
    }
}

/// État de l'application GUI.
struct App {
    // --- Composition du payload ---
    mode: String,
    res: String,
    fps: String,
    ev: String,
    extras: String,
    payload: String,
    last_error: String,

    // --- QR généré ---
    qr_svg: String,
    qr_content: String,
    qr_texture: Option<egui::TextureHandle>,

    // --- Catalogue ---
    catalog_filter: String,
    catalog_rows: Vec<(String, String, i64, String)>,
    dual_v2: usize,
    dual_v3: usize,
    diff_commun: usize,
    diff_v2_only: usize,
    diff_v3_only: usize,

    // --- Presets ---
    presets: Vec<Preset>,
    selected_preset: Option<usize>,

    // --- UI ---
    current_tab: Tab,

    status: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Preset {
    name: String,
    mode: String,
    res: String,
    fps: String,
    ev: String,
    extras: String,
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Payload,
    Catalog,
    Presets,
}

impl Default for App {
    fn default() -> Self {
        let (dual_v2, dual_v3, commun, v2o, v3o) = catalog_stats();
        Self {
            mode: "V".into(),
            res: "4".into(),
            fps: "60".into(),
            ev: "0".into(),
            extras: String::new(),
            payload: String::new(),
            last_error: String::new(),
            qr_svg: String::new(),
            qr_content: String::new(),
            qr_texture: None,
            catalog_filter: String::new(),
            catalog_rows: Vec::new(),
            dual_v2,
            dual_v3,
            diff_commun: commun,
            diff_v2_only: v2o,
            diff_v3_only: v3o,
            presets: load_presets(),
            selected_preset: None,
            current_tab: Tab::Payload,
            status: "Prêt.".into(),
        }
    }
}

/// Stats duales (v2/v3) pour l'affichage ; tout à zéro en cas d'erreur.
fn catalog_stats() -> (usize, usize, usize, usize, usize) {
    match catalog::DualCatalog::load() {
        Ok(d) => {
            let mut map = std::collections::BTreeMap::new();
            for (cat, is_v3) in [(&d.v2, false), (&d.v3, true)] {
                for s in &cat.settings {
                    let key = (s.mode.clone(), s.path.clone(), s.id);
                    let e = map.entry(key).or_insert((false, false));
                    if is_v3 {
                        e.1 = true;
                    } else {
                        e.0 = true;
                    }
                }
            }
            let (mut c, mut v2o, mut v3o) = (0, 0, 0);
            for ((_, _, _), (a, b)) in &map {
                match (a, b) {
                    (true, true) => c += 1,
                    (true, false) => v2o += 1,
                    (false, true) => v3o += 1,
                    _ => {}
                }
            }
            (d.v2.settings.len(), d.v3.settings.len(), c, v2o, v3o)
        }
        Err(_) => (0, 0, 0, 0, 0),
    }
}

/// Charges les presets depuis datas\presets.json.
fn load_presets() -> Vec<Preset> {
    let path = datas_dir().join("presets.json");
    if let Ok(content) = std::fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    }
}

/// Sauvegarde les presets dans datas\presets.json.
fn save_presets(presets: &[Preset]) {
    let path = datas_dir().join("presets.json");
    if let Ok(json) = serde_json::to_string_pretty(presets) {
        let _ = std::fs::write(&path, json);
    }
}

/// Options de paramètres avec descriptions (mode, résolution, FPS).
struct OptionDesc {
    value: &'static str,
    desc: &'static str,
}

/// Contraintes matérielles HERO7 Black : résolutions, FPS max, combos valides.
struct CameraConstraints {
    /// Résolutions disponibles avec FPS max associé.
    #[allow(dead_code)]
    resolutions: Vec<(&'static str, u32)>,
    /// FPS disponibles par résolution (valeurs NTSC).
    fps_by_res: std::collections::HashMap<&'static str, Vec<u32>>,
}

impl CameraConstraints {
    fn hero7_black() -> Self {
        let mut fps_by_res = std::collections::HashMap::new();
        fps_by_res.insert("4", vec![24, 25, 30, 50, 60]);
        fps_by_res.insert("4T", vec![24, 25, 30]);
        fps_by_res.insert("27", vec![24, 25, 30, 50, 60, 100, 120]);
        fps_by_res.insert("1080", vec![24, 25, 30, 50, 60, 100, 120, 200, 240]);
        fps_by_res.insert("960", vec![100, 120, 200, 240]);
        fps_by_res.insert("720", vec![60, 200, 240]);

        Self {
            resolutions: vec![
                ("4", 60),
                ("4T", 30),
                ("27", 120),
                ("1080", 240),
                ("960", 240),
                ("720", 240),
            ],
            fps_by_res,
        }
    }

    /// Vérifie qu'une combinaison résolution/FPS est supportée par la HERO7 Black.
    fn is_valid_combo(&self, res: &str, fps: u32) -> bool {
        self.fps_by_res
            .get(res)
            .map(|fps_list| fps_list.contains(&fps))
            .unwrap_or(false)
    }

    /// Retourne les FPS disponibles pour une résolution donnée.
    fn available_fps(&self, res: &str) -> Vec<u32> {
        self.fps_by_res.get(res).cloned().unwrap_or_default()
    }

    /// Retourne un message d'erreur si la combinaison est invalide.
    fn validate(&self, res: &str, fps: u32) -> Option<String> {
        if self.is_valid_combo(res, fps) {
            return None;
        }
        let available = self.available_fps(res);
        Some(format!(
            "La HERO7 Black ne supporte pas {fps} fps en résolution {res}. FPS disponibles : {}",
            available
                .iter()
                .map(|f| f.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
}

const MODE_OPTIONS: &[OptionDesc] = &[
    OptionDesc { value: "V", desc: "Vidéo — mode standard" },
    OptionDesc { value: "P", desc: "Photo — mode photo" },
    OptionDesc { value: "T", desc: "TimeWarp vidéo" },
    OptionDesc { value: "TW", desc: "TimeWarp (alias)" },
    OptionDesc { value: "TV", desc: "TimeWarp vidéo (alias TW)" },
    OptionDesc { value: "NV", desc: "NightLapse vidéo" },
    OptionDesc { value: "NP", desc: "NightLapse photo" },
];

const RES_OPTIONS: &[OptionDesc] = &[
    OptionDesc { value: "4", desc: "4K 16:9 (3840×2160) — max 60 fps" },
    OptionDesc { value: "4T", desc: "4K 4:3 Tall (3840×2880 approx.) — max 30 fps" },
    OptionDesc { value: "27", desc: "2.7K 16:9 (2704×1520) — max 120 fps" },
    OptionDesc { value: "1080", desc: "HD 1080p 16:9 (1920×1080) — max 240 fps" },
    OptionDesc { value: "960", desc: "960p 4:3 (1280×960) — max 240 fps" },
    OptionDesc { value: "720", desc: "HD 720p 16:9 (1280×720) — max 240 fps" },
    OptionDesc { value: "WIDE", desc: "Champ de vision large (FOV élargi)" },
];

const FPS_OPTIONS: &[OptionDesc] = &[
    OptionDesc { value: "24", desc: "24 ips — cinématique" },
    OptionDesc { value: "25", desc: "25 ips — PAL" },
    OptionDesc { value: "30", desc: "30 ips — standard" },
    OptionDesc { value: "50", desc: "50 ips — fluide" },
    OptionDesc { value: "60", desc: "60 ips — très fluide" },
    OptionDesc { value: "100", desc: "100 ips — slow motion léger" },
    OptionDesc { value: "120", desc: "120 ips — slow motion" },
    OptionDesc { value: "200", desc: "200 ips — slow motion marqué" },
    OptionDesc { value: "240", desc: "240 ips — slow motion extrême" },
];

/// Description d'un paramètre EV (saisie libre, aide contextuelle).
fn ev_desc(ev: &str) -> &'static str {
    match ev.trim() {
        "0" => "EV 0 (par défaut)",
        "-0.5" => "EV -0.5 (sous-exposé d'un demi-clic)",
        "0.5" | ".5" => "EV +0.5 (surexposé d'un demi-clic)",
        "-1" => "EV -1.0",
        "1" => "EV +1.0",
        "-1.5" => "EV -1.5",
        "1.5" => "EV +1.5",
        "-2" => "EV -2.0",
        "2" => "EV +2.0",
        _ => "EV personnalisé (saisie libre : -2 à +2, ou plus selon modèle)",
    }
}

impl App {
    /// Reconstruit le payload à partir des champs, régénère le QR et sa texture.
    fn rebuild(&mut self, ctx: &egui::Context) {
        let fps: u32 = self.fps.trim().parse().unwrap_or(0);
        let ev: f32 = self.ev.trim().parse().unwrap_or(0.0);

        // Validation des contraintes matérielles HERO7 Black
        let constraints = CameraConstraints::hero7_black();
        if fps > 0 {
            if let Some(err) = constraints.validate(self.res.trim(), fps) {
                self.last_error = err;
                self.status = "Combinaison invalide".into();
                return;
            }
        }

        let mut chain = Payload::new()
            .mode(self.mode.trim())
            .and_then(|p| p.resolution(self.res.trim()));
        if fps > 0 {
            chain = chain.and_then(|p| p.fps(fps));
        }
        if ev != 0.0 {
            chain = chain.and_then(|p| p.ev(ev));
        }
        match chain {
            Ok(mut p) => {
                // Extras bruts (un par ligne)
                for line in self.extras.lines() {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    match p.push(line) {
                        Ok(np) => p = np,
                        Err(e) => {
                            self.last_error = format!("extra invalide : {e}");
                            return;
                        }
                    }
                }
                let full = p.build();
                self.payload = full.clone();
                self.last_error.clear();
                self.qr_content = full.clone();
                match qr::to_svg(&full, 10, 4) {
                    Ok(svg) => {
                        self.qr_svg = svg;
                        self.qr_texture = rasterize_texture(ctx, &full);
                        self.status = format!("Payload : {full}");
                    }
                    Err(e) => {
                        self.last_error = format!("QR : {e}");
                        self.status = "Erreur QR".into();
                    }
                }
            }
            Err(e) => {
                self.last_error = format!("{e}");
                self.status = "Erreur payload".into();
            }
        }
    }

    /// Recharge les lignes du catalogue selon le filtre.
    fn reload_catalog(&mut self) {
        let cat = match Catalog::embedded() {
            Ok(c) => c,
            Err(e) => {
                self.status = format!("Catalogue illisible : {e}");
                return;
            }
        };
        let f = self.catalog_filter.trim().to_lowercase();
        self.catalog_rows = cat
            .settings
            .iter()
            .filter(|s| {
                f.is_empty()
                    || s.mode.to_lowercase().contains(&f)
                    || s.path.to_lowercase().contains(&f)
                    || s.display_name.to_lowercase().contains(&f)
            })
            .map(|s| (s.mode.clone(), s.path.clone(), s.id, s.display_name.clone()))
            .collect();
        self.status = format!("{} entrées du catalogue", self.catalog_rows.len());
    }

    fn save_qr_svg(&mut self) {
        if self.qr_svg.is_empty() {
            self.status = "Rien à enregistrer".into();
            return;
        }
        match rfd::FileDialog::new()
            .set_directory(datas_dir())
            .set_file_name(format!("labs_{}.svg", self.qr_content))
            .save_file()
        {
            Some(path) => match std::fs::write(&path, &self.qr_svg) {
                Ok(()) => self.status = format!("SVG écrit : {}", path.display()),
                Err(e) => self.status = format!("Erreur : {e}"),
            },
            None => self.status = "Annulé".into(),
        }
    }

    fn save_qr_png(&mut self) {
        if self.qr_content.is_empty() {
            self.status = "Rien à enregistrer".into();
            return;
        }
        match rfd::FileDialog::new()
            .set_directory(datas_dir())
            .set_file_name(format!("labs_{}.png", self.qr_content))
            .save_file()
        {
            Some(path) => match write_png(&self.qr_content, &path) {
                Ok(()) => self.status = format!("PNG écrit : {}", path.display()),
                Err(e) => self.status = format!("Erreur : {e}"),
            },
            None => self.status = "Annulé".into(),
        }
    }
}

/// Rasterise le contenu QR en texture egui (module de 12 px, marge 4).
fn rasterize_texture(ctx: &egui::Context, content: &str) -> Option<egui::TextureHandle> {
    use qrcode::{QrCode, EcLevel};
    let code = QrCode::with_error_correction_level(content, EcLevel::M).ok()?;
    let w = code.width() as u32;
    let scale = 12u32;
    let margin = 4u32;
    let size = (w + 2 * margin) * scale;
    let mut rgba = vec![255u8; (size * size * 4) as usize];
    for y in 0..w {
        for x in 0..w {
            if code[(x as usize, y as usize)] == qrcode::Color::Dark {
                for dy in 0..scale {
                    for dx in 0..scale {
                        let px = ((margin + x) * scale + dx) as usize;
                        let py = ((margin + y) * scale + dy) as usize;
                        let idx = (py * size as usize + px) * 4;
                        rgba[idx] = 0;
                        rgba[idx + 1] = 0;
                        rgba[idx + 2] = 0;
                        rgba[idx + 3] = 255;
                    }
                }
            }
        }
    }
    let color = egui::ColorImage::from_rgba_unmultiplied([size as usize, size as usize], &rgba);
    Some(ctx.load_texture("qr", color, egui::TextureOptions::LINEAR))
}

/// Écrit le QR en PNG (module de 20 px, marge 4) — pour l'enregistrement disque.
fn write_png(content: &str, path: &std::path::Path) -> Result<(), String> {
    use qrcode::{QrCode, EcLevel};
    let code = QrCode::with_error_correction_level(content, EcLevel::M)
        .map_err(|e| format!("QR invalide : {e}"))?;
    let w = code.width() as u32;
    let scale = 20u32;
    let margin = 4u32;
    let size = (w + 2 * margin) * scale;
    let mut rgba = vec![255u8; (size * size * 4) as usize];
    for y in 0..w {
        for x in 0..w {
            if code[(x as usize, y as usize)] == qrcode::Color::Dark {
                for dy in 0..scale {
                    for dx in 0..scale {
                        let px = ((margin + x) * scale + dx) as usize;
                        let py = ((margin + y) * scale + dy) as usize;
                        let idx = (py * size as usize + px) * 4;
                        rgba[idx] = 0;
                        rgba[idx + 1] = 0;
                        rgba[idx + 2] = 0;
                        rgba[idx + 3] = 255;
                    }
                }
            }
        }
    }
    let img = image::RgbaImage::from_raw(size, size, rgba).ok_or("image invalide")?;
    img.save(path).map_err(|e| format!("écriture : {e}"))
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::Panel::top("bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("GoPro Labs QR — HERO7 Black");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(&self.status);
                });
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            // --- Onglets ---
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.current_tab, Tab::Payload, "Payload");
                ui.selectable_value(&mut self.current_tab, Tab::Catalog, "Catalogue");
                ui.selectable_value(&mut self.current_tab, Tab::Presets, "Presets");
            });
            ui.separator();

            match self.current_tab {
                Tab::Payload => self.ui_payload_tab(ui, &ctx),
                Tab::Catalog => self.ui_catalog_tab(ui),
                Tab::Presets => self.ui_presets_tab(ui, &ctx),
            }
        });
    }
}

impl App {
    fn ui_payload_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.columns(2, |cols| {
            // --- Colonne gauche : formulaire ---
            cols[0].vertical(|ui| {
                ui.heading("Composer un payload");
                ui.horizontal(|ui| {
                    ui.label("Mode");
                    egui::ComboBox::from_id_salt("mode_combo")
                        .selected_text(&self.mode)
                        .show_ui(ui, |ui| {
                            for opt in MODE_OPTIONS {
                                ui.selectable_value(&mut self.mode, opt.value.to_string(), format!("{} — {}", opt.value, opt.desc));
                            }
                        });
                    ui.label("Rés.");
                    egui::ComboBox::from_id_salt("res_combo")
                        .selected_text(&self.res)
                        .show_ui(ui, |ui| {
                            for opt in RES_OPTIONS {
                                ui.selectable_value(&mut self.res, opt.value.to_string(), format!("{} — {}", opt.value, opt.desc));
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("FPS");
                    egui::ComboBox::from_id_salt("fps_combo")
                        .selected_text(&self.fps)
                        .show_ui(ui, |ui| {
                            for opt in FPS_OPTIONS {
                                ui.selectable_value(&mut self.fps, opt.value.to_string(), format!("{} — {}", opt.value, opt.desc));
                            }
                        });
                    ui.label("EV");
                    ui.text_edit_singleline(&mut self.ev);
                    ui.label(ev_desc(&self.ev));
                });
                ui.horizontal(|ui| {
                    ui.label("Extras (1 par ligne)");
                });
                let mut extras = self.extras.clone();
                if ui.text_edit_multiline(&mut extras).changed() {
                    self.extras = extras;
                }
                ui.separator();
                self.ui_summary(ui);
                ui.separator();
                if ui.button("Générer le QR").clicked() {
                    self.rebuild(ctx);
                }
                if !self.last_error.is_empty() {
                    ui.colored_label(egui::Color32::RED, &self.last_error);
                }
                ui.separator();
                ui.heading("Payload");
                ui.add(
                    egui::TextEdit::multiline(&mut self.payload.as_str())
                        .desired_rows(2)
                        .lock_focus(true),
                );
                ui.horizontal(|ui| {
                    if ui.button("Copier").clicked() {
                        ui.ctx().copy_text(self.payload.clone());
                        self.status = "Payload copié".into();
                    }
                    if ui.button("Sauvegarder comme preset").clicked() {
                        self.save_current_as_preset();
                    }
                });
            });

            // --- Colonne droite : QR ---
            cols[1].vertical(|ui| {
                ui.heading("QR Code");
                if let Some(tex) = &self.qr_texture {
                    ui.add(egui::Image::from_texture(tex).max_size(ui.available_size()));
                } else {
                    ui.label("(cliquer « Générer le QR »)");
                }
                ui.horizontal(|ui| {
                    if ui.button("Enregistrer SVG").clicked() {
                        self.save_qr_svg();
                    }
                    if ui.button("Enregistrer PNG").clicked() {
                        self.save_qr_png();
                    }
                });
            });
        });
    }

    fn ui_catalog_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Catalogue des paramètres");
        ui.horizontal(|ui| {
            ui.label("Filtre");
            ui.text_edit_singleline(&mut self.catalog_filter);
            if ui.button("Recharger").clicked() {
                self.reload_catalog();
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("cat")
            .max_height(400.0)
            .show(ui, |ui| {
                egui::Grid::new("cat_grid").striped(true).show(ui, |ui| {
                    for (mode, path, id, name) in self.catalog_rows.clone() {
                        ui.monospace(mode);
                        ui.monospace(path);
                        ui.monospace(id.to_string());
                        ui.label(name);
                        ui.end_row();
                    }
                });
            });
        ui.separator();
        ui.label(format!(
            "Dual : v2 {} | v3 {} settings | {} communs, {} v2-only, {} v3-only",
            self.dual_v2, self.dual_v3, self.diff_commun, self.diff_v2_only, self.diff_v3_only
        ));
    }

    fn ui_presets_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading("Presets sauvegardés");
        if self.presets.is_empty() {
            ui.label("Aucun preset. Utilisez « Sauvegarder comme preset » dans l'onglet Payload.");
        } else {
            for (i, preset) in self.presets.clone().into_iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.selectable_label(self.selected_preset == Some(i), &preset.name).clicked() {
                        self.selected_preset = Some(i);
                        self.mode = preset.mode;
                        self.res = preset.res;
                        self.fps = preset.fps;
                        self.ev = preset.ev;
                        self.extras = preset.extras;
                        self.rebuild(ctx);
                        self.status = format!("Preset « {} » chargé", preset.name);
                    }
                    if ui.button("🗑").clicked() {
                        self.delete_preset(i);
                    }
                });
            }
        }
    }

    fn save_current_as_preset(&mut self) {
        let name = format!("Preset {}", self.presets.len() + 1);
        self.presets.push(Preset {
            name,
            mode: self.mode.clone(),
            res: self.res.clone(),
            fps: self.fps.clone(),
            ev: self.ev.clone(),
            extras: self.extras.clone(),
        });
        save_presets(&self.presets);
        self.status = "Preset sauvegardé".into();
    }

    fn delete_preset(&mut self, idx: usize) {
        if idx < self.presets.len() {
            self.presets.remove(idx);
            save_presets(&self.presets);
            self.status = "Preset supprimé".into();
        }
    }

    /// Résumé synthétique des paramètres sélectionnés et de leurs effets.
    fn ui_summary(&self, ui: &mut egui::Ui) {
        ui.heading("Résumé des choix");
        ui.group(|ui| {
            ui.vertical(|ui| {
                // Mode
                let mode_desc = MODE_OPTIONS
                    .iter()
                    .find(|o| o.value == self.mode.trim())
                    .map(|o| o.desc)
                    .unwrap_or("mode inconnu");
                ui.label(format!("Mode : {} — {}", self.mode.trim(), mode_desc));

                // Résolution
                let res_desc = RES_OPTIONS
                    .iter()
                    .find(|o| o.value == self.res.trim())
                    .map(|o| o.desc)
                    .unwrap_or("résolution personnalisée");
                ui.label(format!("Résolution : {} — {}", self.res.trim(), res_desc));

                // FPS
                let fps_desc = FPS_OPTIONS
                    .iter()
                    .find(|o| o.value == self.fps.trim())
                    .map(|o| o.desc)
                    .unwrap_or("FPS personnalisé");
                ui.label(format!("FPS : {} — {}", self.fps.trim(), fps_desc));

                // EV
                ui.label(format!("EV : {}", ev_desc(&self.ev)));

                // Extras
                let extras_count = self.extras.lines().filter(|l| !l.trim().is_empty()).count();
                if extras_count > 0 {
                    ui.label(format!("Extras : {} commande(s) brute(s)", extras_count));
                } else {
                    ui.label("Extras : aucun");
                }

                // Payload final
                if !self.payload.is_empty() {
                    ui.separator();
                    ui.label(format!("Payload : {}", self.payload));
                }
            });
        });
    }
}

fn run_gui() -> eframe::Result<()> {
    // Hook de panique installé dès le début : tout panic est journalisé dans datas\gui.log.
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("PANIC: {info}");
        log(&msg);
        eprintln!("{msg}");
    }));
    // Version portable : le répertoire de travail est datas\ (côté exécutable).
    if std::env::set_current_dir(datas_dir()).is_ok() {
        log("cwd initialisé sur datas\\");
    }
    log("=== démarrage gopro_labs_qr_gui ===");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 680.0])
            .with_title("GoPro Labs QR — HERO7 Black"),
        // Version portable : l'état egui est persisté dans datas\ à côté de l'exécutable.
        persistence_path: Some(datas_dir().join("gui_state.json")),
        ..Default::default()
    };
    let result = eframe::run_native(
        "GoPro Labs QR",
        options,
        Box::new(|_cc| Ok(Box::<App>::default())),
    );
    if let Err(e) = &result {
        let msg = format!("ERREUR DE DÉMARRAGE: {e:?}");
        log(&msg);
        // Boîte de dialogue native pour que l'erreur soit visible en double-clic.
        let _ = std::process::Command::new("powershell")
            .args([
                "-Command",
                &format!(
                    "[System.Reflection.Assembly]::LoadWithPartialName('System.Windows.Forms') | Out-Null; [System.Windows.Forms.MessageBox]::Show('{}', 'GoPro Labs QR')",
                    msg.replace('\'', "''")
                ),
            ])
            .status();
    }
    result
}
// ======================= CLI =======================


fn cli_main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        // Comparaison des deux catalogues firmware (v2.0 chopes vs v3.0 tavarua).
        Some("diff") => {
            let dual = match catalog::DualCatalog::load() {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("catalogues invalides : {e}");
                    return ExitCode::FAILURE;
                }
            };
            println!("v2 (chopes) = {} settings | v3 (tavarua) = {} settings",
                dual.v2.settings.len(), dual.v3.settings.len());
            // Clé : (mode, path, id) -> présence dans v2 / v3
            let mut map: BTreeMap<(String, String, i64), (bool, bool)> = BTreeMap::new();
            for (cat, is_v3) in [(&dual.v2, false), (&dual.v3, true)] {
                for s in &cat.settings {
                    let key = (s.mode.clone(), s.path.clone(), s.id);
                    let entry = map.entry(key).or_insert((false, false));
                    if is_v3 { entry.1 = true; } else { entry.0 = true; }
                }
            }
            let (mut commun, mut v2_only, mut v3_only) = (0, 0, 0);
            for ((mode, path, id), (in_v2, in_v3)) in &map {
                let tag = match (in_v2, in_v3) {
                    (true, true) => { commun += 1; "commun" }
                    (true, false) => { v2_only += 1; "v2 UNIQUEMENT" }
                    (false, true) => { v3_only += 1; "v3 UNIQUEMENT" }
                    _ => "?",
                };
                if args.len() > 2 && args[2] == "-v" {
                    println!("[{mode}/{path} id {id}] {tag}");
                }
            }
            println!("résumé : {commun} communs, {v2_only} v2-only, {v3_only} v3-only (utiliser 'diff -v' pour le détail)");
            ExitCode::SUCCESS
        }
        Some("list") => {
            let cat = match Catalog::embedded() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("catalogue invalide : {e}");
                    return ExitCode::FAILURE;
                }
            };
            println!(
                "Source : {} (vérifié HERO7 : {})",
                cat.source, cat.verified_for_hero7
            );
            for s in &cat.settings {
                println!(
                    "[{}] {} (id {}) — {}",
                    s.mode, s.path, s.id, s.display_name
                );
            }
            ExitCode::SUCCESS
        }
        // Mode payload brut : génère le QR d'un contenu fourni tel quel.
        Some("raw") if args.len() == 4 => match qr::to_svg(&args[2], 10, 4) {
            Ok(svg) => match fs::write(&args[3], svg) {
                Ok(()) => {
                    println!("QR écrit dans {}", args[3]);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("écriture impossible : {e}");
                    ExitCode::FAILURE
                }
            },
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        // Mode interactif : compose un payload Labs à partir d'options CLI.
        Some("make") => {
            let mut payload = Payload::new();
            let mut mode = "V";
            let mut res: &str = "4";
            let mut fps: u32 = 60;
            let mut ev: f32 = 0.0;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--mode" => {
                        i += 1;
                        if let Some(m) = args.get(i) {
                            mode = m;
                        }
                    }
                    "--res" => {
                        i += 1;
                        if let Some(r) = args.get(i) {
                            res = r;
                        }
                    }
                    "--fps" => {
                        i += 1;
                        if let Some(f) = args.get(i).and_then(|s| s.parse().ok()) {
                            fps = f;
                        }
                    }
                    "--ev" => {
                        i += 1;
                        if let Some(e) = args.get(i).and_then(|s| s.parse().ok()) {
                            ev = e;
                        }
                    }
                    "--extra" => {
                        i += 1;
                        if let Some(x) = args.get(i) {
                            payload = match payload.push(x) {
                                Ok(p) => p,
                                Err(_) => {
                                    eprintln!("extra invalide");
                                    return ExitCode::FAILURE;
                                }
                            };
                        }
                    }
                    other => {
                        eprintln!("option inconnue : {other}");
                        return ExitCode::FAILURE;
                    }
                }
                i += 1;
            }
            let built = payload
                .mode(mode)
                .and_then(|p| p.resolution(res))
                .and_then(|p| p.fps(fps))
                .and_then(|p| p.ev(ev));
            match built {
                Ok(p) => {
                    let s = p.build();
                    println!("payload : {s}");
                    match qr::to_svg(&s, 10, 4) {
                        Ok(svg) => {
                            let out = format!("labs_{s}.svg");
                            match fs::write(&out, svg) {
                                Ok(()) => println!("QR écrit dans {out}"),
                                Err(e) => eprintln!("écriture impossible : {e}"),
                            }
                        }
                        Err(e) => eprintln!("{e}"),
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage : gopro_labs_qr list | raw <contenu> <sortie.svg> | make [--mode V] [--res 4] [--fps 60] [--ev -0.5] [--extra '!S']");
            ExitCode::FAILURE
        }
    }
}

// ======================= Point d'entrée =======================

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        return cli_main();
    }
    // Sans argument : interface graphique.
    match run_gui() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:?}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests_integration {
    use crate::{catalog_stats, write_png, labs::Payload};

    #[test]
    fn write_png_produit_un_fichier_valide() {
        let dir = std::env::temp_dir().join("gopro_labs_qr_tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test_qr.png");
        write_png("mVr4p60x-.5", &path).unwrap();
        assert!(path.exists());
        let meta = std::fs::metadata(&path).unwrap();
        assert!(meta.len() > 100, "PNG trop petit : {}", meta.len());
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[0..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn catalog_stats_est_coherent() {
        let (v2, v3, commun, v2o, v3o) = catalog_stats();
        assert!(v2 > 0 && v3 > 0, "catalogues vides : v2={v2} v3={v3}");
        assert_eq!(v2, commun + v2o, "v2 incohérent : {v2} != {commun}+{v2o}");
        assert_eq!(v3, commun + v3o, "v3 incohérent : {v3} != {commun}+{v3o}");
        assert!(commun > 0, "pas de settings communs");
    }

    #[test]
    fn payload_build_conforme() {
        let p = Payload::new()
            .mode("V").unwrap()
            .resolution("4").unwrap()
            .fps(60).unwrap()
            .ev(-0.5).unwrap();
        assert_eq!(p.build(), "mVr4p60x-.5");
    }
}
