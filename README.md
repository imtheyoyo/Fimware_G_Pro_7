# GoPro Labs QR — générateur de QR Codes (Windows, Rust)

Outil pour créer des QR Codes permettant d'utiliser les fonctionnalités **GoPro Labs** sur une HERO7 Black (firmware Labs v1.90.71).

## État

| Élément | État |
|---|---|
| Catalogue des réglages et commandes (`data/labs_catalog.json`, extrait du firmware) | Fait — non confirmé pour la HERO7 |
| Rendu QR → SVG à partir d'un contenu brut (`gopro_labs_qr raw`) | Écrit — **non compilé** (registre crates bloqué lors du développement) |
| Encodage des réglages en contenu QR (`labs::encode_settings`) | **Bloqué** — format du contenu non vérifié |
| Interface graphique Windows | Non commencée |

## Utilisation (prévue)

```
cargo run -- list                       # liste les réglages du catalogue
cargo run -- raw "<contenu>" out.svg    # QR à partir d'un contenu fourni
```

## Points à vérifier avant d'aller plus loin

1. Format exact du contenu d'un QR Labs (URL, chaîne encodée, séquence de commandes, `!R`…).
2. Version du catalogue correspondant à la HERO7 (`chopes` v2.0 ou `tavarua` v3.0).
3. Compilation et tests sur Windows (`cargo build --release`).

## Avertissement

Projet non officiel, sans lien avec GoPro. À utiliser sur un appareil dont vous êtes propriétaire, à vos risques.
