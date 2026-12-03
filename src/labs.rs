//! Construction des contenus de QR Codes GoPro Labs.
//!
//! Format (source : https://gopro.github.io/labs/control/tech) :
//! - une chaîne ASCII unique, sans délimiteur ; les espaces ne servent que dans les guillemets ;
//! - les commandes s'exécutent dans l'ordre ;
//! - les réglages sont adressés par code (`mV`, `r4`, `p60`, `x-.5`…) ;
//! - les actions commencent par `!` (`!S` démarrer, `!E` arrêter, `!2N` pause, `!R` répéter).
//!
//! Ce module ne couvre que le sous-ensemble ci-dessous ; le reste passe par `raw`.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum LabsError {
    /// Caractère non ASCII (ex. guillemets typographiques) — interdit par le format.
    NonAscii(char),
    /// Valeur hors du format documenté.
    InvalidValue(String),
}

impl fmt::Display for LabsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LabsError::NonAscii(c) => write!(f, "caractère non ASCII interdit : {c:?}"),
            LabsError::InvalidValue(m) => write!(f, "valeur invalide : {m}"),
        }
    }
}

impl std::error::Error for LabsError {}

/// Mode de capture (codes documentés).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Video,
    VideoLooping,
    Photo,
    Timelapse,
    Burst,
    PhotoNight,
}

impl Mode {
    fn code(self) -> &'static str {
        match self {
            Mode::Video => "mV",
            Mode::VideoLooping => "mVL",
            Mode::Photo => "mP",
            Mode::Timelapse => "mT",
            Mode::Burst => "mPB",
            Mode::PhotoNight => "mPN",
        }
    }
}

/// Résolutions documentées (codes exacts de la référence).
const RESOLUTIONS: &[&str] = &["r1", "r10", "r1080", "r4", "r4T", "r4X", "r4V", "r5", "r8"];

/// Constructeur de payload : chaque méthode ajoute des commandes dans l'ordre.
#[derive(Debug, Default, Clone)]
pub struct Payload {
    buf: String,
}

impl Payload {
    pub fn new() -> Self {
        Self::default()
    }

    fn push(mut self, s: &str) -> Result<Self, LabsError> {
        if let Some(c) = s.chars().find(|c| !c.is_ascii()) {
            return Err(LabsError::NonAscii(c));
        }
        self.buf.push_str(s);
        Ok(self)
    }

    pub fn mode(self, m: Mode) -> Result<Self, LabsError> {
        self.push(m.code())
    }

    /// Résolution parmi les codes documentés, ex. `"r4"`.
    pub fn resolution(self, code: &str) -> Result<Self, LabsError> {
        if !RESOLUTIONS.contains(&code) {
            return Err(LabsError::InvalidValue(format!("résolution inconnue : {code}")));
        }
        self.push(code)
    }

    /// Fréquence d'image en vidéo (`p24` à `p240`).
    pub fn fps(self, fps: u32) -> Result<Self, LabsError> {
        if !(24..=240).contains(&fps) {
            return Err(LabsError::InvalidValue(format!("fps hors plage : {fps}")));
        }
        self.push(&format!("p{fps}"))
    }

    /// Compensation d'exposition, de -5.0 à +5.0 par pas, écrite comme `x-.5` / `x1.5`.
    pub fn ev(self, ev: f32) -> Result<Self, LabsError> {
        if !(-5.0..=5.0).contains(&ev) || (ev * 10.0).fract().abs() > 1e-4 {
            return Err(LabsError::InvalidValue(format!("EV invalide : {ev}")));
        }
        let s = format!("{ev}");
        // "0.5" -> ".5", "-0.5" -> "-.5" (format documenté)
        let s = s.replacen("0.", ".", 1);
        let s = if s == "." || s == "-." { "0".to_string() } else { s };
        self.push(&format!("x{s}"))
    }

    /// Démarrer la capture (`!S`).
    pub fn start_capture(self) -> Result<Self, LabsError> {
        self.push("!S")
    }

    /// Arrêter la capture (`!E`).
    pub fn end_capture(self) -> Result<Self, LabsError> {
        self.push("!E")
    }

    /// Pause de `seconds` secondes (`!nN`). Au-delà de 9 s, la caméra s'éteint : refusé ici.
    pub fn pause(self, seconds: u32) -> Result<Self, LabsError> {
        if !(1..=9).contains(&seconds) {
            return Err(LabsError::InvalidValue(
                "pause hors 1-9 s (plus de 9 s éteint la caméra)".into(),
            ));
        }
        self.push(&format!("!{seconds}N"))
    }

    /// Répéter tout le script (`!R`). Ne jamais y mettre `!O` (arrêt) : le script s'arrêterait.
    pub fn repeat(self) -> Result<Self, LabsError> {
        self.push("!R")
    }

    /// Ajoute une chaîne telle quelle (contrôle total, sans validation).
    pub fn raw(self, s: &str) -> Result<Self, LabsError> {
        self.push(s)
    }

    pub fn build(self) -> String {
        self.buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_4k_60_ev() {
        let p = Payload::new()
            .mode(Mode::Video).unwrap()
            .resolution("r4").unwrap()
            .fps(60).unwrap()
            .ev(-0.5).unwrap()
            .build();
        assert_eq!(p, "mVr4p60x-.5");
    }

    #[test]
    fn ev_positive_and_zero() {
        assert_eq!(Payload::new().ev(1.5).unwrap().build(), "x1.5");
        assert_eq!(Payload::new().ev(0.0).unwrap().build(), "x0");
    }

    #[test]
    fn photo_and_actions() {
        let p = Payload::new().mode(Mode::Photo).unwrap()
            .start_capture().unwrap()
            .pause(2).unwrap()
            .repeat().unwrap()
            .build();
        assert_eq!(p, "mP!S!2N!R");
    }

    #[test]
    fn rejects_bad_values() {
        assert!(Payload::new().resolution("r99").is_err());
        assert!(Payload::new().fps(10).is_err());
        assert!(Payload::new().ev(0.25).is_err());
        assert!(Payload::new().pause(10).is_err());
        assert_eq!(
            Payload::new().raw("“").unwrap_err(),
            LabsError::NonAscii('“')
        );
    }
}
