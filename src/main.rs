use gopro_labs_qr::{catalog::Catalog, labs::Payload, qr};
use std::{collections::BTreeMap, env, fs, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        // Comparaison des deux catalogues firmware (v2.0 chopes vs v3.0 tavarua).
        Some("diff") => {
            let dual = match gopro_labs_qr::catalog::DualCatalog::load() {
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
