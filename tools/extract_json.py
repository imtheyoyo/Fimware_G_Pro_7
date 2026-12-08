#!/usr/bin/env python3
"""Extraire tous les JSON Labs complets de l'image +语境 (chemins)."""
import struct, json, os

DATA = "/opt/data/projets/GoPro Hero 7 Black/Firmware_HERO7_Black_v1.90.71/DATA.bin"
OUT = "/opt/data/projets/GoPro Hero 7 Black/projet/data"
with open(DATA, "rb") as f:
    FULL = f.read()

# 1) Tous les début de JSON Labs : {"version":
marker = b'{"version":'
positions = []
off = 0
while True:
    i = FULL.find(marker, off)
    if i < 0:
        break
    positions.append(i)
    off = i + 1
print(f"début de JSON Labs: {len(positions)} -> {[hex(p) for p in positions[:20]]}")

# 2) Pour chaque position, extraire le JSON complet par balance d'accolades
extracted = []
for start in positions:
    depth = 0
    j = start
    end = start
    while j < len(FULL):
        c = FULL[j]
        if c == 0x7B:
            depth += 1
        elif c == 0x7D:
            depth -= 1
            if depth == 0:
                end = j + 1
                break
        j += 1
    blob = FULL[start:end]
    try:
        data = json.loads(blob.decode("utf-8", errors="replace"))
        extracted.append((start, blob, data))
        print(f"  @0x{start:x}: JSON valide, {len(blob):,} o, keys={list(data.keys())[:5]}")
    except Exception as e:
        print(f"  @0x{start:x}: invalide ({e})")

# 3) Contexte : chercher les chemins /usr/local/gopro/etc/ autour
for start, blob, data in extracted:
    # Chercher le chemin du fichier source dans les 4 Ko précédents
    ctx = FULL[max(0, start-4096):start]
    # Chercher "gopro" ou "etc" ou un chemin
    idx = ctx.rfind(b"gopro")
    if idx >= 0:
        print(f"  contexte gopro avant 0x{start:x}: {ctx[idx:idx+80]!r}")
    idx2 = ctx.rfind(b"settings.json")
    if idx2 >= 0:
        print(f"  contexte settings.json avant 0x{start:x}: {ctx[idx2:idx2+60]!r}")

os.makedirs(OUT, exist_ok=True)
for k, (start, blob, data) in enumerate(extracted):
    path = os.path.join(OUT, f"labs_catalog_v{k}.json")
    with open(path, "wb") as f:
        f.write(blob)
    print(f"écrit: {path} ({len(blob):,} o)")
