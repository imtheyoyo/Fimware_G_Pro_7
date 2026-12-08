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
