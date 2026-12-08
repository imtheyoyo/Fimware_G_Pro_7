# gopro_labs_qr

Générateur de QR Codes GoPro Labs pour la HERO7 Black (firmware 1.90.71).

## Usage CLI

```
gopro_labs_qr list                                        # liste le catalogue
gopro_labs_qr raw "<contenu>" sortie.svg                    # QR d'un payload brut
gopro_labs_qr make --mode V --res 4 --fps 60 --ev -0.5      # payload composé + QR SVG
gopro_labs_qr diff                                           # compare v2.0 vs v3.0
```

## Interface graphique (Windows)

Le sous-crate `gui/` fournit une fenêtre eframe/egui :

```
cd gui && cargo run --release        # ou : cargo build --release --manifest-path gui/Cargo.toml
```

Fonctionnalités : composition de payload (mode/résolution/fps/EV/extras),
rendu QR en temps réel, export SVG/PNG, exploration du catalogue avec filtre.

Le format des commandes Labs suit la documentation officielle :
https://gopro.github.io/labs/control/tech (chaîne ASCII unique, sans
délimiteur, ordre séquentiel : `mVr4p60x-.5` = vidéo 4K 60fps EV -0.5).

**Validé sur caméra réelle** (HERO7 Labs v1.90.71, 2026-12-08) : le payload
`mVr4p60x-.5` est scanné et l'exposition -0.5 EV appliquée.

## Build

```
cargo build --release    # binaire target/release/gopro_labs_qr
cargo test --release      # 4 tests unitaires
cd gui && cargo build --release   # binaire gui/target/release/gopro_labs_qr_gui
```

## Données

- `data/labs_catalog.json` — catalogue embarqué (build-time include).
- `data/labs_catalog_v0.json` / `v8.json` — settings.json extraits du
  firmware (v3.0 tavarua / v2.0 chopes), source du mapping interne.
- `tools/extract_json.py` — extraction des JSON depuis DATA.bin.
- `tools/build_catalog.py` — reconstruction du catalogue embarqué.
