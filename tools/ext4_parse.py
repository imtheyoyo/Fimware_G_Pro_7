#!/usr/bin/env python3
"""Parseur ext4 complet en Python pur (remise à zéro Temps 1).

Localise l'image ext4 du rootfs dans DATA.bin, parse le GDT + tables
d'inodes + blocs de données, reconstruit l'arborescence, puis extrait les
fichiers settings.json GoPro Labs.

Layout ext4 :
- Superblock au décalage 1024 de la partition (signature 0xEF53 @ sb+56).
- Groupes de blocs : descripteur de groupe (32 o) chaque bloc de groupe.
- Table d'inodes : bg_inode_table du descripteur de groupe.
- Inode 128 o : mode u16@0, uid u16@2, size_lo u32@4, size_hi u32@104
  (avec extent flag), blocs @40 (extent index + count), etc.
"""
import struct, json, os, sys

DATA = "/opt/data/projets/GoPro Hero 7 Black/Firmware_HERO7_Black_v1.90.71/DATA.bin"
OUT_DIR = "/opt/data/projets/GoPro Hero 7 Black/projet/data"

with open(DATA, "rb") as f:
    FULL = f.read()

# Localiser le superblock ext4 : signature 0xEF53 au décalage 56 du SB,
# le SB étant au décalage 1024 de la partition. On cherche la PREMIÈRE
# occurrence dont le décalage relatif est 1024+56=1080 (modulo 1024 => 56).
SIG = b"\x53\xef"
PART_OFF = None
off = 0
while True:
    i = FULL.find(SIG, off)
    if i < 0:
        break
    off = i + 1
    # La signature est au décalage 56 du superblock, qui est au décalage 1024
    # de la partition. Donc i % 1024 == 56 SI le début de partition est aligné
    # sur 1024. Sinon, chercher directement : le SB fait 1024 o et commence
    # au décalage 1024 de la partition => signature à partition+1080.
    # On teste : signature trouvée, déballer les champs du SB à i-56 et
    # valider la cohérence (log_block_size <= 6, inodes_count plausible).
    sb = i - 56
    if sb < 0:
        continue
    try:
        log_bs = struct.unpack_from("<I", FULL, sb + 24)[0]
        inodes = struct.unpack_from("<I", FULL, sb + 0)[0]
        blocks = struct.unpack_from("<I", FULL, sb + 4)[0]
    except struct.error:
        continue
    if log_bs <= 6 and 0 < inodes < 10_000_000 and 0 < blocks < 100_000_000:
        PART_OFF = sb - 1024  # début de partition
        break
if PART_OFF is None:
    sys.exit("superblock ext4 introuvable")
print(f"début partition ext4 : 0x{PART_OFF:x}")
IMG = FULL[PART_OFF:]

# --- Superblock -----------------------------------------------------------
SB_OFF = 1024  # dans l'image
def sb_u32(off): return struct.unpack_from("<I", IMG, SB_OFF + off)[0]
def sb_u16(off): return struct.unpack_from("<H", IMG, SB_OFF + off)[0]

inodes_count = sb_u32(0x00)
blocks_count = sb_u32(0x04)
log_bs = sb_u32(0x18)
bs = 1024 << log_bs
blocks_per_group = sb_u32(0x20)
inodes_per_group = sb_u32(0x28)
print(f"ext4: inodes={inodes_count:,} blocks={blocks_count:,} bs={bs} ipg={inodes_per_group}")

num_groups = (blocks_count + blocks_per_group - 1) // blocks_per_group
print(f"groupes: {num_groups}")

# --- Descripteurs de groupe ------------------------------------------------
# Table des descripteurs de groupe : premier groupe au décalage du groupe 0,
# chaque descripteur fait 32 octets, répartis dans le bloc de groupe (offset
# variable selon la taille de groupe). Pour un fs de 25 922 blocs de 16 Ko =
# ~406 Mo, un seul(descripteurs sont dans le bloc 1 du groupe 0 en général ?)
# En fait : les descripteurs de groupe occupent les blocs du "group descriptor
# table" qui commence au premier bloc libre du groupe 0. On calcule via
# s_first_data_block et le layout standard : GDT commence au bloc suivant le
# bloc de superblock/backups du groupe 0.
# Simplification : on scanne les blocs du groupe 0 pour trouver le GDT en
# cherchant des bg_inode_table cohérents.
def read_block(bn):
    return IMG[bn * bs : (bn + 1) * bs]

# Chercher le GDT : motif répété de descripteurs (32 o chacun) avec
# bg_block_bitmap, bg_inode_bitmap, bg_inode_table cohérents.
gdt_blocks = []
for bn in range(1, min(64, num_groups * blocks_per_group)):
    blk = read_block(bn)
    # Un descripteur valide : bg_inode_table < blocks_count et bg_free_inodes_count plausible
    ok = 0
    for off in range(0, bs - 32, 32):
        itable = struct.unpack_from("<I", blk, off)[0]
        if 0 < itable < blocks_count:
            ok += 1
    if ok >= 4:
        gdt_blocks.append(bn)
print(f"blocs candidats GDT: {[hex(b) for b in gdt_blocks[:5]]}")

# Pour chaque candidat, lire tous les descripteurs et valider la cohérence.
def parse_gdt(bn):
    blk = read_block(bn)
    descs = []
    for off in range(0, bs, 32):
        bg_block_bitmap, bg_inode_bitmap, bg_inode_table = struct.unpack_from("<III", blk, off)
        bg_free_blocks, bg_free_inodes, bg_used_dirs, bg_flags = struct.unpack_from("<HHHH", blk, off + 12)
        if bg_inode_table == 0 and bg_free_inodes == 0:
            continue  # fin de table
        descs.append((bg_block_bitmap, bg_inode_bitmap, bg_inode_table))
    return descs

for bn in gdt_blocks[:3]:
    descs = parse_gdt(bn)
    valid = [d for d in descs if 0 < d[2] < blocks_count]
    print(f"GDT @bloc {bn}: {len(descs)} descripteurs, {len(valid)} valides")
    if len(valid) >= 2:
        # Valider : inode_table croissant, free_inodes cohérents
        print(f"  premiers inode_table: {[hex(d[2]) for d in valid[:6]]}")
