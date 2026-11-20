"""Build app/data/mets.tsv from the 2024 Adult Compendium of Physical Activities (offline, never at runtime).

Source: Herrmann SD, Willis EA, Ainsworth BE et al., "2024 Adult Compendium of Physical Activities",
J Sport Health Sci 2024;13(1):6-12, hosted at pacompendium.com.
  PDF: https://pacompendium.com/wp-content/uploads/2024/01/2024-adult-compendium_1_2024.pdf
MET values and descriptions are copied unaltered: nothing is rounded, combined or reworded. The
maintainers ask that MET values are not changed and that activities of different MET levels are not
combined. Whether the table may be embedded in Tiffin's public repository has been asked of them and
the reply is pending; the header of the written file says so.

Usage:
  build:    pdftotext -raw -enc UTF-8 <pdf> <txt>
            python -I app/tools/build_mets.py <txt> <pdf> app/data/mets.tsv
  check:    python -I app/tools/build_mets.py --check <tsv>
  stand-in: python -I app/tools/build_mets.py --stand-in <tsv> <out>

Download the PDF into its own new empty folder outside the repository and pass paths as arguments;
the PDF and its text never enter the repository.

Output, one activity per line, tab separated:
  id  code  heading  met  description  shown
`id` is the Compendium code, with "-2" for a code the PDF uses a second time (four codes repeat with
different activities, so the code alone is not a key). `met` is kept as printed ("8.00" stays "8.00").
`shown` is common (offered before typing), search (found by typing) or hidden (the Inactivity rows,
MET about 1, which log about 0 kcal net).
"""
import datetime
import hashlib
import os
import re
import sys

PDF_URL = "https://pacompendium.com/wp-content/uploads/2024/01/2024-adult-compendium_1_2024.pdf"
STATED = 1114  # activities the maintainers state; the PDF text yields fewer, and the header says so
MIN_ROWS = 1091  # complete lines (RESEARCH); raised as the continuation shapes are handled
COLUMNS = "id\tcode\theading\tmet\tdescription\tshown"
SHOWN = ("common", "search", "hidden")
HIDDEN_HEADING = "Inactivity"
HEADER_PREFIXES = ("# 2024 Adult Compendium", "# MET values unaltered", "# Source:", "# Retrieved:",
                   "# SHA-256", "# Rows:", "# Permission to embed:")

# A complete line: Heading CODE MET description. Code-first lines follow a heading-only line.
FULL = re.compile(r"^(.+?) (\d{5}) (\d{1,2}\.\d+) (\S.*)$")
NO_DESC = re.compile(r"^(.+?) (\d{5}) (\d{1,2}\.\d+)$")
CODE_FIRST = re.compile(r"^(\d{5}) (\d{1,2}\.\d+)(?: (\S.*))?$")

# Rows that must read exactly like this (id: (met as printed, description)).
SPOTS = {
    "01003": ("14.0", "Bicycling, mountain, uphill, vigorous"),
    "02050": ("6.0", "Resistance (weight lifting - free weight, nautilus or universal-type), power lifting or body building, vigorous effort (Taylor Code 210)"),
    "12020": ("7.5", "Jogging, general, self-selected pace"),
}


def parse(text):
    """Return (rows, strays): rows are dicts code/heading/met/desc, strays are lines that fit no shape."""
    lines = [l.strip() for l in text.replace("\r", "").replace("\x0c", "").split("\n")]
    lines = [l for l in lines if l]
    rows, strays = [], []
    open_row = None  # a row whose description continues on the following lines
    heading = None  # a heading that sat alone on its line, for the code-first row after it
    for i, l in enumerate(lines):
        nxt = lines[i + 1] if i + 1 < len(lines) else ""
        if i == 0 and l.startswith("Major Heading"):
            continue
        if l.startswith("2024 Adult Compendium of Physical Activit"):
            continue  # the page title the PDF text places inside the first page
        m = CODE_FIRST.match(l)
        if m:
            if heading is None:
                strays.append(l)
                continue
            row = {"code": m.group(1), "heading": heading, "met": m.group(2), "desc": m.group(3)}
            rows.append(row)
            open_row = row if row["desc"] is None else None
            heading = None
            continue
        m = FULL.match(l)
        if m:
            rows.append({"code": m.group(2), "heading": m.group(1), "met": m.group(3), "desc": m.group(4)})
            open_row = None
            continue
        m = NO_DESC.match(l)
        if m:
            open_row = {"code": m.group(2), "heading": m.group(1), "met": m.group(3), "desc": None}
            rows.append(open_row)
            continue
        if CODE_FIRST.match(nxt):
            heading, open_row = l, None
            continue
        if open_row is not None:
            open_row["desc"] = l if open_row["desc"] is None else open_row["desc"] + " " + l
            continue
        strays.append(l)
    return rows, strays


def with_ids(rows):
    seen = {}
    for r in rows:
        seen[r["code"]] = seen.get(r["code"], 0) + 1
        n = seen[r["code"]]
        r["id"] = r["code"] if n == 1 else f"{r['code']}-{n}"
    return rows


def shown_of(row):
    return "hidden" if row["heading"] == HIDDEN_HEADING else "search"


def header_lines(sha, placed):
    return [
        "# 2024 Adult Compendium of Physical Activities, Herrmann SD, Willis EA, Ainsworth BE et al., J Sport Health Sci 2024;13(1):6-12, pacompendium.com.",
        "# MET values unaltered; activities are not combined.",
        f"# Source: {PDF_URL}",
        f"# Retrieved: {datetime.date.today().isoformat()}",
        f"# SHA-256 of the PDF: {sha}",
        f"# Rows: {placed:,} of {STATED:,} stated.",
        "# Permission to embed: asked of the maintainers, reply pending; must be settled before any public release (STATE.md). "
        "Until then public release snapshots ship the stand-in from build_mets.py --stand-in instead of these rows.",
    ]


def check_text(text):
    """Return (failures, summary). Works on a written file alone, without the PDF."""
    fails = []
    lines = text.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    header = [l for l in lines if l.startswith("#")]
    body = [l for l in lines if not l.startswith("#")]
    for p in HEADER_PREFIXES:
        if not any(h.startswith(p) for h in header):
            fails.append(f"missing header line starting {p!r}")
    if not body or body[0] != COLUMNS:
        fails.append("column line missing or wrong")
        return fails, ""
    rows = body[1:]
    if any(h.startswith("# Stand-in:") for h in header):
        if rows:
            fails.append(f"stand-in must have no rows, found {len(rows)}")
        return fails, "OK: stand-in, 0 rows"
    ids, by_id = set(), {}
    for n, l in enumerate(rows, 1):
        f = l.split("\t")
        if len(f) != 6:
            fails.append(f"row {n}: {len(f)} fields, want 6: {l[:80]!r}")
            continue
        rid, code, heading, met, desc, shown = f
        if rid in ids:
            fails.append(f"row {n}: id {rid} repeated")
        ids.add(rid)
        by_id[rid] = f
        if not re.fullmatch(r"\d{5}(-\d+)?", rid) or rid[:5] != code:
            fails.append(f"row {n}: id {rid!r} does not fit code {code!r}")
        try:
            ok = 1.0 <= float(met) <= 23.0
        except ValueError:
            ok = False
        if not ok:
            fails.append(f"row {n}: id {rid}: MET {met!r} is not a number from 1.0 to 23.0")
        if not desc:
            fails.append(f"row {n}: id {rid}: empty description")
        if shown not in SHOWN:
            fails.append(f"row {n}: id {rid}: shown {shown!r}")
        if heading == HIDDEN_HEADING and shown != "hidden":
            fails.append(f"row {n}: id {rid}: Inactivity row is {shown}, must be hidden")
    if len(rows) < MIN_ROWS:
        fails.append(f"only {len(rows)} rows, want at least {MIN_ROWS}")
    for rid, (met, desc) in SPOTS.items():
        f = by_id.get(rid)
        if f is None:
            fails.append(f"spot check: {rid} missing")
        elif f[3] != met or (desc is not None and f[4] != desc):
            fails.append(f"spot check: {rid} reads {f[3]} {f[4]!r}, want {met} {desc!r}")
    return fails, f"OK: full table, {len(rows)} rows"


def check_file(path):
    with open(path, "rb") as fh:
        return check_text(fh.read().decode("utf-8"))


def build(txt_path, pdf_path, out_path):
    with open(txt_path, "rb") as fh:
        rows, strays = parse(fh.read().decode("utf-8"))
    with open(pdf_path, "rb") as fh:
        sha = hashlib.sha256(fh.read()).hexdigest()
    rows = with_ids(rows)
    bad = [r["id"] for r in rows if r["desc"] is None or "\t" in r["desc"] + r["heading"]]
    if bad:
        sys.exit(f"FAIL: rows without a usable description: {bad}")
    print(f"parsed {len(rows):,} of {STATED:,} stated")
    for s in strays:
        print(f"stray line (not a row): {s!r}")
    out = header_lines(sha, len(rows)) + [COLUMNS]
    out += ["\t".join((r["id"], r["code"], r["heading"], r["met"], r["desc"], shown_of(r))) for r in rows]
    tmp = out_path + ".tmp"
    with open(tmp, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(out) + "\n")
    fails, summary = check_file(tmp)
    if fails:
        os.remove(tmp)
        print("\n".join("FAIL: " + f for f in fails))
        sys.exit(1)
    os.replace(tmp, out_path)  # like write_atomic: only a file that passed its own check replaces the table
    print(summary)


def main(argv):
    if len(argv) == 2 and argv[0] == "--check":
        fails, summary = check_file(argv[1])
        if fails:
            print("\n".join("FAIL: " + f for f in fails))
            return 1
        print(summary)
        return 0
    if len(argv) == 3:
        build(*argv)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
