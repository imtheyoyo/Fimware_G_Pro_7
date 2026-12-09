# gopro_labs_qr

Générateur de QR Codes GoPro Labs pour la HERO7 Black (firmware 1.90.71).
**Un seul fichier source : `src/main.rs`** (logique métier + GUI + CLI).

## Usage

```
gopro_labs_qr                                        # interface graphique
gopro_labs_qr list                                     # liste le catalogue
gopro_labs_qr raw "<contenu>" sortie.svg               # QR d'un payload brut
gopro_labs_qr make --mode V --res 4 --fps 60 --ev -0.5 # payload composé + QR SVG
gopro_labs_qr diff                                      # compare v2.0 vs v3.0
```

## Interface graphique

Une fenêtre eframe/egui (backend glow/OpenGL, compatible Windows) :
composition de payload (mode/résolution/fps/EV/extras avec descriptions),
validation des combinaisons supportées par la HERO7 Black (ex. pas de 4K@240fps),
rendu QR en temps réel, export SVG/PNG, presets sauvegardés, exploration du
catalogue avec filtre, résumé synthétique des choix.

**Version portable** : tout (journal, presets, état, QR exportés) est écrit dans
le sous-dossier `datas\` à côté de l'exécutable. Rien n'est écrit ailleurs.

Le format des commandes Labs suit la documentation officielle :
https://gopro.github.io/labs/control/tech (chaîne ASCII unique, sans
délimiteur, ordre séquentiel : `mVr4p60x-.5` = vidéo 4K 60fps EV -0.5).

**Validé sur caméra réelle** (HERO7 Labs v1.90.71, 2026-12-08) : le payload
`mVr4p60x-.5` est scanné et l'exposition -0.5 EV appliquée.

## Build

```
cargo build --release    # binaire unique target/release/gopro_labs_qr.exe
cargo test --release      # 7 tests (4 labs + 3 intégration)
```

## Données

- `data/labs_catalog.json` — catalogue embarqué (build-time include).
- `data/labs_catalog_v0.json` / `v8.json` — settings.json extraits du
  firmware (v3.0 tavarua / v2.0 chopes), source du mapping interne.
- `tools/extract_json.py` — extraction des JSON depuis DATA.bin.
- `tools/build_catalog.py` — reconstruction du catalogue embarqué.
