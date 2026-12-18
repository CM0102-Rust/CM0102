"""Marks the status of rows of docs/DEFEITOS_DO_ORIGINAL.md and .en.md (the "Situação"/"Status" column).

Usage: python marcar_defeito.py ITEMS.tsv
Each line of ITEMS.tsv: key<TAB>pt status<TAB>en status. The key is a piece of the row's first cell (the address),
or "=" and the whole first cell, optionally followed by "||" and a piece of the row found in both languages (when the address repeats); it must match
exactly one row in each file. Fails without writing if any key does not.
"""
import sys
from pathlib import Path

DOCS = Path(__file__).resolve().parent.parent / "docs"


def mark(text, key, status):
    lines = text.split("\n")
    key, _, rest = key.partition("||")  # "address||piece of the row" when the address repeats
    first = lambda l: l.split(" | ")[0][2:]
    if key.startswith("="):  # "=address": the whole first cell
        hits = [i for i, l in enumerate(lines) if l.startswith("| ") and first(l) == key[1:] and rest in l]
    else:
        hits = [i for i, l in enumerate(lines) if l.startswith("| ") and key in first(l) and rest in l]
    if len(hits) != 1:
        raise SystemExit(f"key {key!r}: {len(hits)} rows")
    cells = lines[hits[0]].split(" | ")
    cells[4] = status  # | address | routine | defect | effect | status | source |
    lines[hits[0]] = " | ".join(cells)
    return "\n".join(lines)


def main():
    items = [l.split("\t") for l in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines() if l.strip()]
    pt, en = DOCS / "DEFEITOS_DO_ORIGINAL.md", DOCS / "DEFEITOS_DO_ORIGINAL.en.md"
    tp, te = pt.read_text(encoding="utf-8"), en.read_text(encoding="utf-8")
    for key, spt, sen in items:
        tp, te = mark(tp, key, spt), mark(te, key, sen)
    pt.write_text(tp, encoding="utf-8")
    en.write_text(te, encoding="utf-8")
    print(f"{len(items)} rows marked")


if __name__ == "__main__":
    main()
