// Interface graphique — générateur de QR Codes GoPro Labs (HERO7 Black).
//
// Frontend eframe/egui au-dessus de la lib `gopro_labs_qr` : la logique
// (payload, catalogue, QR) reste dans le crate parent ; ici on ne fait que
// présenter et enregistrer.
use eframe::egui;
use gopro_labs_qr::{catalog::Catalog, labs::Payload, qr};
use std::io::Write;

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
    match gopro_labs_qr::catalog::DualCatalog::load() {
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

/// Options de paramètres courantes (mode, résolution, FPS).
const MODE_OPTIONS: &[&str] = &["V", "P", "T", "TW", "TV", "NV", "NP"];
const RES_OPTIONS: &[&str] = &["4", "4T", "4K", "27", "2.7K", "1080", "960", "720", "WIDE"];
const FPS_OPTIONS: &[&str] = &["24", "25", "30", "50", "60", "100", "120", "200", "240"];

impl App {
    /// Reconstruit le payload à partir des champs, régénère le QR et sa texture.
    fn rebuild(&mut self, ctx: &egui::Context) {
        let fps: u32 = self.fps.trim().parse().unwrap_or(0);
        let ev: f32 = self.ev.trim().parse().unwrap_or(0.0);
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
            .set_file_name(&format!("labs_{}.svg", self.qr_content))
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
            .set_file_name(&format!("labs_{}.png", self.qr_content))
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
                                ui.selectable_value(&mut self.mode, opt.to_string(), *opt);
                            }
                        });
                    ui.label("Rés.");
                    egui::ComboBox::from_id_salt("res_combo")
                        .selected_text(&self.res)
                        .show_ui(ui, |ui| {
                            for opt in RES_OPTIONS {
                                ui.selectable_value(&mut self.res, opt.to_string(), *opt);
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("FPS");
                    egui::ComboBox::from_id_salt("fps_combo")
                        .selected_text(&self.fps)
                        .show_ui(ui, |ui| {
                            for opt in FPS_OPTIONS {
                                ui.selectable_value(&mut self.fps, opt.to_string(), *opt);
                            }
                        });
                    ui.label("EV");
                    ui.text_edit_singleline(&mut self.ev);
                });
                ui.horizontal(|ui| {
                    ui.label("Extras (1 par ligne)");
                });
                let mut extras = self.extras.clone();
                if ui.text_edit_multiline(&mut extras).changed() {
                    self.extras = extras;
                }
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
}

fn main() -> eframe::Result<()> {
    // Hook de panique installé dès le début : tout panic est journalisé dans datas\gui.log.
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("PANIC: {info}");
        log(&msg);
        eprintln!("{msg}");
    }));
    // Version portable : le répertoire de travail est datas\ (côté exécutable).
    if let Ok(_) = std::env::set_current_dir(datas_dir()) {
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
        if let Ok(_) = std::process::Command::new("powershell")
            .args([
                "-Command",
                &format!(
                    "[System.Reflection.Assembly]::LoadWithPartialName('System.Windows.Forms') | Out-Null; [System.Windows.Forms.MessageBox]::Show('{}', 'GoPro Labs QR')",
                    msg.replace('\'', "''")
                ),
            ])
            .status()
        {
            // best effort
        }
    }
    result
}