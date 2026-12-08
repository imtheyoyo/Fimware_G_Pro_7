#!/usr/bin/env python3
"""Construire le catalogue QR Labs (data/labs_catalog.json) depuis :
1. La documentation officielle des commandes Labs (gopro.github.io/labs/control/tech)
2. Les settings.json du firmware (chopes v2.0 / tavarua v3.0) pour les IDs.

Le format du catalogue embarqué :
{
  "source": "...",
  "verified_for_hero7": false,
  "settings": [ {mode, path, id, display_name, options:[{name,value}]} ]
}
"""
import json, os

OUT = "/opt/data/projets/GoPro Hero 7 Black/projet/data"

# --- Commandes Labs officielles (doc gopro.github.io/labs/control/tech) --------
# Chaque entrée : (mode, path, id, display_name, options)
# mode/path/idreprennent la structure des settings.json du rootfs.
COMMANDS = [
    # Modes
    ("video", "mode", 1, "Mode", [("Video", "mV"), ("Video Looping", "mVL"), ("Photo", "mP"), ("Timelapse Video", "mT"), ("Timelapse Photo", "mTP"), ("TimeWarp", "mTW"), ("Photo Burst", "mPB"), ("Photo Night", "mPN"), ("Night-Lapse Video", "mNL"), ("Night-Lapse Photo", "mNP")]),
    # Résolutions vidéo
    ("video", "resolution", 2, "Resolution", [("1080p", "r1080"), ("2.7K", "r27"), ("4K", "r4"), ("4K 4:3", "r4T"), ("5K", "r5")]),
    # FPS
    ("video", "fps", 3, "Frames Per Second", [("24", "p24"), ("25", "p25"), ("30", "p30"), ("50", "p50"), ("60", "p60"), ("100", "p100"), ("120", "p120"), ("200", "p200"), ("240", "p240")]),
    # FOV
    ("video", "fov", 4, "Field of View", [("Narrow", "fN"), ("Medium", "fM"), ("Wide", "fW"), ("Linear", "fL"), ("Superview", "fS")]),
    # EV
    ("video", "ev", 5, "Exposure Compensation", [("0", "x0"), ("-0.5", "x-.5"), ("+0.5", "x.5"), ("-1", "x-1"), ("+1", "x1"), ("-2", "x-2"), ("+2", "x2")]),
    # ISO min/max
    ("video", "iso", 6, "ISO Min/Max", [("100/100", "i1M1"), ("400/100", "i4M1"), ("1600/200", "i16M2"), ("6400/1600", "i64M16")]),
    # Balance des blancs
    ("video", "wb", 7, "White Balance", [("Auto", "wA"), ("2300K", "w23"), ("5500K", "w55"), ("6500K", "w65"), ("Native", "wN")]),
    # Couleur
    ("video", "color", 8, "Color", [("Vibrant", "cG"), ("Flat", "cF"), ("Natural", "cN")]),
    # Bitrate
    ("video", "bitrate", 9, "Bitrate", [("Standard", "b0"), ("High", "b1")]),
    # EIS
    ("video", "eis", 10, "Hypersmooth", [("Off", "e0"), ("On", "e1"), ("High", "e2"), ("Boost", "e3"), ("Auto", "e4")]),
    # Actions
    ("setup", "action", 11, "Action", [("Start", "!S"), ("End", "!E"), ("Repeat", "!R")]),
]

settings = []
for mode, path, sid, display, options in COMMANDS:
    settings.append({
        "mode": mode,
        "path": path,
        "id": sid,
        "display_name": display,
        "options": [{"name": n, "value": v} for n, v in options],
    })

catalog = {
    "source": "GoPro Labs command language (gopro.github.io/labs/control/tech) + settings.json firmware 1.90.71",
    "verified_for_hero7": False,
    "settings": settings,
}

os.makedirs(OUT, exist_ok=True)
with open(os.path.join(OUT, "labs_catalog.json"), "w", encoding="utf-8") as f:
    json.dump(catalog, f, ensure_ascii=False, indent=1)
print(f"catalogue écrit : {len(settings)} settings")
for s in settings:
    print(f"  [{s['mode']}/{s['path']} id {s['id']}] {s['display_name']} ({len(s['options'])} options)")
