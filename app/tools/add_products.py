"""Add the foods people sent from Tiffin ("Also send this food to Tiffin") to app/data/products.tsv, after checking them.

Run from the repository root, in this order (the first two need `npx wrangler login` once):

  cd helper-worker
  npx wrangler kv key list --binding SUGGESTIONS --remote > keys.json
  npx wrangler kv bulk get keys.json --binding SUGGESTIONS --remote > got.json
  cd ..
  python -I app/tools/add_products.py helper-worker/got.json            (reports only: read it first)
  python -I app/tools/add_products.py helper-worker/got.json --write    (adds the clean ones)
  cd app && cargo test --lib foods::products                           (the app's own check of the table)

Re-running is safe: a barcode already in the table is skipped. A barcode that two people sent with different numbers is
never added: the report lists each version, so you can type the right row into the table by hand. A row is added only if
it passes the rules the app applies when it reads the table (app/src/foods/products.rs); a table the app can't read
ships nothing, so don't hand-edit rows without running that test. `python -I add_products.py --self-test` checks this script.

To take a food out when its sender asks (they write to privacy@tiffin.fyi with its barcode): the helper keeps it under
s:<barcode>:<id>, where a 12-digit UPC-A is written as 13 digits (a 0 in front) and an 8-digit code stays as it is. From helper-worker:

  npx wrangler kv key list --binding SUGGESTIONS --remote --prefix "s:<barcode>:"
  npx wrangler kv key delete "<a key from that list>" --binding SUGGESTIONS --remote       (once for each key listed)

A row already in app/data/products.tsv is deleted by hand and is gone from the next release; copies of Tiffin that already
have it keep it (the privacy page says so). Anything not deleted goes by itself a year after it was sent.
"""
import json
import math
import sys
import tempfile
from pathlib import Path

TABLE = Path(__file__).resolve().parents[1] / "data" / "products.tsv"
NUTRIENTS = ["calories", "protein_g", "carbs_g", "fat_g", "fiber_g", "sugar_g", "sodium_mg"]  # the table's column order


def gtin_ok(code):
    if len(code) not in (8, 12, 13) or not code.isascii() or not code.isdigit():
        return False
    total = sum(int(d) * (3 if i % 2 == 0 else 1) for i, d in enumerate(reversed(code[:-1])))
    return (10 - total % 10) % 10 == int(code[-1])


def canonical(code):
    return "0" + code if len(code) == 12 else code


# control characters, line and paragraph separators, and the bidi overrides and isolates that can make a name read as another
ODD = set(range(0, 32)) | set(range(127, 160)) | {0x2028, 0x2029} | set(range(0x202A, 0x202F)) | set(range(0x2066, 0x206A))


def plain_text(s, longest):
    return isinstance(s, str) and 0 < len(s.strip()) <= longest and not any(ord(c) in ODD for c in s)


def number(x, most):
    """A finite number from 0 up to `most`, or None. bool is not a number here."""
    ok = isinstance(x, (int, float)) and not isinstance(x, bool) and math.isfinite(x) and 0 <= x <= most
    return float(x) if ok else None


def text_of(x):
    return ("%.3f" % x).rstrip("0").rstrip(".")


def clean(food):
    """(the table's columns, "") for a usable food, else (None, why)."""
    if not isinstance(food, dict) or food.get("v") != 1:
        return None, "not a food this script knows"
    code = canonical(str(food.get("code", "")))
    if not gtin_ok(code):
        return None, "the barcode doesn't add up"
    name, serving = food.get("name"), food.get("serving", "")
    if not plain_text(name, 120):
        return None, "the name is missing or odd"
    if serving != "" and not plain_text(serving, 60):
        return None, "the serving name is odd"
    grams = number(food.get("serving_g"), 5000)
    if not grams:
        return None, "the serving weight is missing"
    values = {k: number(food.get(k), 2_000_000 if k == "sodium_mg" else 50_000 if k == "calories" else 5000) for k in NUTRIENTS}
    if values["calories"] is None:
        return None, "the calories are missing"
    if any(food.get(k) is not None and values[k] is None for k in NUTRIENTS):
        return None, "a number is out of range"
    cells = [code, name.strip(), serving.strip(), text_of(grams)] + ["" if values[k] is None else text_of(values[k]) for k in NUTRIENTS]
    return cells, ""


def looks_off(cells):
    """The app's own caution (Atwater: 4 kcal a gram of protein and carbs, 9 of fat), worked out per serving."""
    k, p, c, f = (float(x) if x else None for x in (cells[4], cells[5], cells[6], cells[7]))
    if None in (k, p, c, f):
        return False
    expected = 4 * p + 4 * c + 9 * f
    return abs(k - expected) > 0.25 * max(expected, 0.4 * float(cells[3]))


def submissions(path):
    """The food records in a `wrangler kv bulk get` file ({key: "<json>"} from --remote, {key: {value: "<json>"}} from --local) or a list of records."""
    text = Path(path).read_text(encoding="utf-8")
    data = json.loads(text[min((i for i in (text.find("{"), text.find("[")) if i >= 0), default=0):])
    items = list(data.values()) if isinstance(data, dict) else data
    out = []
    for item in items:
        value = item.get("value", item) if isinstance(item, dict) else item
        out.append(json.loads(value) if isinstance(value, str) else value)
    return [r.get("food") if isinstance(r, dict) else None for r in out]


def sort_out(foods, shipped):
    """-> (rows to add, [why a food was left out], [conflicts]). Foods sent twice, the same, are one row."""
    left_out, by_code = [], {}
    for food in foods:
        cells, why = clean(food)
        if cells is None:
            left_out.append(why)
        elif cells[0] in shipped:
            left_out.append("already in the table: " + cells[0])
        else:
            by_code.setdefault(cells[0], [])
            if cells[1:] not in by_code[cells[0]]:
                by_code[cells[0]].append(cells[1:])
    add = [[code] + versions[0] for code, versions in sorted(by_code.items()) if len(versions) == 1]
    conflicts = [[[code] + v for v in versions] for code, versions in sorted(by_code.items()) if len(versions) > 1]
    return add, left_out, conflicts


def shipped_codes():
    lines = TABLE.read_text(encoding="utf-8").splitlines() if TABLE.exists() else []
    return {canonical(line.split("\t")[0].strip()) for line in lines if line.strip() and not line.startswith("#")}


def main(argv):
    path = next((a for a in argv if not a.startswith("--")), None)
    if "--self-test" in argv or not path:
        return self_test() if "--self-test" in argv else print(__doc__) or 2
    add, left_out, conflicts = sort_out(submissions(path), shipped_codes())
    print(f"{len(add)} to add, {len(conflicts)} barcodes sent with different numbers, {len(left_out)} left out.")
    for why in sorted(set(left_out)):
        print(f"  left out x{left_out.count(why)}: {why}")
    for versions in conflicts:
        print(f"CONFLICT {versions[0][0]}: pick one by hand (a row is: barcode, name, serving, serving g, kcal, protein, carbs, fat, fiber, sugar, sodium)")
        for v in versions:
            print("    " + "\t".join(v))
    for row in add:
        print(("CHECK THE NUMBERS  " if looks_off(row) else "add  ") + "\t".join(row))
    if "--write" in argv and add:
        raw = TABLE.read_bytes() if TABLE.exists() else b""
        eol = "\r\n" if b"\r\n" in raw else "\n"
        head = raw.decode("utf-8") + ("" if not raw or raw.endswith(b"\n") else eol)
        TABLE.write_bytes((head + "".join("\t".join(r) + eol for r in add)).encode("utf-8"))
        print(f"Added {len(add)} rows to {TABLE}. Now run: cd app && cargo test --lib foods::products")
    elif add:
        print("Nothing written yet. Add --write to add the rows above.")


def self_test():
    tofu = {"v": 1, "code": "196633823717", "name": " Sunrise tofu ", "serving": "1/5 block", "serving_g": 85, "calories": 90, "protein_g": 10, "carbs_g": 2, "fat_g": 5, "fiber_g": 1, "sodium_mg": 10}
    assert clean(tofu) == (["0196633823717", "Sunrise tofu", "1/5 block", "85", "90", "10", "2", "5", "1", "", "10"], ""), clean(tofu)
    assert gtin_ok("4006381333931") and not gtin_ok("4006381333932") and not gtin_ok("12345")
    for bad in [{**tofu, "code": "196633823718"}, {**tofu, "name": "a\tb"}, {**tofu, "name": "Tofu\u202eX"}, {**tofu, "serving_g": 0}, {**tofu, "calories": None}, {**tofu, "fat_g": -1}, {**tofu, "protein_g": True}, {**tofu, "v": 2}, None]:
        assert clean(bad)[0] is None, bad
    assert text_of(1234567.0) == "1234567" and text_of(0.5) == "0.5"
    pretzel = {**tofu, "code": "4006381333931", "name": "Pretzel"}
    add, left_out, conflicts = sort_out([tofu, tofu, pretzel, {**pretzel, "calories": 95}, {**tofu, "code": "0196633823717"}, {"v": 1}], {"0000000000017"})
    assert [r[0] for r in add] == ["0196633823717"] and len(left_out) == 1 and len(conflicts) == 1, (add, left_out, conflicts)
    assert not looks_off(clean(tofu)[0]) and looks_off(clean({**tofu, "calories": 500})[0])
    # the three shapes a file can have: `bulk get --local` ({key: {value: text}}), `--remote` ({key: text}), and a list of records
    record = {"at": "2026-12-20T10:00:00.000Z", "food": tofu}
    with tempfile.TemporaryDirectory() as folder:
        for i, shape in enumerate([{"s:1": {"value": json.dumps(record)}}, {"s:1": json.dumps(record)}, [record]]):
            path = Path(folder) / f"{i}.json"
            path.write_text("a banner line\n" + json.dumps(shape), encoding="utf-8")
            assert submissions(path) == [tofu], i
    print("self-test passed")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
