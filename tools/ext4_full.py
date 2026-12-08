#!/usr/bin/env python3
"""Parseur ext4 extent-aware complet : arborescence + extraction settings.json.

Remise à zéro Temps 1 — Python pur, aucun outil externe.
Stratégie : trouver la table d'inodes via le scan de densité, parser les
inodes (mode/size/extents), reconstruire l'arborescence depuis la racine,
extraire les fichiers JSON de settings Labs.
"""
import struct, json, os, sys

DATA = "/opt/data/projets/GoPro Hero 7 Black/Firmware_HERO7_Black_v1.90.71/DATA.bin"
OUT_DIR = "/opt/data/projets/GoPro Hero 7 Black/projet/data"

with open(DATA, "rb") as f:
    FULL = f.read()
IMG = FULL[0x4460F90:]  # début partition ext4 (vérifié : signature 0xEF53)
bs = 4096
n = len(IMG)

# --- 1. Localiser la table d'inodes principale -------------------------------
# Un inode 128 o valide : mode dans l'ensemble plausible, size cohérent,
# et i_block soit blocs directs soit extents (magic 0xF30A).
VALID_MODES = {0x41ED, 0x81A4, 0xA1FF, 0x81A5, 0x41FF, 0x8180, 0x81A6,
               0x81A7, 0x81A2, 0x81A0, 0x81A1, 0x81AC, 0x41A4, 0x4180,
               0x81ED, 0xA1ED, 0x8000, 0x4000}

def inode_valid(raw):
    if len(raw) < 128:
        return False
    mode = struct.unpack_from("<H", raw, 0)[0]
    if mode not in VALID_MODES:
        return False
    size = struct.unpack_from("<I", raw, 4)[0]
    if size > 50_000_000:
        return False
    return True

# Densité par bloc
dens = []
for bn in range(0, n // bs):
    blk = IMG[bn * bs:(bn + 1) * bs]
    cnt = 0
    for o in range(0, bs, 128):
        if inode_valid(blk[o:o + 128]):
            cnt += 1
    dens.append(cnt)

# Plus longue région continue densité >= 24
best_start = best_len = cur_start = cur_len = 0
for i, d in enumerate(dens):
    if d >= 24:
        if cur_start is None:
            cur_start = i
            cur_len = 1
        else:
            cur_len += 1
        if cur_len > best_len:
            best_start, best_len = cur_start, cur_len
    else:
        cur_start = None
        cur_len = 0
print(f"région inodes: blocs {best_start}..{best_start+best_len-1}")

# La table commence peut-être avant (inodes 0-128 vides/zéros).
# Chercher le début : inode 2 = racine dir. Scanner les blocs de la région
# et du bloc précédent pour trouver un inode dir avec des entrées non vides.
def read_inode_at(byte_off):
    raw = IMG[byte_off:byte_off + 128]
    if not inode_valid(raw):
        return None
    mode = struct.unpack_from("<H", raw, 0)[0]
    size = struct.unpack_from("<I", raw, 4)[0]
    return {"off": byte_off, "mode": mode, "size": size, "raw": raw}

def read_block(bn):
    return IMG[bn * bs:(bn + 1) * bs]

def get_file_data(inode):
    """Contenu d'un inode : extents ou blocs directs."""
    raw = inode["raw"]
    size = inode["size"]
    first = struct.unpack_from("<I", raw, 40)[0]
    data = b""
    # Extents ? magic 0xF30A dans les 16 premiers bits
    if (first & 0xFFFF) == 0xF30A or (first >> 16) == 0xF30A:
        off = 40
        while off + 12 <= len(raw) and len(data) < size:
            ei_block, ei_len = struct.unpack_from("<IH", raw, off)
            if ei_len == 0:
                break
            blk = ei_block & 0x00FFFFFF
            for b in range(blk, blk + ei_len):
                data += read_block(b)
                if len(data) >= size:
                    break
            off += 12
        return data[:size]
    # Blocs directs (15 pointeurs @40)
    blocks = struct.unpack_from("<15I", raw, 40)
    for bn in blocks:
        if bn == 0:
            break
        data += read_block(bn)
        if len(data) >= size:
            break
    return data[:size]

def dir_entries(inode):
    data = get_file_data(inode)
    entries = []
    o = 0
    while o + 8 <= len(data):
        ino, rec_len, name_len, ftype = struct.unpack_from("<IBB B", data, o)
        if rec_len == 0:
            break
        name = data[o + 8:o + 8 + name_len].decode("utf-8", errors="replace")
        entries.append((ino, name, ftype))
        o += rec_len
    return entries

# --- 2. Trouver la racine ---------------------------------------------------
# La racine est un inode dir dont les entrées pointent vers des inodes valides.
# On scanne tous les inodes dir de la région + marges.
root_candidate = None
for bn in range(max(0, best_start - 2), best_start + best_len + 2):
    blk = IMG[bn * bs:(bn + 1) * bs]
    for o in range(0, bs, 128):
        raw = blk[o:o + 128]
        if not inode_valid(raw):
            continue
        mode = struct.unpack_from("<H", raw, 0)[0]
        if (mode & 0xF000) != 0x4000:
            continue
        size = struct.unpack_from("<I", raw, 4)[0]
        if size == 0 or size > 1_000_000:
            continue
        try:
            entries = dir_entries({"off": bn * bs + o, "mode": mode, "size": size, "raw": raw})
        except Exception:
            continue
        real = [e for e in entries if e[0] != 0 and e[1] not in (".", "..")]
        if len(real) >= 2:
            root_candidate = (bn * bs + o, entries)
            print(f"racine candidate @0x{bn*bs+o:x}: {len(entries)} entrées")
            break
    if root_candidate:
        break

if root_candidate is None:
    sys.exit("racine introuvable")

# --- 3. Parcours complet de l'arborescence ------------------------------------
visited = set()
found_files = []  # (path, inode_off)

def walk(ino, path, depth=0):
    if depth > 15 or ino in visited or ino == 0:
        return
    visited.add(ino)
    # Chercher l'inode : il est dans la région ou ailleurs. On calcule son
    # décalage via la table : table_start_block + ino*128.
    # Mais la table exacte commence où ? On utilise une recherche directe :
    # l'inode est à un décalage multiple de 128. On construit un index paresseux.
    inode = find_inode_by_number(ino)
    if inode is None:
        return
    mode = inode["mode"]
    if (mode & 0xF000) == 0x4000:
        for child_ino, name, ftype in dir_entries(inode):
            child_path = f"{path}/{name}" if path else name
            walk(child_ino, child_path, depth + 1)
    else:
        found_files.append((path, inode["off"]))

# Index : numéro d'inode -> décalage. La table commence à un bloc inconnu ;
# on construit un dict en scannant la région dense + les blocs voisins.
inode_index = {}
for bn in range(max(0, best_start - 1), min(len(dens), best_start + best_len + 1)):
    blk = IMG[bn * bs:(bn + 1) * bs]
    for o in range(0, bs, 128):
        raw = blk[o:o + 128]
        if inode_valid(raw):
            # Numéro d'inode implicite = (décalage absolu - table_start)/128
            # On ne connaît pas table_start ; on indexe par décalage//128 et
            # on résout après.
            pass

# Approchesimple : la table d'inodes est continue ; le numéro d'inode =
# (off - table_base)//128. On cherche table_base en testant que l'inode 2
# (racine) a le mode dir attendu.
table_base = None
for candidate in range(best_start * bs - 4 * bs, (best_start + 2) * bs):
    if candidate % 128 != 0:
        continue
    off2 = candidate + 2 * 128
    if off2 + 128 > len(IMG):
        continue
    raw = IMG[off2:off2 + 128]
    if inode_valid(raw):
        mode = struct.unpack_from("<H", raw, 0)[0]
        if (mode & 0xF000) == 0x4000:
            table_base = candidate
            break
print(f"table_base candidate: {table_base}")

def find_inode_by_number(ino):
    if table_base is None:
        return None
    off = table_base + ino * 128
    if off + 128 > len(IMG):
        return None
    raw = IMG[off:off + 128]
    if not inode_valid(raw):
        return None
    mode = struct.unpack_from("<H", raw, 0)[0]
    size = struct.unpack_from("<I", raw, 4)[0]
    return {"off": off, "mode": mode, "size": size, "raw": raw}

# Parcours depuis la racine (inode 2)
walk(2, "")
print(f"fichiers trouvés: {len(found_files)}")
for path, off in found_files[:20]:
    print(f"  {path}")

# --- 4. Extraire les settings.json Labs ----------------------------------------
os.makedirs(OUT_DIR, exist_ok=True)
extracted = 0
for path, off in found_files:
    base = os.path.basename(path)
    if "settings" not in base.lower():
        continue
    inode = find_inode_by_number(0)  # placeholder
    # Reconstruire l'inode depuis son offset
    raw = IMG[off:off + 128]
    size = struct.unpack_from("<I", raw, 4)[0]
    fake = {"off": off, "mode": struct.unpack_from("<H", raw, 0)[0], "size": size, "raw": raw}
    data = get_file_data(fake)
    out_name = path.replace("/", "_")
    out_path = os.path.join(OUT_DIR, out_name)
    with open(out_path, "wb") as f:
        f.write(data)
    extracted += 1
    print(f"extrait: {out_path} ({len(data):,} o)")
    if path.endswith(".json"):
        try:
            j = json.loads(data.decode("utf-8", errors="replace"))
            print(f"  JSON valide: {list(j.keys())[:6]}")
        except Exception as e:
            print(f"  JSON invalide: {e}")
print(f"total extrait: {extracted}")
