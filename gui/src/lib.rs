// Logique testable de la GUI (rasterisation, stats), séparée du binaire.
pub use crate::app::{catalog_stats, write_png};

mod app {
    //! Logique pure : stats duales du catalogue + écriture PNG.
    use gopro_labs_qr::catalog::DualCatalog;

    /// Stats duales (v2/v3) pour l'affichage ; tout à zéro en cas d'erreur.
    pub fn catalog_stats() -> (usize, usize, usize, usize, usize) {
        match DualCatalog::load() {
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

    /// Écrit le QR en PNG (module de 20 px, marge 4).
    pub fn write_png(content: &str, path: &std::path::Path) -> Result<(), String> {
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
}
