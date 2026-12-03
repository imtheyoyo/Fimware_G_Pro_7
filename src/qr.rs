//! Rendu d'un contenu en QR Code SVG (sans dépendance image).

use qrcode::{Color, QrCode};

#[derive(Debug)]
pub enum RenderError {
    Qr(String),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::Qr(m) => write!(f, "erreur QR : {m}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Renvoie un document SVG contenant le QR Code de `content`.
/// `module_px` = taille d'un module en pixels, `quiet` = marge en modules.
pub fn to_svg(content: &str, module_px: u32, quiet: u32) -> Result<String, RenderError> {
    let code = QrCode::new(content.as_bytes()).map_err(|e| RenderError::Qr(format!("{e:?}")))?;
    let width = code.width() as u32;
    let total = width + 2 * quiet;
    let size = total * module_px;
    let colors = code.to_colors();

    let mut svg = String::new();
    svg.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {total} {total}">"#
    ));
    svg.push_str(&format!(r#"<rect width="{total}" height="{total}" fill="white"/>"#));
    for (i, c) in colors.iter().enumerate() {
        if *c == Color::Dark {
            let x = (i as u32 % width) + quiet;
            let y = (i as u32 / width) + quiet;
            svg.push_str(&format!(r#"<rect x="{x}" y="{y}" width="1" height="1" fill="black"/>"#));
        }
    }
    svg.push_str("</svg>");
    Ok(svg)
}
