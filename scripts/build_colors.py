"""Convert vendor color lists into assets/colors/*.json."""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VENDOR = ROOT / "assets" / "vendor"
OUT = ROOT / "assets" / "colors"


def hex_norm(value: str) -> str:
    h = value.strip()
    if not h.startswith("#"):
        h = "#" + h
    h = h.upper()
    if len(h) != 7:
        raise ValueError(h)
    return h


def title_name(raw: str) -> str:
    return " ".join(part.capitalize() for part in raw.replace("_", "-").split("-") if part)


def dump(name: str, rows: list[dict]) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / f"{name}.json"
    path.write_text(json.dumps(rows, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
    print(f"{name:8} {len(rows):5} -> {path.relative_to(ROOT)} ({path.stat().st_size} bytes)")


def pantone() -> None:
    fhi = json.loads((VENDOR / "pantone-numbers.json").read_text(encoding="utf-8"))
    rows = []
    seen = set()
    for code, item in fhi.items():
        hexv = hex_norm(item["hex"])
        rows.append({"code": code, "name": title_name(item["name"]), "hex": hexv})
        seen.add(code.lower())
    coated = json.loads((VENDOR / "colorizah-pantone.json").read_text(encoding="utf-8"))
    for c in coated["colorsystem"]["colors"]:
        code = c["id"].strip()
        key = code.lower()
        if key in seen:
            continue
        seen.add(key)
        rows.append({"code": code, "name": "", "hex": hex_norm(c["hex"])})
    dump("pantone", rows)


def ral() -> None:
    classic = json.loads((VENDOR / "colorizah-ral.json").read_text(encoding="utf-8"))
    en = json.loads((VENDOR / "ral-dezzpil.json").read_text(encoding="utf-8"))
    rows = []
    for c in classic["colorsystem"]["colors"]:
        code = f"RAL {c['id']}"
        english = en.get(str(c["id"]), {}).get("name", "")
        name = english or c.get("vanityname") or ""
        rows.append({"code": code, "name": name, "hex": hex_norm(c["hex"])})
    dump("ral", rows)


def ncs() -> None:
    data = json.loads((VENDOR / "colorizah-ncs.json").read_text(encoding="utf-8"))
    rows = []
    for c in data["colorsystem"]["colors"]:
        code = c["id"]
        if not code.startswith("S"):
            code = "S " + code
        elif not code.startswith("S "):
            code = "S " + code[1:]
        rows.append({"code": code, "name": "", "hex": hex_norm(c["hex"])})
    dump("ncs", rows)


def munsell() -> None:
    data = json.loads((VENDOR / "munsell.json").read_text(encoding="utf-8"))
    rows = []
    for c in data:
        hue = str(c["h"]).strip()
        value = str(c["V"]).strip()
        chroma = str(c["C"]).strip()
        if hue.upper() in {"N", "NEUTRAL"} or chroma in {"0", "0.0"}:
            code = f"N {value}"
        else:
            code = f"{hue} {value}/{chroma}"
        rows.append({"code": code, "name": "", "hex": hex_norm(c["hex"])})
    dump("munsell", rows)


if __name__ == "__main__":
    pantone()
    ral()
    ncs()
    munsell()
