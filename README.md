# gopro_labs_qr

Générateur de QR Codes GoPro Labs pour la HERO7 Black (firmware 1.90.71).

## Usage

```
gopro_labs_qr list                                        # liste le catalogue
gopro_labs_qr raw "<contenu>" sortie.svg                    # QR d'un payload brut
gopro_labs_qr make --mode V --res 4 --fps 60 --ev -0.5      # payload composé + QR SVG
```

Le format des commandes Labs suit la documentation officielle :
https://gopro.github.io/labs/control/tech (chaîne ASCII unique, sans
délimiteur, ordre séquentiel : `mVr4p60x-.5` = vidéo 4K 60fps EV -0.5).

## Build

```
cargo build --release    # binaire target/release/gopro_labs_qr
cargo test --release      # 4 tests unitaires
```

## Données

- `data/labs_catalog.json` — catalogue embarqué (build-time include).
- `data/labs_catalog_v0.json` / `v8.json` — settings.json extraits du
  firmware (v3.0 tavarua / v2.0 chopes), source du mapping interne.
- `tools/extract_json.py` — extraction des JSON depuis DATA.bin.
- `tools/build_catalog.py` — reconstruction du catalogue embarqué.
