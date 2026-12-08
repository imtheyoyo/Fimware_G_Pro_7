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
