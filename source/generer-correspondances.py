# -*- coding: utf-8 -*-
"""Tables de clés, vérifiées avant d'être écrites.

Six pans creux métrique
- Tête cylindrique ISO 4762, cote s : fasteners.eu, table ISO 4762.
- Tête fraisée ISO 10642, cote s : RoyMech (ISO 10642) et Merkez Atölye, d'accord de M3 à M12.
- Tête plate ISO 7380, même clé que la fraisée : NOVA et Merkez Atölye, M3 à M12.

Torx métrique (empreinte ISO 10664)
- Tête cylindrique ISO 14579 : extrait ISO 14579:2011 jusqu'à M8, puis tableau Aspen ISO 14579 jusqu'à M20.
- Tête fraisée ISO 14581 : fasteners.eu et Fuller, M2 à M10.
- Tête plate ISO 14583 (tête bombée) : tableau ISO 14583:2011, M2 à M10.
  Pour ces diamètres, le Torx est le même d'une tête à l'autre. On le dit tel quel.

Six pans creux en pouces, ASME B18.3
- Tête cylindrique : Fasteners Etc et Eugene Fastener.
- Tête fraisée : Nickel Systems, ASME B18.3-2012, et J & E Supply.
- Tête plate (button) : HASM et Patriot Bolt, ASME B18.3-2012.
  La plate et la fraisée partagent la petite clé, sauf 3/4 po : fraisée 1/2 po, plate 7/16 po.
  Pas de tête plate en 7/8 po ni en 1 po. Pas de n° 12 cylindrique dans ces tableaux.
  n° 0, 1, 3 et 5 : J & E Supply et ASMC, ASME B18.3-2012.

Tête six pans : la clé est l'ouverture de l'écrou.
- Métrique ISO 4017, même surplats que l'écrou ISO 4032. L'ancienne DIN est plus grande
  sur M10 (17 au lieu de 16), M12 (19 au lieu de 18) et M14 (22 au lieu de 21), table NOVA.
- Pouces ASME B18.2.1, même ouverture que l'écrou ASME B18.2.2 ou B18.6.3,
  sauf 7/16 po (tête 5/8, écrou 11/16) et 9/16 po (tête 13/16, écrou 7/8).

Pas de Torx en pouces : ces normes ISO ne le fixent pas.
"""
import json
from pathlib import Path

SCREWS = []


def add(size, drive, head, key, standard):
    SCREWS.append(
        {
            "size": size,
            "drive": drive,
            "head": head,
            "key": key,
            "standard": standard,
        }
    )


CYLINDER = {
    "m1.6": "1,5 mm",
    "m2": "1,5 mm",
    "m2.5": "2 mm",
    "m3": "2,5 mm",
    "m4": "3 mm",
    "m5": "4 mm",
    "m6": "5 mm",
    "m8": "6 mm",
    "m10": "8 mm",
    "m12": "10 mm",
    "m14": "12 mm",
    "m16": "14 mm",
    "m20": "17 mm",
    "m24": "19 mm",
    "m30": "22 mm",
    "m36": "27 mm",
    "m42": "32 mm",
    "m48": "36 mm",
    "m56": "41 mm",
    "m64": "46 mm",
}
# Tailles hors ISO 4762, de la DIN 912 : les écrous de ces diamètres sont dans la liste.
CYLINDER_DIN = {
    "m18": "14 mm",
    "m22": "17 mm",
    "m27": "19 mm",
    "m33": "24 mm",
    "m39": "27 mm",
}
COUNTERSUNK = {
    "m3": "2 mm",
    "m4": "2,5 mm",
    "m5": "3 mm",
    "m6": "4 mm",
    "m8": "5 mm",
    "m10": "6 mm",
    "m12": "8 mm",
    "m14": "10 mm",
    "m16": "10 mm",
    "m20": "12 mm",
}
BUTTON = {
    "m3": "2 mm",
    "m4": "2,5 mm",
    "m5": "3 mm",
    "m6": "4 mm",
    "m8": "5 mm",
    "m10": "6 mm",
    "m12": "8 mm",
    "m16": "10 mm",
}
TORX_CYLINDER = {
    "m2": "T6",
    "m2.5": "T8",
    "m3": "T10",
    "m4": "T20",
    "m5": "T25",
    "m6": "T30",
    "m8": "T45",
    "m10": "T50",
    "m12": "T55",
    "m14": "T60",
    "m16": "T70",
    "m18": "T80",
    "m20": "T90",
}
TORX_COUNTERSUNK = {
    "m2": "T6",
    "m2.5": "T8",
    "m3": "T10",
    "m3.5": "T15",
    "m4": "T20",
    "m5": "T25",
    "m6": "T30",
    "m8": "T45",
    "m10": "T50",
}
TORX_PAN = {
    "m2": "T6",
    "m2.5": "T8",
    "m3": "T10",
    "m3.5": "T15",
    "m4": "T20",
    "m5": "T25",
    "m6": "T30",
    "m8": "T45",
    "m10": "T50",
}

for size, key in CYLINDER.items():
    add(size, "sixpans", "cylindrique", key, "ISO 4762")
for size, key in CYLINDER_DIN.items():
    add(size, "sixpans", "cylindrique", key, "DIN 912")
for size, key in COUNTERSUNK.items():
    add(size, "sixpans", "fraisee", key, "ISO 10642")
for size, key in BUTTON.items():
    add(size, "sixpans", "plate", key, "ISO 7380")
for size, key in TORX_CYLINDER.items():
    add(size, "torx", "cylindrique", key, "ISO 14579")
for size, key in TORX_COUNTERSUNK.items():
    add(size, "torx", "fraisee", key, "ISO 14581")
for size, key in TORX_PAN.items():
    add(size, "torx", "plate", key, "ISO 14583")

INCH_CYLINDER = {
    "n0": "0,050 po",
    "n1": "1/16 po",
    "n2": "5/64 po",
    "n3": "5/64 po",
    "n4": "3/32 po",
    "n5": "3/32 po",
    "n6": "7/64 po",
    "n8": "9/64 po",
    "n10": "5/32 po",
    "1-4": "3/16 po",
    "5-16": "1/4 po",
    "3-8": "5/16 po",
    "7-16": "3/8 po",
    "1-2": "3/8 po",
    "5-8": "1/2 po",
    "3-4": "5/8 po",
    "7-8": "3/4 po",
    "1": "3/4 po",
}
INCH_FLAT = {
    "n0": "0,035 po",
    "n1": "0,050 po",
    "n2": "0,050 po",
    "n3": "1/16 po",
    "n4": "1/16 po",
    "n5": "5/64 po",
    "n6": "5/64 po",
    "n8": "3/32 po",
    "n10": "1/8 po",
    "n12": "1/8 po",
    "1-4": "5/32 po",
    "5-16": "3/16 po",
    "3-8": "7/32 po",
    "7-16": "1/4 po",
    "1-2": "5/16 po",
    "5-8": "3/8 po",
    "3-4": "1/2 po",
    "7-8": "9/16 po",
    "1": "5/8 po",
}
INCH_BUTTON = {
    "n0": "0,035 po",
    "n1": "0,050 po",
    "n2": "0,050 po",
    "n3": "1/16 po",
    "n4": "1/16 po",
    "n5": "5/64 po",
    "n6": "5/64 po",
    "n8": "3/32 po",
    "n10": "1/8 po",
    "1-4": "5/32 po",
    "5-16": "3/16 po",
    "3-8": "7/32 po",
    "7-16": "1/4 po",
    "1-2": "5/16 po",
    "5-8": "3/8 po",
    "3-4": "7/16 po",
}
for size, key in INCH_CYLINDER.items():
    add(size, "sixpans", "cylindrique", key, "ASME B18.3")
for size, key in INCH_FLAT.items():
    add(size, "sixpans", "fraisee", key, "ASME B18.3")
for size, key in INCH_BUTTON.items():
    add(size, "sixpans", "plate", key, "ASME B18.3")

# Cruciforme. Le numéro est le même en Phillips (type H) et en Pozidriv (type Z),
# mais les deux tournevis ne vont pas ensemble.
# Tête plate ISO 7045 et tête fraisée ISO 7046-1 : même numéro (ISO 2011, Fuller, Tiger Fasteners).
# Tête cylindrique ISO 7048 : autre numéro. Une M3 cylindrique est un n° 2, une M3 plate ou fraisée un n° 1.
PAN_CSK = {
    "m1.6": "0",
    "m2": "0",
    "m2.5": "1",
    "m3": "1",
    "m3.5": "2",
    "m4": "2",
    "m5": "2",
    "m6": "3",
    "m8": "4",
    "m10": "4",
}
CHEESE = {
    "m2.5": "1",
    "m3": "2",
    "m3.5": "2",
    "m4": "2",
    "m5": "2",
    "m6": "3",
    "m8": "3",
}
for size, number in CHEESE.items():
    add(size, "phillips", "cylindrique", f"PH{number}", "ISO 7048")
    add(size, "pozidriv", "cylindrique", f"PZ{number}", "ISO 7048")
for size, number in PAN_CSK.items():
    add(size, "phillips", "fraisee", f"PH{number}", "ISO 7046-1")
    add(size, "pozidriv", "fraisee", f"PZ{number}", "ISO 7046-1")
    add(size, "phillips", "plate", f"PH{number}", "ISO 7045")
    add(size, "pozidriv", "plate", f"PZ{number}", "ISO 7045")

# Pouces, ASME B18.6.3 : tête plate (pan) et tête fraisée (flat 82°) ont le même Phillips.
# Pas de Pozidriv dans cette norme.
INCH_PHILLIPS = {
    "n0": "PH0",
    "n1": "PH0",
    "n2": "PH1",
    "n3": "PH1",
    "n4": "PH1",
    "n5": "PH2",
    "n6": "PH2",
    "n8": "PH2",
    "n10": "PH2",
    "n12": "PH3",
    "1-4": "PH3",
    "5-16": "PH4",
    "3-8": "PH4",
}
for size, key in INCH_PHILLIPS.items():
    add(size, "phillips", "fraisee", key, "ASME B18.6.3")
    add(size, "phillips", "plate", key, "ASME B18.6.3")
# Au-delà de 3/8 : tête plate (pan) 7/16 et 1/2, tête fraisée 1/2, toutes en PH4.
add("7-16", "phillips", "plate", "PH4", "ASME B18.6.3")
add("1-2", "phillips", "fraisee", "PH4", "ASME B18.6.3")
add("1-2", "phillips", "plate", "PH4", "ASME B18.6.3")

# Tête six pans en pouces (ASME B18.2.1) : la clé n'est pas celle de l'écrou (B18.2.2) en 7/16 et 9/16.
HEAD_WRENCH = {
    "asme-7-16": ("5/8 po", 15.88),
    "asme-9-16": ("13/16 po", 20.64),
}

# Écrous métriques absents du catalogue partagé. Le plugiciel de défonce n'est pas modifié.
# M7 : surplat 11 mm, ISO 272. M10 à embase : 15 mm, ISO 272.
# Ancienne DIN 934, avant ISO 272 : M10 = 17, M12 = 19, M14 = 22, M22 = 32.
METRIC_EXTRA = [
    {"id": "iso-m7", "title": "M7", "standard": "ISO 272", "across_flats_mm": 11.0, "thread_mm": 7.0},
    {"id": "iso-m10-embase", "title": "M10 à embase", "standard": "ISO 272", "across_flats_mm": 15.0, "thread_mm": 10.0},
    {"id": "iso-m10-din", "title": "M10, ancienne DIN", "standard": "DIN 934", "across_flats_mm": 17.0, "thread_mm": 10.0},
    {"id": "iso-m12-din", "title": "M12, ancienne DIN", "standard": "DIN 934", "across_flats_mm": 19.0, "thread_mm": 12.0},
    {"id": "iso-m14-din", "title": "M14, ancienne DIN", "standard": "DIN 934", "across_flats_mm": 22.0, "thread_mm": 14.0},
    {"id": "iso-m22-din", "title": "M22, ancienne DIN", "standard": "DIN 934", "across_flats_mm": 32.0, "thread_mm": 22.0},
]

# DIN 475-1 : ouvertures de clé normalisées, sans écrou six pans ISO à cette cote.
# Le 40 mm n'est pas dans cette norme : après 36 mm vient 41 mm.
CLEFS_DIN = [9.0, 12.0, 14.0, 20.0, 23.0, 25.0, 26.0, 28.0]

# Écrous machine absents du catalogue partagé (ASME B18.2.2, surplats de base).
# n° 0 et n° 1 : 5/32 po. n° 3 : 3/16 po, comme le n° 2. n° 5 : 5/16 po, comme le n° 6.
# Le catalogue des écrous du plugiciel de défonce n'est pas modifié.
EXTRA_NUTS = [
    {"id": "asme-n0", "title": "n° 0", "standard": "ASME B18.2.2", "across_flats_mm": 3.97, "thread_mm": 1.52},
    {"id": "asme-n1", "title": "n° 1", "standard": "ASME B18.2.2", "across_flats_mm": 3.97, "thread_mm": 1.85},
    {"id": "asme-n3", "title": "n° 3", "standard": "ASME B18.2.2", "across_flats_mm": 4.78, "thread_mm": 2.51},
    {"id": "asme-n5", "title": "n° 5", "standard": "ASME B18.2.2", "across_flats_mm": 7.92, "thread_mm": 3.18},
]

# Même diamètre, deux appellations : UNC (pas gros) et UNF (pas fin). ASME B1.1.
# Le n° 0 n'a que le 0-80. La clef ne change pas d'un filetage à l'autre.
INCH_NAMES = {
    "asme-n0": "n° 0 (0-80 UNF)",
    "asme-n1": "n° 1 (1-64 UNC, 1-72 UNF)",
    "asme-n2": "n° 2 (2-56 UNC, 2-64 UNF)",
    "asme-n3": "n° 3 (3-48 UNC, 3-56 UNF)",
    "asme-n4": "n° 4 (4-40 UNC, 4-48 UNF)",
    "asme-n5": "n° 5 (5-40 UNC, 5-44 UNF)",
    "asme-n6": "n° 6 (6-32 UNC, 6-40 UNF)",
    "asme-n8": "n° 8 (8-32 UNC, 8-36 UNF)",
    "asme-n10": "n° 10 (10-24 UNC, 10-32 UNF)",
    "asme-n12": "n° 12 (12-24 UNC, 12-28 UNF)",
    "asme-1-4": "1/4 pouce (1/4-20 UNC, 1/4-28 UNF)",
    "asme-5-16": "5/16 pouce (5/16-18 UNC, 5/16-24 UNF)",
    "asme-3-8": "3/8 pouce (3/8-16 UNC, 3/8-24 UNF)",
    "asme-7-16": "7/16 pouce (7/16-14 UNC, 7/16-20 UNF)",
    "asme-1-2": "1/2 pouce (1/2-13 UNC, 1/2-20 UNF)",
    "asme-9-16": "9/16 pouce (9/16-12 UNC, 9/16-18 UNF)",
    "asme-5-8": "5/8 pouce (5/8-11 UNC, 5/8-18 UNF)",
    "asme-3-4": "3/4 pouce (3/4-10 UNC, 3/4-16 UNF)",
    "asme-7-8": "7/8 pouce (7/8-9 UNC, 7/8-14 UNF)",
    "asme-1": "1 pouce (1-8 UNC, 1-12 UNF)",
}

WRENCH = {
    "asme-n0": "5/32 po",
    "asme-n1": "5/32 po",
    "asme-n2": "3/16 po",
    "asme-n3": "3/16 po",
    "asme-n5": "5/16 po",
    "asme-n4": "1/4 po",
    "asme-n6": "5/16 po",
    "asme-n8": "11/32 po",
    "asme-n10": "3/8 po",
    "asme-n12": "7/16 po",
    "asme-1-4": "7/16 po",
    "asme-5-16": "1/2 po",
    "asme-3-8": "9/16 po",
    "asme-7-16": "11/16 po",
    "asme-1-2": "3/4 po",
    "asme-9-16": "7/8 po",
    "asme-5-8": "15/16 po",
    "asme-3-4": "1 1/8 po",
    "asme-7-8": "1 5/16 po",
    "asme-1": "1 1/2 po",
}


def key_of(size, drive, head):
    for row in SCREWS:
        if row["size"] == size and row["drive"] == drive and row["head"] == head:
            return row["key"]
    return None


assert key_of("m3", "sixpans", "cylindrique") == "2,5 mm"
assert key_of("m3", "sixpans", "fraisee") == "2 mm"
assert key_of("m3", "sixpans", "plate") == "2 mm"
assert key_of("m3", "torx", "cylindrique") == "T10"
assert key_of("m3", "torx", "fraisee") == "T10"
assert key_of("m3", "torx", "plate") == "T10"
assert key_of("m4", "sixpans", "fraisee") == "2,5 mm"
assert key_of("1-4", "sixpans", "cylindrique") == "3/16 po"
assert key_of("1-4", "sixpans", "fraisee") == "5/32 po"
assert key_of("3-4", "sixpans", "fraisee") == "1/2 po"
assert key_of("3-4", "sixpans", "plate") == "7/16 po"
assert key_of("m64", "sixpans", "fraisee") is None
assert key_of("m18", "sixpans", "cylindrique") == "14 mm"
assert key_of("m16", "sixpans", "fraisee") == "10 mm"
assert key_of("m16", "sixpans", "plate") == "10 mm"
assert key_of("m14", "sixpans", "plate") is None
assert key_of("m10", "torx", "plate") == "T50"
assert key_of("n0", "sixpans", "cylindrique") == "0,050 po"
assert key_of("n5", "phillips", "plate") == "PH2"
assert key_of("n12", "sixpans", "cylindrique") is None
assert key_of("m3", "phillips", "cylindrique") == "PH2"
assert key_of("m3", "phillips", "fraisee") == "PH1"
assert key_of("m3", "phillips", "plate") == "PH1"
assert key_of("m3", "pozidriv", "cylindrique") == "PZ2"
assert key_of("m3", "pozidriv", "plate") == "PZ1"
assert key_of("m8", "phillips", "cylindrique") == "PH3"
assert key_of("m8", "phillips", "plate") == "PH4"
assert key_of("n4", "phillips", "plate") == "PH1"
assert key_of("1-4", "phillips", "fraisee") == "PH3"
assert key_of("m3", "phillips", "sixpans") is None
assert all(row["drive"] != "pozidriv" or row["size"].startswith("m") for row in SCREWS)
assert all(row["drive"] != "torx" or row["size"].startswith("m") for row in SCREWS)

standards = json.loads((Path(__file__).parents[1] / "ecrous" / "standards.json").read_text(encoding="utf-8"))
catalog = list(standards["nuts"]) + METRIC_EXTRA + EXTRA_NUTS


def inch_rank(nut):
    size = nut["id"].split("-", 1)[1]
    if size.startswith("n"):
        return (0, int(size[1:]))
    if "-" in size:
        num, den = size.split("-", 1)
        return (1, float(num) / float(den))
    return (1, float(size))


metric_nuts = [nut for nut in catalog if nut["id"].startswith("iso-")]
inch_nuts = [nut for nut in catalog if nut["id"].startswith("asme-")]
metric_nuts.sort(key=lambda nut: (nut["thread_mm"], nut["id"].count("-"), nut["across_flats_mm"]))
inch_nuts.sort(key=inch_rank)
catalog = metric_nuts + inch_nuts
for nut in catalog:
    if nut["id"] in INCH_NAMES:
        nut["title"] = INCH_NAMES[nut["id"]]

assert {nut["id"] for nut in catalog} >= set(INCH_NAMES)
assert sum(1 for nut in catalog if nut["id"] == "asme-n0") == 1

out = Path(__file__).with_name("correspondances.json")
out.write_text(
    json.dumps(
        {"screws": SCREWS, "inch_wrench": WRENCH, "nuts": catalog, "clefs_din": CLEFS_DIN},
        ensure_ascii=False,
        indent=2,
    )
    + "\n",
    encoding="utf-8",
)


def rust(text):
    return json.dumps(text, ensure_ascii=False)


lines = [
    "// Généré par generer-correspondances.py. Le dialogue n'a que très peu de calcul : pas de lecture JSON ici.",
    "",
    "pub struct Screw {",
    "    pub size: &'static str,",
    "    pub drive: &'static str,",
    "    pub head: &'static str,",
    "    pub key: &'static str,",
    "    pub standard: &'static str,",
    "}",
    "",
    "pub static SCREWS: &[Screw] = &[",
]
for row in SCREWS:
    lines.append(
        "    Screw {{ size: {size}, drive: {drive}, head: {head}, key: {key}, standard: {standard} }},".format(
            size=rust(row["size"]),
            drive=rust(row["drive"]),
            head=rust(row["head"]),
            key=rust(row["key"]),
            standard=rust(row["standard"]),
        )
    )
lines += [
    "];",
    "",
    "pub struct Nut {",
    "    pub id: &'static str,",
    "    pub title: &'static str,",
    "    pub standard: &'static str,",
    "    pub flats: f64,",
    "    pub thread: f64,",
    "    pub wrench: &'static str,",
    "}",
    "",
    "pub static NUTS: &[Nut] = &[",
]
for nut in catalog:
    lines.append(
        "    Nut {{ id: {id}, title: {title}, standard: {standard}, flats: {flats}, thread: {thread}, wrench: {wrench} }},".format(
            id=rust(nut["id"]),
            title=rust(nut["title"]),
            standard=rust(nut["standard"]),
            flats=float(nut["across_flats_mm"]),
            thread=float(nut["thread_mm"]),
            wrench=rust(WRENCH.get(nut["id"], "")),
        )
    )
lines.append("];")
lines.append("")
lines += [
    "pub struct TeteSixPans {",
    "    pub id: &'static str,",
    "    pub wrench: &'static str,",
    "    pub flats: f64,",
    "}",
    "",
    "/// Têtes six pans dont la clé n'est pas celle de l'écrou du même diamètre.",
    "pub static TETES_SIX_PANS: &[TeteSixPans] = &[",
]
for nut_id, (wrench, flats) in HEAD_WRENCH.items():
    lines.append(f"    TeteSixPans {{ id: {rust(nut_id)}, wrench: {rust(wrench)}, flats: {float(flats)} }},")
lines.append("];")
lines.append("")
lines.append("/// Ouvertures DIN 475-1 sans écrou six pans ISO. Le 40 mm n'en fait pas partie.")
lines.append("pub static CLEFS_DIN: &[f64] = &[")
lines.append("    " + ", ".join(f"{value:.1f}" for value in CLEFS_DIN) + ",")
lines.append("];")
lines.append("")
tables = Path(__file__).with_name("src") / "tables.rs"
tables.write_text("\n".join(lines), encoding="utf-8")
print(f"{len(SCREWS)} vis, {len(catalog)} écrous, {out.name}")
