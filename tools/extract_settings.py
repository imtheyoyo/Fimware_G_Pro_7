#!/usr/bin/env python3
"""Extraction des settings.json GoPro Labs depuis le firmware HERO7 Black.

Pipeline neuf (remise à zéro Temps 1) :
1. Localiser l'image ext4 racine dans DATA.bin (signature 0x53 EF au début du
   superblock, décalage 1024 dans la partition).
2. Scanner l'image à la recherche de blocs de 4096 octets contenant du JSON
   de settings Labs (clé "settings" + "display_name").
3. Remonter l'arborescence via les entrées de répertoire ext4 pour retrouver
   le chemin complet (usr/local/gopro/etc/<produit>/settings.json).
"""
import struct, sys, json, os

DATA = "/opt/data/projets/GoPro Hero 7 Black/Firmware_HERO7_Black_v1.90.71/DATA.bin"
OUT_DIR = "/opt/data/projets/GoPro Hero 7 Black/projet/data"
SECTOR = 4096  # bloc logique ext4 typique pour ce rootfs

def find_ext4_superblocks(buf):
    """Retourne les décalages de superblock valides (signature 0xEF53 à +1024)."""
    found = []
    # Le superblock est au décalage 1024 de la partition ; la signature est un
    # u16 LE 0xEF53 au décalage 56 du superblock (soit 1080 du début partition).
    # On scanne toutes les occurrences de la signature 0xEF53 alignées sur 1024.
    off = 0
    n = len(buf)
    while True:
        i = buf.find(b"\x53\xef", off)
        if i < 0:
            break
        off = i + 1
        # Signature attendue au décalage 1024+56=1080 d'une partition : vérifier
        # la cohérence du superblock complet.
        sb = i - 56
        if sb < 0:
            continue
        if sb % 1024 != 0:
            continue
        # Champs du superblock (debut at sb+1024... en fait sb ici = début bloc
        # du superblock). Vérifier : s_inodes_count nonzero, s_log_block_size <= 6.
        try:
            log_bs = struct.unpack_from("<I", buf, sb + 24)[0]
            inodes_count = struct.unpack_from("<I", buf, sb + 0x00)[0]
        except struct.error:
            continue
        if log_bs > 6 or inodes_count == 0 or inodes_count > 100_000_000:
            continue
        found.append((sb, log_bs, inodes_count))
    return found

def main():
    print(f"Ouverture de {DATA} ...")
    with open(DATA, "rb") as f:
        buf = f.read()
    print(f"Taille : {len(buf):,} octets")

    sbs = find_ext4_superblocks(buf)
    print(f"Superblocks candidats : {len(sbs)}")
    for sb, log_bs, ic in sbs[:10]:
        bs = 1024 << log_bs
        print(f"  @0x{sb:x} log_block_size={log_bs} block={bs} inodes={ic:,}")

    # Pour chaque superblock plausible, scanner les blocs de données JSON.
    results = []
    for sb, log_bs, ic in sbs:
        bs = 1024 << log_bs
        if bs != SECTOR:
            # adapter la taille de scan
            pass
        # Scanner la fenêtre du rootfs : chercher les marqueurs JSON.
        # Un settings.json Labs commence par { et contient "settings".
        off = sb
        end = min(len(buf), sb + 0x6542000 + 0x1000000)  # rootfs + marge
        hits = []
        # Marker : b'"settings"' dans un bloc commençant par '{'
        while off < end:
            i = buf.find(b'{"', off)
            if i < 0:
                break
            #heaader possible : bloc aligné ?
            j = buf.find(b'"display_name"', i, i + 4096*64)
            if j > 0 and buf[i:i+1] == b"{":
                hits.append(i)
            off = i + 1
        print(f"  SB @0x{sb:x}: {len(hits)} candidats JSON avec display_name")
        results.append((sb, hits))

    # Pour les meilleurs candidats, extraire le JSON complet en accountant
    # les accolades.
    extracted = []
    for sb, hits in results:
        for h in hits[:5]:
            depth = 0
            i = h
            n = len(buf)
            while i < min(n, h + 1024*1024):
                c = buf[i]
                if c == 0x7B:  # {
                    depth += 1
                elif c == 0x7D:  # }
                    depth -= 1
                    if depth == 0:
                        break
                i += 1
            blob = buf[h:i+1]
            try:
                data = json.loads(blob.decode("utf-8", errors="replace"))
                extracted.append((sb, h, data))
                print(f"  JSON valide @0x{h:x} ({len(blob):,} o) : keys={list(data.keys())[:6]}")
            except Exception as e:
                pass  # candidat invalide, ignorer
    print(f"JSON extraits : {len(extracted)}")
    os.makedirs(OUT_DIR, exist_ok=True)
    for k, (sb, h, data) in enumerate(extracted):
        # Nom de fichier tentative : labs_catalog_extracted_{k}.json
        path = os.path.join(OUT_DIR, f"extracted_{k}.json")
        with open(path, "w", encoding="utf-8") as f:
            json.dump(data, f, ensure_ascii=False, indent=1)
        print(f"  écrit : {path}")

if __name__ == "__main__":
    main()
