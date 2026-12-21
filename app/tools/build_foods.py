"""Build app/data/foods.tsv from the official food-composition databases.

Sources (all free, public). Each archive is checked against its SHA-256 before it is extracted,
into its own new empty folder outside the repository:
  F  USDA FoodData Central, Foundation Foods, FoodData_Central_foundation_food_csv_2026-04-30.zip
     sha256 70457ee9d9342f43bda2010318c85f04210c689fdeb9cd2da4c513b0e8dbc655
     (public domain, CC0 1.0)
  S  USDA FoodData Central, SR Legacy, FoodData_Central_sr_legacy_food_csv_2018-04.zip
     sha256 b80817294b8850530aaedf2e515c02593b1824f763a0ff356e5c2081643e6fd0
     (public domain, CC0 1.0). Its restaurant and fast-food rows are shown under the names in sr_names.tsv.
  C  Health Canada, Canadian Nutrient File 2026, cnf_fcen_all-files-data_2026.zip
     sha256 f5faad8977ee6bbdd9d69c8649077cacd87d8658ad200509a4047db1e29edcdd
     (Open Government Licence - Canada)
  N  USDA FoodData Central, FNDDS 2021-2023, FoodData_Central_survey_food_csv_2024-10-31.zip
     sha256 5ccc25ec2777a8982fbb61378a42f415316173eb11e48c9a8ba4cb19f5a4f29c
     (public domain, CC0 1.0)
  U  Public Health England, McCance and Widdowson's The Composition of Foods Integrated Dataset 2021 (CoFID),
     McCance_Widdowsons_Composition_of_Foods_Integrated_Dataset_2021..xlsx (the workbook itself, not extracted)
     sha256 436e9445ef2adb2a75f3d7edd51302de3adad25385f9795fc94ba58bd030e97d
     (Open Government Licence v3.0, Crown copyright 2021). Prepared foods only, under everyday names: see
     uk_name and cofid_names.tsv.

  I  Indian Nutrient Databank (INDB), Vijayakumar, Dubasi, Awasthi and Jaacks, Current Developments in Nutrition 2024,
     doi 10.1016/j.cdnut.2024.103790; INDB.xlsx from github.com/lindsayjaacks/Indian-Nutrient-Databank-INDB-
     sha256 65f91911de09ebdb4b80c4a3dc3ff372a35420e05444239d8df8a42e8b5b9ecf
     (the authors call it an open-access resource, "publicly and freely available", for researchers and the private
     sector; the file carries no licence of its own, and its values come from the ICMR-NIN IFCT 2017). 1,014 recipes
     under everyday names: see indb_name and indb_names.tsv. About 170 of them are left out, because their numbers
     cannot be right (see indb_doubtful).
  Q  ANSES, Ciqual French food composition table 2025, "Table Ciqual 2025_ENG_2025_11_03.xlsx" from zenodo.org/records/17550133
     sha256 2c3495c8136d17356c50db410918da2102cb28096cb497c9cdf83c5f8ecb10ba
     (CC BY 4.0, also under the Etalab open licence). Only the prepared dishes, takeaway and bakery items listed in
     ciqual_names.tsv, under everyday names.
  A  Food Standards Australia New Zealand, AUSNUT 2023: "AUSNUT 2023 - Food nutrient profiles.xlsx"
     sha256 374650afc59951009d5ddf48fe35f712467458eb07eef513ea9f54c8f110f317 and "AUSNUT 2023 - Food measures.xlsx"
     sha256 58bee1204610efb72bb831dc7fb65acc23db540b51d056f83c6ac0ce84590475, both linked from
     foodstandards.gov.au/science-data/food-nutrient-databases/ausnut/data-files
     (attribution only, no share-alike: the AUSNUT 2023 documentation says CC BY 3.0 Australia, the FSANZ website CC BY 4.0;
     (c) Food Standards Australia New Zealand. The share-alike Data User Licence Agreement of the AFCD names AFCD, AUSNUT 2007,
     AUSNUT 2011-13, the ADG, Nutrition Panel Calculator and NUTTAB 2010 databases, not AUSNUT 2023). Only the
     Asian, Middle Eastern and other international dishes listed in ausnut_names.tsv, under everyday names, with the
     survey's own piece sizes. Rows FSANZ borrowed from other countries' tables are never taken (third-party data).

Usage:
  python -I build_foods.py <foundation_dir> <sr_legacy_dir> <cnf_dir> <fndds_dir> <cofid.xlsx> <indb.xlsx> <ciqual.xlsx>
      <ausnut_profiles.xlsx> <ausnut_measures.xlsx> <out.tsv>   (one command line)

Output, one food per line, tab separated:
  id  source  category  name  kcal  protein  fat  carbs  fiber  sugar  sodium_mg  portions
All nutrient values are per 100 g. A blank cell means the source does not report that value
(unknown); 0 means it reports zero. Only kcal is required (reported, or 4P+9F+4C when all three
macros are known). `portions` is "key=grams;key=grams" where key is "ml" (grams per
millilitre) or a count word such as "each", "medium", "large", "slice", "clove", "scoop"
(grams for one).
"""
import csv
import os
import re
import sys
import zipfile
from collections import defaultdict
from xml.etree import ElementTree as ET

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
SR_SKIP_CATS = {"3", "26", "27"}  # baby foods, branded, QC
CNF_SKIP_GROUPS = {"3", "21"}
# WWEIA categories of baby foods and formula
FNDDS_SKIP_CATS = {"9002", "9004", "9006", "9007", "9008", "9010", "9012", "9202", "9204", "9402", "9404"}
# A source below its minimum means a mapping broke quietly (RESEARCH Pitfall 2): the build stops.
MINIMUMS = {"F": 300, "S": 7300, "C": 5500, "N": 5000, "U": 900, "I": 750, "Q": 220, "A": 50}
# sources whose rows are dishes under their own names: they borrow no household portions and lend none
DISH_SOURCES = ("N", "U", "I", "Q", "A")
# Legacy nutrient numbers, used by FNDDS and CNF: energy, protein, fat, carbs, fiber, sugars, sodium
LEGACY = {"208": "kcal", "203": "p", "204": "f", "205": "c", "291": "fib", "269": "sug", "307": "na"}
# The seven value columns, in file order
KEYS = ("kcal", "p", "f", "c", "fib", "sug", "na")
SOURCE_LINES = [
    "# F: USDA FoodData Central, Foundation Foods 2026-04-30, sha256 70457ee9d9342f43bda2010318c85f04210c689fdeb9cd2da4c513b0e8dbc655, public domain (CC0 1.0)",
    "# S: USDA FoodData Central, SR Legacy 2018-04, sha256 b80817294b8850530aaedf2e515c02593b1824f763a0ff356e5c2081643e6fd0, public domain (CC0 1.0)",
    "# C: Health Canada, Canadian Nutrient File 2026, sha256 f5faad8977ee6bbdd9d69c8649077cacd87d8658ad200509a4047db1e29edcdd, Open Government Licence - Canada",
    "# N: USDA FoodData Central, FNDDS 2021-2023 (survey 2024-10-31), sha256 5ccc25ec2777a8982fbb61378a42f415316173eb11e48c9a8ba4cb19f5a4f29c, public domain (CC0 1.0)",
    "# U: Public Health England, McCance and Widdowson's CoFID 2021, sha256 436e9445ef2adb2a75f3d7edd51302de3adad25385f9795fc94ba58bd030e97d, Open Government Licence v3.0, Crown copyright",
    "# I: Indian Nutrient Databank (INDB), Vijayakumar, Dubasi, Awasthi, Jaacks 2024 (doi 10.1016/j.cdnut.2024.103790), sha256 65f91911de09ebdb4b80c4a3dc3ff372a35420e05444239d8df8a42e8b5b9ecf, open-access resource, no licence file",
    "# Q: ANSES, Ciqual French food composition table 2025 (zenodo.org/records/17550133), sha256 2c3495c8136d17356c50db410918da2102cb28096cb497c9cdf83c5f8ecb10ba, CC BY 4.0 / Etalab open licence",
    "# A: Food Standards Australia New Zealand, AUSNUT 2023 (foodstandards.gov.au/science-data/food-nutrient-databases/ausnut), Food nutrient profiles sha256 374650afc59951009d5ddf48fe35f712467458eb07eef513ea9f54c8f110f317, Food measures sha256 58bee1204610efb72bb831dc7fb65acc23db540b51d056f83c6ac0ce84590475, CC BY (3.0 Australia per the AUSNUT 2023 documentation, 4.0 per the website), (c) Food Standards Australia New Zealand",
]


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


def clean_counts(name, portions_text):
    """Keep the portions text but drop count keys that are noise ("hot", "bean"): a key stays only when
    it is a known count word, "each", or the food's own head noun (first word before the first comma)."""
    head = (re.split(r"[ ,]", name.strip().lower())[0] if name.strip() else "")
    head = head[:-1] if head.endswith("s") and not head.endswith("ss") else head
    keep = []
    for part in filter(None, portions_text.split(";")):
        k = part.split("=", 1)[0]
        if k == "ml" or k == "each" or k in COUNT_WORDS or (k == head and len(k) >= 3):
            keep.append(part)
    return ";".join(keep)


def make_row(fid, source, cat, name, n, portions_text):
    """One output row, or None when the food has no usable energy. A value the source does not
    report stays None (unknown); only energy is required: reported, else 4P+9F+4C from the macros."""
    kcal = n.get("kcal", n.get("kcal_s", n.get("kcal_g")))
    p, fat = n.get("p"), n.get("f")
    c = n.get("c", n.get("c2"))
    if kcal is None:
        if None in (p, fat, c):
            return None
        kcal = 4 * p + 9 * fat + 4 * c
    vals = [kcal, p, fat, c, n.get("fib", n.get("fib2")), n.get("sug", n.get("sug2")), n.get("na")]
    return [source + fid, source, cat, name] + vals + [portions_text]


def fraction(text):
    """'1', '1.5' or '1/2' as a number, else None."""
    try:
        if "/" in text:
            a, b = text.split("/", 1)
            return float(a) / float(b)
        return float(text)
    except (ValueError, ZeroDivisionError):
        return None


def usda(dir_, only_ids, data_label, skip_cats):
    foods = {}
    for r in read(dir_ + "/food.csv"):
        if only_ids is not None and r["fdc_id"] not in only_ids:
            continue
        if r["food_category_id"] in skip_cats or r["description"].startswith("School Lunch"):
            continue
        foods[r["fdc_id"]] = {"name": r["description"], "cat": r["food_category_id"], "n": {}}
    want = {"2048": "kcal_s", "2047": "kcal_g", "1008": "kcal", "1003": "p", "1004": "f", "1085": "f2",
            "1005": "c", "1050": "c2", "1079": "fib", "2033": "fib2", "2000": "sug", "1063": "sug2", "1093": "na"}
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
        if "f" not in n and "f2" in n:
            n["f"] = n["f2"]
        row = make_row(fid, data_label, f["cat"], f["name"], n, portions[fid].text() if fid in portions else "")
        if row:
            out.append(row)
    return out


def fndds(dir_):
    """FNDDS mixed dishes. food_nutrient.nutrient_id holds the legacy nutrient number here (208,
    203...), not the FDC id the other two USDA files use."""
    foods = {}
    for r in read(dir_ + "/food.csv"):
        if r["food_category_id"] in FNDDS_SKIP_CATS:
            continue
        foods[r["fdc_id"]] = {"name": r["description"], "cat": r["food_category_id"], "n": {}}
    for r in read(dir_ + "/food_nutrient.csv"):
        f = foods.get(r["fdc_id"])
        k = LEGACY.get(r["nutrient_id"])
        if f is None or k is None or r["amount"] == "":
            continue
        f["n"][k] = float(r["amount"])
    portions = defaultdict(Portions)
    for r in read(dir_ + "/food_portion.csv"):
        if r["fdc_id"] not in foods:
            continue
        desc = r["portion_description"].strip()
        low = desc.lower()
        if "quantity not specified" in low or "guideline amount" in low or "cubic inch" in low or "surface inch" in low:
            continue
        try:
            grams = float(r["gram_weight"])
        except ValueError:
            continue
        m = re.match(r"^([\d./]+)\s+(.+)$", desc)
        amount = fraction(m.group(1)) if m else None
        if grams <= 0 or not amount:
            continue
        portions[r["fdc_id"]].add(amount, m.group(2), grams)
    out = []
    for fid, f in foods.items():
        row = make_row(fid, "N", f["cat"], f["name"], f["n"], portions[fid].text() if fid in portions else "")
        if row:
            out.append(row)
    return out


def cnf(dir_):
    """Canadian Nutrient File 2026: UTF-8 with a BOM, new file and column names, and portions
    already in grams per measure (the 2015 file gave multiples of 100 g)."""
    enc = "utf-8-sig"
    foods = {}
    for r in read(dir_ + "/Food_Name.csv", enc):
        if r["CNF_Food_Group_Code"] in CNF_SKIP_GROUPS:
            continue
        foods[r["Food_Code"]] = {"name": r["Food_Description_EN"], "cat": "cnf" + r["CNF_Food_Group_Code"], "n": {}}
    for r in read(dir_ + "/Nutrient_Amount.csv", enc):
        f = foods.get(r["Food_Code"])
        k = LEGACY.get(r["Nutrient_Code"])
        if f is None or k is None:
            continue
        try:
            f["n"][k] = float(r["Nutrient_Amount"])
        except ValueError:
            pass
    measures = {r["Measure_Code"]: r["Measure_Description_and_Unit_EN"] for r in read(dir_ + "/Measure_Name.csv", enc)}
    portions = defaultdict(Portions)
    for r in read(dir_ + "/Measure_Weight_Conversion.csv", enc):
        if r["Food_Code"] not in foods or r["Measure_Type_Code"] != "6":  # 6 = user-defined; 3 refuse, 9 yield
            continue
        desc = measures.get(r["Measure_Code"], "").strip().lower()
        try:
            grams = float(r["Measure_Weight_Conversion"])  # grams per measure
        except ValueError:
            continue
        m = re.match(r"^([\d.]+)\s*ml$", desc)  # only a bare "N ml" is a density row
        if m:
            if grams > 0 and float(m.group(1)) > 0:
                portions[r["Food_Code"]].ml.append((0, grams / float(m.group(1))))
            continue
        m = re.match(r"^(\d+(?:\.\d+)?|1/2|1/4)\s+(.*)$", desc)
        if m:
            portions[r["Food_Code"]].add(fraction(m.group(1)), m.group(2), grams)
    out = []
    for fid, f in foods.items():
        row = make_row(fid, "C", f["cat"], f["name"], f["n"], portions[fid].text() if fid in portions else "")
        if row:
            out.append(row)
    return out


# CoFID food groups that hold prepared foods. Raw ingredients and plain cuts are left to the US and Canadian files.
UK_GROUPS = {"A", "AB", "AD", "AE", "AF", "AM", "AN", "AP", "AS", "AT", "BH", "BL", "BN", "BP", "BR", "BV", "CD", "CDE", "CDH",
             "DR", "JR", "MBG", "MI", "MIG", "MR", "PCA", "SC", "SEA", "SEC", "SN", "SNA", "SNC", "WA", "WAA", "WAC", "WC",
             "WCD", "WCG", "WE"}
# inside those groups: inedible parts weighed in, raw ingredients, baby food, plain staples and the chain burgers the US
# files already hold
UK_SKIP = re.compile(r"weighed with|, raw\b|infant|^Burger, (Big Mac|Quarter Pounder|Whopper|cheeseburger|hamburger)|^(Pasta, (white|wholewheat|plain|egg, white)|Noodles, (egg, (dried|fine|medium|thick)|rice)|Couscous|Polenta|Sugar,|Syrup,|Glucose)")
# parts that say nothing to someone logging a meal; the fat something was cooked in is one
UK_DROP = {"retail", "takeaway", "takeaway and restaurant", "retail and takeaway", "restaurant", "reheated", "average", "uk type",
           "plain", "ready-to-eat", "ready to eat", "ready to drink", "standard", "not filled", "not coated", "drained",
           "unfortified", "fortified", "chilled", "carton", "with butter", "with butter ghee", "with vegetable oil",
           "with rapeseed oil", "pastry", "pastry top and bottom", "puff or shortcrust pastry", "family size"}
UK_METHODS = {"grilled": "grilled", "baked": "baked", "baked/grilled": "grilled", "grilled/baked": "grilled", "fried": "fried",
              "dry-fried": "fried", "stewed": "stewed", "steamed": "steamed", "barbecued": "barbecued", "boiled": "boiled",
              "boiled in unsalted water": "boiled", "boiled in salted water": "boiled"}
UK_REGIONS = {"gujerati": "Gujarati", "gujerati type": "Gujarati", "punjabi": "Punjabi", "bengali": "Bengali",
              "bangladeshi": "Bangladeshi", "islami": "Islami", "pakistani": "Pakistani", "west indian": "West Indian"}
UK_ADJECTIVES = {"toasted", "reduced fat", "low fat", "virtually fat free", "fat free", "reduced sugar", "low calorie", "wholemeal", "iced",
                 "rich", "individual", "fatless", "sweet", "savoury", "white", "brown", "green", "red"}
# headings whose next part says which one ("Soup, lentil" is "lentil soup"), and the word to use
UK_KINDS = {k: k.lower() for k in (
    "Bhaji", "Biryani", "Bread", "Burger", "Cake", "Cannelloni", "Casserole", "Cheese", "Cheesecake", "Chilli", "Chocolate",
    "Chow mein", "Chutney", "Crumble", "Dressing", "Enchiladas", "Fish fingers", "Fishcakes", "Flan", "Gateau", "Icing", "Jam",
    "Kebabs", "Kofta", "Lasagne", "Moussaka", "Mousse", "Omelette", "Pakora", "Pasty", "Pate", "Pesto", "Pickle", "Pie", "Pilau",
    "Pizza", "Popcorn", "Pudding", "Quiche", "Risotto", "Rissoles", "Roulade", "Salad", "Sauce", "Sausages", "Shepherd's pie",
    "Sorbet", "Souffle", "Soup", "Spring rolls", "Stew", "Sushi", "Tart", "Torte", "Trifle", "Truffles", "Brownies", "Cake bars",
    "Crispbread", "Shortcake", "Stuffing", "Treacle")}
UK_KINDS.update({"Beanburger": "bean burger", "Bread rolls": "bread roll", "Cakes": "cake", "Doughnuts": "doughnut",
                 "Fu-fu": "fufu", "Halva": "halwa", "Kheema": "keema", "Muffins": "muffin", "Pakora/bhajia": "pakora",
                 "Samosas": "samosa", "Scones": "scone", "Tartlets": "tartlet", "Tarts": "tart"})
# a curry part that already names the dish
UK_DISHES = ("korma", "tikka", "masala", "tandoori", "balti", "vindaloo", "bhuna", "madras", "rogan josh", "biryani", "subji",
             "dahl", "dhal", "bombay potato")
UK_PROPER = {"Thai", "Welsh", "Swiss", "French", "Greek", "Irish", "Christmas", "Scotch", "Bombay", "Danish", "Indian", "Chinese",
             "Yorkshire", "Waldorf", "English", "Quorn", "Lancashire", "Cornish", "Bakewell", "Eccles", "Complan", "Stilton"}
UK_SPELLING = (("dahl", "dal"), ("dhal", "dal"), ("chick pea", "chickpea"), ("Chick pea", "Chickpea"), ("subji", "sabzi"),
               ("semi skimmed", "semi-skimmed"), ("Crème", "Creme"), ("Fig Rolls", "Fig rolls"))


def uk_name(raw):
    """A CoFID name in everyday words: "Curry, chicken korma, homemade" is "Chicken korma (homemade)"."""
    head, *rest = [p.strip() for p in raw.split(",")]
    if head == "Sandwich" and len(rest) > 1:
        filling = ", ".join(rest[1:])
        return "%s sandwich (%s)" % (filling[0].upper() + filling[1:], rest[0])
    front, kinds, after, notes = [], [], [], []
    for part in rest:
        low = part.lower()
        if low.startswith("reheated "):
            part, low = part[9:], low[9:]
        if low in UK_DROP:
            continue
        if low == "homemade":
            notes.append(low)
        elif low in UK_METHODS:
            notes.append(UK_METHODS[low])
        elif low.startswith(("fried in ", "deep fried in ")):
            notes.append("deep fried" if low.startswith("deep") else "fried")
        elif low in UK_REGIONS:
            notes.append(UK_REGIONS[low])
        elif low.startswith(("made with ", "made up with ")):
            notes.append(low.replace("made up with", "made with"))
        elif low in ("canned", "frozen", "condensed", "dried"):
            notes.append(low)
        elif low in UK_ADJECTIVES:
            front.append(low)
        elif low.startswith(("with ", "in ", "stuffed ", "stir-fried ", "cooked ", "coated ")):
            after.append(part)
        else:
            kinds.append(part)
    name = head
    if head == "Curry" and kinds:
        name = kinds.pop(0)
        if not any(w in name.lower() for w in UK_DISHES):
            name += " curry"
    elif head in UK_KINDS and kinds:
        name = kinds.pop(0) + " " + UK_KINDS[head]
    elif head in UK_KINDS:
        name = UK_KINDS[head]
    if front and name.split()[0] not in UK_PROPER:
        name = name[0].lower() + name[1:]
    name = " ".join(sorted(front, key=lambda a: a != "toasted") + [name] + after)  # "toasted white bread"
    for a, b in UK_SPELLING:
        name = name.replace(a, b)
    name = name[0].upper() + name[1:]
    notes = list(dict.fromkeys(kinds + notes))
    return "%s (%s)" % (name, ", ".join(notes)) if notes else name


def xlsx(path, sheet):
    """The rows of one sheet as lists of cell texts (standard library only: the build runs under python -I)."""
    book = zipfile.ZipFile(path)
    ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
    rid = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"
    rels = {r.get("Id"): r.get("Target") for r in ET.fromstring(book.read("xl/_rels/workbook.xml.rels"))}
    target = next(rels[s.get(rid)] for s in ET.fromstring(book.read("xl/workbook.xml")).iter(ns + "sheet") if s.get("name") == sheet)
    shared = ["".join(t.text or "" for t in si.iter(ns + "t")) for si in ET.fromstring(book.read("xl/sharedStrings.xml"))]
    for row in ET.fromstring(book.read("xl/" + target.lstrip("/").removeprefix("xl/"))).iter(ns + "row"):
        out = []
        for cell in row.iter(ns + "c"):
            col = 0
            for ch in re.match(r"[A-Z]+", cell.get("r")).group():
                col = col * 26 + ord(ch) - 64
            v = cell.find(ns + "v")
            text = "" if v is None else shared[int(v.text)] if cell.get("t") == "s" else v.text
            out += [""] * (col - 1 - len(out)) + [text]
        yield out


def uk_value(text):
    """CoFID writes Tr for a trace and N for "there, but not measured"."""
    if text == "Tr":
        return 0.0
    try:
        return float(text)
    except ValueError:
        return None


def read_names(path):
    """A "name the source writes<TAB>name the app shows" file."""
    with open(path, encoding="utf-8") as f:
        return dict(line.rstrip("\n").split("\t") for line in f if line.strip() and not line.startswith("#"))


def dish_names(rows, path):
    """SR Legacy's restaurant and fast-food rows (groups 21 and 25) read as database entries: sr_names.tsv says what to show."""
    names = read_names(path)
    dishes = [r for r in rows if r[1] == "S" and r[2] in ("21", "25")]
    odd = sorted({r[3] for r in dishes} ^ set(names))
    if odd:
        sys.exit("Build stopped, sr_names.tsv and the restaurant rows differ: " + "; ".join(odd[:10]))
    for r in dishes:
        r[3] = names[r[3]]


def cofid(path, names_path):
    """Prepared foods from CoFID. The workbook has no household portions, only densities for liquids."""
    over = read_names(names_path)

    def table(sheet):
        rows = list(xlsx(path, sheet))
        return {r[0]: dict(zip(rows[0], r + [""] * len(rows[0]))) for r in rows[3:] if r and r[0]}

    main_, inorganic, factors = table("1.3 Proximates"), table("1.4 Inorganics"), table("1.2 Factors")
    out, used = [], set()
    for code, r in main_.items():
        raw = " ".join(r["Food Name"].split())
        if r["Group"] not in UK_GROUPS or UK_SKIP.search(raw):
            continue
        used.add(raw)
        v = {k: uk_value(r[col]) for k, col in (("kcal", "Energy (kcal) (kcal)"), ("p", "Protein (g)"), ("f", "Fat (g)"),
             ("c", "Carbohydrate (g)"), ("sug", "Total sugars (g)"), ("fib", "AOAC fibre (g)"), ("nsp", "NSP (g)"),
             ("star", "Starch (g)"), ("sucr", "Sucrose (g)"), ("malt", "Maltose (g)"), ("lact", "Lactose (g)"))}
        # NSP reads a little lower than AOAC fibre, which most of the other files report
        fib = v["fib"] if v["fib"] is not None else v["nsp"]
        # CoFID states starch and double sugars as the simple sugars they break into (x1.1, x1.05): back to weight
        double = sum(v[k] or 0.0 for k in ("sucr", "malt", "lact")) / 21
        sugars = max(v["sug"] - double, 0.0) if v["sug"] is not None else None
        # and it leaves fibre out of carbohydrate, which the other files count in (net carbs takes it off again)
        carbs = max(v["c"] - double - (v["star"] or 0.0) / 11, 0.0) + (fib or 0.0) if v["c"] is not None else None
        n = dict(v, c=carbs, sug=sugars, fib=fib, na=uk_value(inorganic.get(code, {}).get("Sodium (mg)", "")))
        n = {k: x for k, x in n.items() if x is not None}
        density = uk_value(factors.get(code, {}).get("Specific gravity", ""))
        row = make_row(code, "U", "uk" + r["Group"], over.get(raw) or uk_name(raw), n, "ml=%.3f" % density if density else "")
        if row:
            out.append(row)
    stale = sorted(set(over) - used)
    if stale:
        sys.exit("Build stopped, cofid_names.tsv names foods that are not imported: " + "; ".join(stale[:10]))
    return out


# Recipes that are not foods to log (spice blends, tempering oil, weaning mixes)
INDB_SKIP = re.compile(r"infant|Shishu|amylase|premix|baghar|Panch Phoran|^(Garam|Chat|Kashmiri|Pav bhaji) masala$|^(Rasam|Sambar) powder|^(Cereal|Pulse|Vegetable) mix$|^Sajina$|^(Boiled|Poached|Baked) egg|^Egg in a pepper$"
                       # whose figures disagree with the same dish elsewhere in INDB or with any cookbook (dry weights, diluted recipes)
                       r"|^(Plain dosa|Poha|Namkeen daliya|Classic italian pasta|Pizza|Khaman \(dhokla\)|Tomato ketchup)$|^Tamarind rice|^Lasagne with")
INDB_TYPOS = (("Espreso", "Espresso"), ("Macroni", "Macaroni"), ("Triffle", "Trifle"), ("Hawain", "Hawaiian"), ("Waldroff", "Waldorf"),
              ("Vegeterian", "Vegetarian"), ("Talaumein", "Talumein"), ("chocholate", "chocolate"), ("sunday", "sundae"),
              ("Charlotte rousse", "Charlotte russe"), ("Dessicated", "Desiccated"), ("Ducheese", "Duchess"), ("Paaner", "Paneer"),
              ("Soyabean", "Soybean"), ("soyabean", "soybean"), ("Home made", "Homemade"), ("Black Forest", "Black forest"), ("Roghan", "Rogan"), ("Rajbogh", "Rajbhog"), ("Chocochip", "Choc chip"),
              ("Choconut", "Choc nut"), ("Queen of pudding", "Queen of puddings"), ("Pavlova", "Pavlova"), ("Khitchdi", "Khichdi"))
INDB_SLASH = (("parantha/paratha", "paratha"), ("omelette/omlet", "omelette"), ("biryani/biriyani", "biryani"), ("pakora/pakoda", "pakora"),
              ("pakodies", "pakoras"), ("khitchdi/khichri/khichdi", "khichdi"), ("khichri/khichdi", "khichdi"), ("khitchdi/khichri", "khichdi"),
              ("cheela/chilla/savory pancake", "chilla"), ("cheela/chilla", "chilla"), ("chilla/cheela", "chilla"), ("Ghiya/Lauki", "Lauki"),
              ("Suji/Rava", "Rava"), ("Semiya/Seviyan", "Seviyan"), ("Chapati/Roti", "Roti or chapati"), ("Okra/Lady's fingers", "Okra"),
              ("Eggplant/Brinjal", "Brinjal"), ("Dahi vadas/Dahi bhalla", "Dahi vada"), ("Crispy okra/Crispy lady's fingers", "Crispy okra"))
INDB_PROPER = {"English", "Chinese", "Spanish", "French", "Russian", "Mexican", "Italian", "Swiss", "Danish", "Christmas", "Victorian", "Dundee",
               "Kashmiri", "Bengal", "Bengali", "Gujarati", "Indian", "Hawaiian", "Waldorf", "Cajun", "Afghani", "Alaska", "Melba", "Moti",
               "Mahal", "Punjabi", "Hyderabadi", "Lucknowi", "Thai", "Greek", "American", "Scotch", "Bombay", "Madras"}
# INDB's per-100 g figures are its authors' own recipe sums, and some do not hold up: fried snacks and gravies count every drop of
# frying oil (a poori at 738 kcal/100 g, dum aloo at 682), a few recipes are weighed raw (khichdi at 350), and the soups carry
# macros and sodium that cannot be (10 g of sodium per 100 g). What can be told from the row itself is left out, not repaired.
INDB_WET = re.compile(r"curry|kofta|korma|sabzi|raita|kadhi|stew|sambar|rasam|soup|gravy|bhartha|yakhni|salad|khichdi|khichri|pulao|biryani|upma|porridge|kheer|\bdal\b", re.I)
INDB_DRY = re.compile(r"halwa|burfi|ladoo|roti|cake|cookie|biscuit|pudding|chikki|sev\b|namkeen|brittle", re.I)
INDB_OILY = re.compile(r"^(Mayonnaise|French dressing)$")
INDB_CONTAINER = re.compile(r"bowl|plate|cup|glass|jar|dish|mould|mold|pot|jug|katori|thali")


def indb_doubtful(name, kcal, p, f, c):
    """Why a row's own numbers cannot be right, or ''."""
    est = 4 * p + 4 * c + 9 * f
    if abs(kcal - est) > 0.15 * max(kcal, est) and abs(kcal - est) > 15:
        return "energy does not match the macros"
    if f >= 40 and not INDB_OILY.search(name):
        return "40 g or more fat per 100 g"
    if re.search(r"soup|consomme", name, re.I) and kcal > 130:
        return "a soup too rich to be one"
    if INDB_WET.search(name) and not INDB_DRY.search(name) and (kcal > 300 or f > 20):
        return "a gravy or porridge too rich to be cooked"
    return ""


def indb_serving(unit, kcal, serving_kcal):
    """The weight of one serving, when it is a weight a person could eat; INDB's serving columns are sometimes the whole recipe."""
    if not (unit and serving_kcal and kcal > 1):
        return None
    g = serving_kcal / kcal * 100
    lo, hi = (60, 450) if INDB_CONTAINER.search(unit) else (5, 250)
    return g if lo <= g <= hi else None


# a bracket that only translates the English into Hindi ("Ande ka sandwich") adds nothing
INDB_HINGLISH = re.compile(r"\b(ka|ki|ke|aur|saath|ko)\b", re.I)


def brackets(s):
    """The (start, end) of each top-level bracket in s."""
    out, depth, start = [], 0, 0
    for i, ch in enumerate(s):
        if ch == "(":
            if depth == 0:
                start = i
            depth += 1
        elif ch == ")" and depth:
            depth -= 1
            if depth == 0:
                out.append((start, i + 1))
    return out


def indb_name(raw):
    """INDB writes "English name (local name)" in title case with variant spellings: one spelling, sentence case."""
    s = " ".join(raw.split())
    for a, b in INDB_TYPOS + INDB_SLASH:
        s = s.replace(a, b)
    for a, b in reversed(brackets(s)):
        inner = s[a + 1:b - 1]
        if INDB_HINGLISH.search(inner) and ";" not in inner and not inner.startswith("("):
            s = s[:a] + s[b:]
    s = " ".join(s.split())
    parts, last = [], 0
    for a, b in brackets(s):
        parts += [(False, s[last:a]), (True, s[a:b])]
        last = b
    parts.append((False, s[last:]))

    def plain(text):
        text = re.sub(r"\b([A-Za-z']+)/[A-Za-z']+\b", r"\1", text)
        return re.sub(r"[A-Za-z][A-Za-z']*", lambda m: m.group(0) if m.group(0) in INDB_PROPER else m.group(0).lower(), text)
    s = "".join(t if inside else plain(t) for inside, t in parts).strip()
    s = s.replace("black forest", "Black Forest")
    return s[:1].upper() + s[1:]


def indb(path, names_path):
    """The Indian Nutrient Databank's recipes. Values are per 100 g of the cooked recipe; each also has its own serving unit
    (a bowl, a piece, a tea cup) with the serving's energy, from which the serving's weight follows."""
    over = read_names(names_path)
    rows = list(xlsx(path, "Nutrient Data"))
    ix = {c: i for i, c in enumerate(rows[0])}

    def num(r, col):
        try:
            v = float(r[ix[col]])
        except (ValueError, IndexError):
            return None
        return v if v == v else None
    out, used, doubtful = [], set(), []
    for r in rows[1:]:
        raw = " ".join(r[ix["food_name"]].split())
        if INDB_SKIP.search(raw):
            continue
        used.add(raw)
        kcal, p, f, c, fib, na = (num(r, k) for k in ("energy_kcal", "protein_g", "fat_g", "carb_g", "fibre_g", "sodium_mg"))
        if None in (kcal, p, f, c) or indb_doubtful(raw, kcal, p, f, c):
            doubtful.append(raw)
            continue
        # IFCT's carbohydrate leaves fibre out, the other files count it in (net carbs takes it off again); INDB's
        # sugar column is free sugars only, so total sugars stay unknown
        n = {"kcal": kcal, "p": p, "f": f, "c": None if c is None else c + (fib or 0.0), "fib": fib, "na": na}
        n = {k: v for k, v in n.items() if v is not None}
        unit = r[ix["servings_unit"]].strip().lower().replace(";", " ").replace("=", " ").replace("parantha", "paratha")
        grams = indb_serving(unit, kcal, num(r, "unit_serving_energy_kcal"))
        code = r[ix["food_code"]]
        row = make_row(code, "I", "in" + code[:3], over.get(raw) or indb_name(raw), n, "%s=%.1f" % (unit, grams) if grams else "")
        if row:
            out.append(row)
    stale = sorted(set(over) - used)
    if stale:
        sys.exit("Build stopped, indb_names.tsv names foods that are not imported: " + "; ".join(stale[:10]))
    print("INDB: %d recipes kept, %d left out because their numbers cannot be right" % (len(out), len(doubtful)))
    return out


def ciqual(path, names_path):
    """The prepared dishes and bakery items of the French CIQUAL table that ciqual_names.tsv lists, per 100 g as sold or served."""
    keep = read_names(names_path)
    rows = list(xlsx(path, "food composition"))

    def num(s):
        s = s.strip().replace(",", ".")
        if s in ("", "-"):
            return None
        if s.startswith("<") or s == "traces":
            return 0.0
        try:
            return float(s)
        except ValueError:
            return None
    out, used = [], set()
    for r in rows[1:]:
        raw = " ".join(r[7].split())
        if raw not in keep:
            continue
        used.add(raw)
        kcal, p, fat, c, sug, fib, salt, na = (num(r[i]) for i in (10, 14, 17, 16, 18, 26, 49, 60))
        if na is None and salt is not None:
            na = salt * 393.4  # sodium is 39.34% of salt
        # CIQUAL's carbohydrate is the available kind (fibre counted apart, as in the EU label): add the fibre back, as for CoFID
        n = {"kcal": kcal, "p": p, "f": fat, "c": None if c is None else c + (fib or 0.0), "fib": fib, "sug": sug, "na": na}
        row = make_row(r[6], "Q", "q" + r[1], keep[raw], {k: v for k, v in n.items() if v is not None}, "")
        if row:
            out.append(row)
    stale = sorted(set(keep) - used)
    if stale:
        sys.exit("Build stopped, ciqual_names.tsv names foods that are not in the table: " + "; ".join(stale[:10]))
    return out


# AUSNUT's unit words as the app says them; the food's own name already says what it is, and a diary entry keeps its unit's name
AUSNUT_UNITS = {"pieces": "piece", "spring roll": "roll", "vietnamese roll": "roll"}


def ausnut(profiles_path, measures_path, names_path):
    """The international dishes of Australia's AUSNUT 2023 that ausnut_names.tsv lists, per 100 g as eaten, with the survey's own piece sizes."""
    keep = read_names(names_path)
    rows = list(xlsx(profiles_path, "Food nutrient profiles"))
    head = {" ".join(h.split()): i for i, h in enumerate(rows[2])}
    cols = ("Energy with dietary fibre (kJ)", "Protein (g)", "Total fat (g)", "Available carbohydrate, with sugar alcohols (g)",
            "Total sugars (g)", "Dietary fibre (g)", "Sodium (Na) (mg)")
    if any(c not in head for c in cols):
        sys.exit("Build stopped, the AUSNUT nutrient profiles have no column: " + "; ".join(c for c in cols if c not in head))

    def num(r, i):
        try:
            return float(r[i])
        except (ValueError, IndexError):
            return None
    found, used = {}, set()
    for r in rows[3:]:
        raw = " ".join(r[3].split()) if len(r) > 3 else ""
        if raw not in keep:
            continue
        used.add(raw)
        if r[2] == "Borrowed":  # copied from other countries' tables: third-party data under its own terms
            sys.exit("Build stopped, ausnut_names.tsv lists a food FSANZ borrowed from another country's table: " + raw)
        kj, p, fat, c, sug, fib, na = (num(r, head[k]) for k in cols)
        # kJ to kcal; the carbohydrate is the available kind (fibre counted apart): add the fibre back, as for CoFID
        n = {"kcal": None if kj is None else kj / 4.184, "p": p, "f": fat, "c": None if c is None else c + (fib or 0.0), "fib": fib, "sug": sug, "na": na}
        found[r[0]] = (r[1], keep[raw], {k: v for k, v in n.items() if v is not None})
    stale = sorted(set(keep) - used)
    if stale:
        sys.exit("Build stopped, ausnut_names.tsv names foods that are not in the table: " + "; ".join(stale[:10]))
    # Measures: a "density" row is grams per ml, meant only where its volume flag is 1 (liquids); the others weigh one piece
    liquid, pieces = {}, defaultdict(list)
    for m in list(xlsx(measures_path, "AUSNUT 2023"))[3:]:
        if len(m) < 11 or m[0] not in found:
            continue
        unit, size, g, q = m[5].strip().lower(), m[6].strip().lower().split("/")[0], num(m, 9), num(m, 4)
        if unit == "density":
            if m[10] == "1" and g:
                liquid[m[0]] = g
        elif unit and g and q and unit not in ("cup", "tablespoon", "teaspoon", "millilitre", "litre"):  # the app has those from the density
            pieces[m[0]].append((AUSNUT_UNITS.get(unit, unit), size, g / q))
    out = []
    for sid, (key, name, n) in found.items():
        parts, seen = (["ml=%g" % liquid[sid]] if sid in liquid else []), set()
        for unit, size, g in pieces[sid]:
            two_sizes = sum(1 for u, _, _ in pieces[sid] if u == unit) > 1
            k = re.sub(r"[;=]", " ", ("%s %s" % (size, unit)) if two_sizes and size else unit)
            if k not in seen:
                seen.add(k)
                parts.append("%s=%g" % (k, round(g, 1)))
        row = make_row(key, "A", "a" + sid[:3], name, n, ";".join(parts))
        if row:
            out.append(row)
    return out


def main():
    fnd, sr, cnf_dir, fndds_dir, cofid_path, indb_path, ciqual_path, ausnut_profiles, ausnut_measures, out_path = sys.argv[1:11]
    foundation_ids = {r["fdc_id"] for r in read(fnd + "/foundation_food.csv")}
    rows = usda(fnd, foundation_ids, "F", set())
    rows += usda(sr, None, "S", SR_SKIP_CATS)
    rows += cnf(cnf_dir)
    rows += fndds(fndds_dir)
    tools = os.path.dirname(os.path.abspath(__file__))
    rows += cofid(cofid_path, os.path.join(tools, "cofid_names.tsv"))
    rows += indb(indb_path, os.path.join(tools, "indb_names.tsv"))
    rows += ciqual(ciqual_path, os.path.join(tools, "ciqual_names.tsv"))
    rows += ausnut(ausnut_profiles, ausnut_measures, os.path.join(tools, "ausnut_names.tsv"))
    counts = {s: sum(1 for r in rows if r[1] == s) for s in MINIMUMS}
    blank = {s: sum(1 for r in rows if r[1] == s and any(v is None for v in r[5:8])) for s in MINIMUMS}
    for s in MINIMUMS:
        print("source %s: %d rows, %d kept with a blank protein, fat or carbs" % (s, counts[s], blank[s]), file=sys.stderr)
    low = ["%s has %d rows, minimum %d" % (s, counts[s], m) for s, m in MINIMUMS.items() if counts[s] < m]
    if low:
        sys.exit("Build stopped, a source fell below its minimum: " + "; ".join(low))
    # Foundation entries often list no household portions: borrow them from the same food in
    # SR Legacy / CNF (never from FNDDS dishes or CoFID, and their rows borrow nothing).
    # Negative lab values (e.g. carbs by difference of -0.4) become 0.
    by_name = {}
    for r in rows:
        if r[1] in DISH_SOURCES:
            continue
        for part in filter(None, r[11].split(";")):
            k, v = part.split("=", 1)
            by_name.setdefault(r[3].lower(), {}).setdefault(k, v)
    fixed = []
    for r in rows:
        r = list(r)
        mine = dict(part.split("=", 1) for part in filter(None, r[11].split(";")))
        if r[1] not in DISH_SOURCES:
            for k, v in by_name.get(r[3].lower(), {}).items():
                mine.setdefault(k, v)
        # INDB's and AUSNUT's serving units (bowl, tea cup, dumpling, wrap) are their own words, not count words
        r[11] = ";".join("%s=%s" % kv for kv in mine.items()) if r[1] in ("I", "A") else clean_counts(r[3], ";".join("%s=%s" % kv for kv in mine.items()))
        r[4:11] = [None if v is None else max(0.0, v) for v in r[4:11]]
        fixed.append(r)
    rows = fixed
    # renamed last: the portion rules above read the source's own name
    dish_names(rows, os.path.join(tools, "sr_names.tsv"))
    # Checks that list instead of silently accepting (alcohol, polyols and fibre explain some kcal gaps).
    off = []
    for r in rows:
        kcal, p, fat, c = r[4:8]
        if None in (kcal, p, fat, c):
            continue
        calc = 4 * p + 4 * c + 9 * fat
        if abs(kcal - calc) > 0.15 * calc and abs(kcal - calc) > 5:
            off.append(r[3])
    zero = sum(1 for r in rows if not r[4])
    print("%d rows with kcal more than 15%% from 4P+4C+9F; first 20: %s" % (len(off), off[:20]), file=sys.stderr)
    print("%d rows with zero energy (%.2f%% of %d)" % (zero, 100.0 * zero / len(rows), len(rows)), file=sys.stderr)
    if zero > 0.01 * len(rows):
        sys.exit("Build stopped: more than 1%% of rows have zero energy (%d of %d)" % (zero, len(rows)))
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write("# Food composition per 100 g; a blank value is not reported (unknown), 0 is reported as zero. Built by tools/build_foods.py\n")
        for line in SOURCE_LINES:
            f.write(line + "\n")
        for r in rows:
            name = r[3].replace("\t", " ").replace("\n", " ")
            f.write("\t".join([r[0], r[1], r[2], name] + ["" if v is None else "%g" % round(v, 2) for v in r[4:11]] + [r[11]]) + "\n")
    print(len(rows), "foods written")


if __name__ == "__main__":
    main()
