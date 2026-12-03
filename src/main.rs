use gopro_labs_qr::{catalog::Catalog, qr};
use std::{env, fs, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("list") => {
            let cat = match Catalog::embedded() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("catalogue invalide : {e}");
                    return ExitCode::FAILURE;
                }
            };
            println!("Source : {} (vérifié HERO7 : {})", cat.source, cat.verified_for_hero7);
            for s in &cat.settings {
                println!("[{}] {} (id {}) — {}", s.mode, s.path, s.id, s.display_name);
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
        // Exemple documenté : vidéo 4K, 60 fps, EV -0.5.
        Some("example") => {
            use gopro_labs_qr::labs::{Mode, Payload};
            match Payload::new().mode(Mode::Video).and_then(|p| p.resolution("r4"))
                .and_then(|p| p.fps(60)).and_then(|p| p.ev(-0.5)) {
                Ok(p) => {
                    println!("{}", p.build());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage : gopro_labs_qr list | gopro_labs_qr raw <contenu> <sortie.svg>");
            ExitCode::FAILURE
        }
    }
}
