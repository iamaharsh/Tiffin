"""Build app/data/foods.tsv from the official food-composition databases.

Sources (all free, public):
  * USDA FoodData Central - Foundation Foods (CSV download)
  * USDA FoodData Central - SR Legacy (CSV download)
  * Health Canada - Canadian Nutrient File 2015 (CSV download)

Usage:
  python -I build_foods.py <foundation_dir> <sr_legacy_dir> <cnf_dir> <out.tsv>

Output, one food per line, tab separated:
  id  source  category  name  kcal  protein  fat  carbs  fiber  sugar  sodium_mg  portions
All nutrient values are per 100 g. `portions` is "key=grams;key=grams" where key is
"ml" (grams per millilitre) or a count word such as "each", "medium", "large", "slice",
"clove", "scoop" (grams for one).
"""
import csv
import re
import sys
from collections import defaultdict

ML = {"cup": 236.588, "cups": 236.588, "tbsp": 14.787, "tablespoon": 14.787, "tablespoons": 14.787,
      "tsp": 4.929, "teaspoon": 4.929, "teaspoons": 4.929, "fl oz": 29.574, "quart": 946.35,
      "pint": 473.18, "liter": 1000.0, "litre": 1000.0, "milliliter": 1.0, "ml": 1.0}
SKIP_WEIGHT = {"oz", "lb", "g", "serving", "nlea serving", "portion", "cubic inch", "package",
               "container", "bag", "jar", "can or bottle", "quart", "unit", "item"}
COUNT_WORDS = {"small", "medium", "large", "extra large", "slice", "clove", "piece", "stick",
               "scoop", "leaf", "stalk", "head", "fillet", "breast", "thigh", "drumstick", "wing",
               "link", "strip", "can", "fruit", "ear", "egg", "sprig", "spear", "bunch", "cube",
               "patty", "tortilla", "muffin", "bagel", "roll", "bar", "pepper", "onion", "banana",
               "potato", "carrot", "tomato", "apple", "orange", "lemon", "lime", "avocado"}
SR_SKIP_CATS = {"3", "21", "25", "26", "27"}  # baby foods, fast food, restaurant, branded, QC
CNF_SKIP_GROUPS = {"3", "21"}


def norm_count(word):
    w = word.strip().lower()
    w = re.sub(r"\(.*", "", w).strip()
    w = w.split(",")[0].strip()
    if w.endswith("es") and w[:-2] in COUNT_WORDS:
        w = w[:-2]
    elif w.endswith("s") and w[:-1] in COUNT_WORDS:
        w = w[:-1]
    if w in ("whole", "unit", "item", "nlea serving"):
        return None
    for size in ("extra large", "small", "medium", "large"):
        if w.startswith(size):
            return size
    if w in COUNT_WORDS:
        return w
    return None


class Portions:
    def __init__(self):
        self.ml = []  # grams per ml candidates
        self.count = {}

    @staticmethod
    def volume_rank(rest):
        """Which household volume to trust for grams-per-ml: the plain one ("1 cup", "1 tbsp"),
        then "fluid"/"liquid", then ordinary cut sizes; never "whipped" or "sifted" ones first."""
        if rest == "":
            return 0
        if rest.startswith(("fluid", "liquid", "whole", "raw")):
            return 1
        if any(w in rest for w in ("whipped", "sifted", "unpacked", "spooned", "puffed", "popped")):
            return 9
        return 5

    def add(self, amount, desc, grams):
        if amount <= 0 or grams <= 0:
            return
        d = desc.strip().lower()
        for k, ml in ML.items():
            if d == k or d.startswith(k + ",") or d.startswith(k + " ") or d.startswith(k + "("):
                rest = d[len(k):].strip(" ,")
                self.ml.append((self.volume_rank(rest), grams / (amount * ml)))
                return
        first = d.split(",")[0].strip()
        if first in SKIP_WEIGHT:
            return
        c = norm_count(d)
        if c is None:
            # "cucumber (8-1/4")", "chicken, bone removed": the food's own name is one whole one
            w = re.sub(r"[^a-z ]", " ", first).split()
            if w and len(w[0]) > 2 and w[0] not in ("unit", "item", "serving", "nlea", "cup", "oz", "lb"):
                c = w[0][:-1] if w[0].endswith("s") and not w[0].endswith("ss") else w[0]
        if c and c not in self.count:
            self.count[c] = grams / amount

    def text(self):
        parts = []
        if self.ml:
            # first listed household volume is the plain one ("cup" before "cup, chopped")
            parts.append("ml=%.3f" % min(self.ml, key=lambda x: x[0])[1])
        for k, v in self.count.items():
            parts.append("%s=%.1f" % (k, v))
        if "each" not in self.count:
            parts_of_one = {"slice", "leaf", "clove", "wedge", "stick", "pat", "strip", "sprig", "spear",
                            "stalk", "cube", "scoop", "can", "bar", "link", "head", "bunch", "floret", "floweret",
                            "piece", "tbsp", "tsp", "cup", "jar", "box", "bottle", "package", "packet"}
            pick = next((k for k in ("medium", "fruit", "large", "egg", "small") if k in self.count), None)
            if pick is None:
                pick = next((k for k in self.count if k not in parts_of_one), None)
            if pick is not None:
                parts.append("each=%.1f" % self.count[pick])
        return ";".join(parts)


def read(path, enc="utf-8"):
    with open(path, encoding=enc, newline="") as f:
        yield from csv.DictReader(f)


def usda(dir_, only_ids, data_label, skip_cats):
    foods = {}
    for r in read(dir_ + "/food.csv"):
        if only_ids is not None and r["fdc_id"] not in only_ids:
            continue
        if r["food_category_id"] in skip_cats:
            continue
        foods[r["fdc_id"]] = {"name": r["description"], "cat": r["food_category_id"], "n": {}}
    want = {"2048": "kcal_s", "2047": "kcal_g", "1008": "kcal", "1003": "p", "1004": "f",
            "1005": "c", "1050": "c2", "1079": "fib", "2000": "sug", "1063": "sug2", "1093": "na"}
    for r in read(dir_ + "/food_nutrient.csv"):
        f = foods.get(r["fdc_id"])
        k = want.get(r["nutrient_id"])
        if f is None or k is None or r["amount"] == "":
            continue
        f["n"][k] = float(r["amount"])
    units = {r["id"]: r["name"] for r in read(dir_ + "/measure_unit.csv")}
    portions = defaultdict(Portions)
    for r in read(dir_ + "/food_portion.csv"):
        if r["fdc_id"] not in foods:
            continue
        try:
            amount = float(r["amount"] or 1)
            grams = float(r["gram_weight"])
        except ValueError:
            continue
        unit = units.get(r["measure_unit_id"], "undetermined")
        desc = r["modifier"] if unit == "undetermined" else (unit + ("," + r["modifier"] if r["modifier"] else ""))
        if unit != "undetermined" and r["modifier"] and unit not in ML:
            # e.g. unit "fruit" + modifier "medium (2-2/3" dia)" -> "medium"
            c = norm_count(r["modifier"])
            if c:
                desc = c
        portions[r["fdc_id"]].add(amount, desc, grams)
    out = []
    for fid, f in foods.items():
        n = f["n"]
        kcal = n.get("kcal", n.get("kcal_s", n.get("kcal_g")))
        p, fat = n.get("p"), n.get("f")
        c = n.get("c", n.get("c2"))
        if p is None or fat is None or c is None:
            continue
        if kcal is None:
            kcal = 4 * p + 9 * fat + 4 * c
        out.append((data_label + fid, data_label, f["cat"], f["name"], kcal, p, fat, c,
                    n.get("fib", 0.0), n.get("sug", n.get("sug2", 0.0)), n.get("na", 0.0),
                    portions[fid].text() if fid in portions else ""))
    return out


def cnf(dir_):
    enc = "latin-1"
    foods = {}
    for r in read(dir_ + "/FOOD NAME.csv", enc):
        if r["FoodGroupID"] in CNF_SKIP_GROUPS:
            continue
        foods[r["FoodID"]] = {"name": r["FoodDescription"], "cat": "cnf" + r["FoodGroupID"], "n": {}}
    want = {"208": "kcal", "203": "p", "204": "f", "205": "c", "291": "fib", "269": "sug", "307": "na"}
    for r in read(dir_ + "/NUTRIENT AMOUNT.csv", enc):
        f = foods.get(r["FoodID"])
        k = want.get(r["NutrientID"])
        if f is None or k is None:
            continue
        try:
            f["n"][k] = float(r["NutrientValue"])
        except ValueError:
            pass
    measures = {r["MeasureID"]: r["MeasureDescription"] for r in read(dir_ + "/MEASURE NAME.csv", enc)}
    portions = defaultdict(Portions)
    for r in read(dir_ + "/CONVERSION FACTOR.csv", enc):
        if r["FoodID"] not in foods:
            continue
        desc = measures.get(r["MeasureID"], "").strip().lower()
        try:
            factor = float(r["ConversionFactorValue"])  # multiples of 100 g
        except ValueError:
            continue
        grams = factor * 100.0
        m = re.match(r"^([\d.]+)\s*ml\b", desc)
        if m:
            portions[r["FoodID"]].ml.append((0, grams / float(m.group(1))))
            continue
        m = re.match(r"^(\d+(?:\.\d+)?|1/2|1/4)\s+(.*)$", desc)
        if m:
            amt = {"1/2": 0.5, "1/4": 0.25}.get(m.group(1)) or float(m.group(1))
            portions[r["FoodID"]].add(amt, m.group(2), grams)
    out = []
    for fid, f in foods.items():
        n = f["n"]
        if not all(k in n for k in ("p", "f", "c")):
            continue
        kcal = n.get("kcal", 4 * n["p"] + 9 * n["f"] + 4 * n["c"])
        out.append(("C" + fid, "C", f["cat"], f["name"], kcal, n["p"], n["f"], n["c"], n.get("fib", 0.0),
                    n.get("sug", 0.0), n.get("na", 0.0), portions[fid].text() if fid in portions else ""))
    return out


def main():
    fnd, sr, cnf_dir, out_path = sys.argv[1:5]
    foundation_ids = {r["fdc_id"] for r in read(fnd + "/foundation_food.csv")}
    rows = usda(fnd, foundation_ids, "F", set())
    rows += usda(sr, None, "S", SR_SKIP_CATS)
    rows += cnf(cnf_dir)
    # Foundation entries often list no household portions: borrow them from the same food in
    # SR Legacy / CNF. Negative lab values (e.g. carbs by difference of -0.4) become 0.
    by_name = {}
    for r in rows:
        for part in filter(None, r[11].split(";")):
            k, v = part.split("=", 1)
            by_name.setdefault(r[3].lower(), {}).setdefault(k, v)
    fixed = []
    for r in rows:
        r = list(r)
        mine = dict(part.split("=", 1) for part in filter(None, r[11].split(";")))
        for k, v in by_name.get(r[3].lower(), {}).items():
            mine.setdefault(k, v)
        r[11] = ";".join("%s=%s" % kv for kv in mine.items())
        r[4:11] = [max(0.0, v) for v in r[4:11]]
        fixed.append(r)
    rows = fixed
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write("# Food composition per 100 g. Sources: USDA FoodData Central (Foundation Foods, SR Legacy), "
                "Health Canada Canadian Nutrient File 2015. Built by tools/build_foods.py\n")
        for r in rows:
            name = r[3].replace("\t", " ").replace("\n", " ")
            f.write("\t".join([r[0], r[1], r[2], name] + ["%g" % round(v, 2) for v in r[4:11]] + [r[11]]) + "\n")
    print(len(rows), "foods written")


if __name__ == "__main__":
    main()
