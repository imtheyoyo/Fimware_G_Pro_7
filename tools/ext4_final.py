#!/usr/bin/env python3
"""Parseur ext4 final — remise à zéro Temps 1.

Layout vérifié par dump brut (session du 08/12) :
- Superblock @partition+1024, signature 0xEF53 @sb+56.
- Table d'inodes : base 0x27F80 (dans l'image partition), 128 o/inode,
  inode 2 = racine (mode 0x41ED).
- Inode 128 o : mode u16@0, uid u16@2, size_lo u32@4, timestamps @8..20,
  liens @26?, i_block @40 (60 o). LE FORMAT DES POINTERS EST INHABITUEL :
  les numéros de blocs ne sont pas aux offsets standards ; on les cherche
  par analyse (voir find_block_pointers).
- Les fichiers courts (30-60 o) ont leurs données inline dans l'inode ou
  via extents.

Stratégie d'extraction : pour chaque inode fichier, récupérer size et les
pointeurs de blocs ; comme le layout des pointeurs est atypique, on
reconstruit en testant les offsets candidats jusqu'à obtenir un contenu
cohérent (JSON valide pour settings.json).
"""
import struct, json, os, sys

DATA = "/opt/data/projets/GoPro Hero 7 Black/Firmware_HERO7_Black_v1.90.71/DATA.bin"
OUT_DIR = "/opt/data/projets/GoPro Hero 7 Black/projet/data"

with open(DATA, "rb") as f:
    FULL = f.read()
IMG = FULL[0x4460F90:]
bs = 4096
blocks_count = 25922

# Table d'inodes (vérifiée : inode 2 = racine 0x41ED)
TABLE_BASE = 0x27F80
INODE_SIZE = 128
INODES = 25952

def inode_at(N):
    off = TABLE_BASE + N * INODE_SIZE
    if off + INODE_SIZE > len(IMG):
        return None
    raw = IMG[off:off + INODE_SIZE]
    mode = struct.unpack_from("<H", raw, 0)[0]
    size = struct.unpack_from("<I", raw, 4)[0]
    return {"N": N, "off": off, "mode": mode, "size": size, "raw": raw}

def read_block(bn):
    return IMG[bn * bs:(bn + 1) * bs]

# --- Comprendre les pointeurs de blocs d'un inode ------------------------------
# Dump complet d'un inode fichier 0x8180 pour identifier les champs.
sample = inode_at(1281)  # 0x28080 => N = (0x28080-0x27F80)/128 = 2 ... 
# En fait inode 2 est @0x28080. Les fichiers 0x8180 sont à 0x2EC00 => N = (0x2EC00-0x27F80)/128 = 138.5 -> pas entier !
# => la table n'est pas alignée ainsi. Recalculer : 0x2EC00 - 0x27F80 = 0x6C80 = 27776 ; /128 = 217. 
print(f"0x2EC00 - 0x27F80 = {0x2EC00-0x27F80} => N={(0x2EC00-0x27F80)//128}")
# 217 => inode 217. OK donc les fichiers 0x8180 sont les inodes 217+.

# Dump d'un inode fichier complet
f217 = inode_at(217)
print(f"inode 217: mode=0x{f217['mode']:04x} size={f217['size']}")
print("hex:", f217["raw"].hex())

# Chercher où sont les pointeurs de blocs : les valeurs 1..25922
raw = f217["raw"]
print("u32 dans 1..25922 :", [(o, struct.unpack_from('<I', raw, o)[0]) for o in range(0, 124, 4) if 0 < struct.unpack_from('<I', raw, o)[0] < blocks_count])
print("u16 dans 1..25922 :", [(o, struct.unpack_from('<H', raw, o)[0]) for o in range(0, 126, 2) if 0 < struct.unpack_from('<H', raw, o)[0] < blocks_count])
