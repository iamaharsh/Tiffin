# Feature Landscape

**Domain:** Nutrition / calorie / health tracker (Cronometer and MyFitnessPal style), added to an existing desktop recipe manager (Tiffin, Tauri + Svelte + Rust)
**Researched:** 2026-11-13
**Overall confidence:** MEDIUM-HIGH. Cronometer screens and layout are HIGH (read directly from 18 of the 41 reference screenshots, spread across the set). MyFitnessPal behaviour and the formulas are MEDIUM (established, widely documented industry behaviour from training knowledge; no live web verification was run for this file). Repo facts are HIGH (read from `app/src/nutrition.rs`, `app/src/model.rs`, `app/data/foods.tsv`).

## What the reference screenshots show (so requirements match what the user cares about)

Cronometer's left nav is: Dashboard, Diary, Trends (Charts, Nutrition Report, Print Report, Snapshots), Foods (Custom Meals, Custom Recipes, Custom Foods, Repeat Items, Suggest Food, Ask the Oracle, Search Foods), More (Targets + Profile, Macro Scheduler, Fasting, Display Settings, Sync a Device, Sharing, Referrals, Your Account). The user captured all of these, including Gold-locked ones, so these are the screens they have in mind.

| Screen | What it contains (observed) | Implication |
|--------|-----------------------------|-------------|
| Diary | Date prev/next + calendar + "day complete" check; top buttons Food / Exercise / Biometric / Note / Fast; groups Uncategorized, Breakfast, Lunch, Dinner, Snacks each with a kcal and macro subtotal in the header; row = name, amount, unit; "..." menu: Mark Day Complete, Copy Previous Day, Copy to Today, Copy Current Day, Paste, Clear All, Clear Amounts, Sort All By Time, Diary Settings; Water tracker (glasses + total vs goal); "Daily Target Editor" chip showing which target template applies that weekday | The diary is one page with several entry types, not just food. Day-level copy/paste/complete are first-class. |
| Diary summary | Energy Summary donuts: Consumed / Expenditure / Remaining kcal, with a Target<->Consumed toggle; bar list Energy, Protein, Net Carbs, Fat with "x / target" and %; Energy line shows "net" (consumed minus logged exercise), e.g. `240.0 (-401.0 net) / 1977 kcal` | Remaining = target + exercise - food. Net carbs is shown in place of total carbs. |
| Nutrient panel | Highlighted nutrients ring row (Fiber, Iron, Calcium, Vit A, C, B12, Folate, Potassium), then full tables General / Carbohydrates (Carbs, Net Carbs, Fiber, Insoluble/Soluble, Starch, Sugars, Added Sugars) / Lipids (Fat, MUFA, PUFA, Omega-3 ALA/DHA/EPA, Omega-6...) / Protein / Vitamins / Minerals, each with amount, bar and % of target | The micronutrient view is a per-day table with % of target. Needs far more nutrient columns than the repo has (see Dependencies). |
| Targets + Profile | Energy Target (e.g. 1976 kcal) with "Show target breakdown"; macro target mode tabs Ratios / Fixed Targets / Keto Calculator; protein shown as 30% / 600 kcal / 150 g (percent and grams linked) | Macro goals in grams or %, with kcal and grams shown together. Keto calculator is a preset, not a separate engine. |
| Macro Scheduler | Per-weekday dropdown (Sunday..Saturday) choosing a named target template; "New Template"; shown in the diary as "Daily Target Editor" | Different targets per weekday (e.g. training vs rest day). Gold-gated at Cronometer; cheap for us. |
| Dashboard | Energy History bar chart, Weight Change chart, Streaks (day / food / exercise / biometric), Weight Goal Overview (goal weight 65 kg, **Goal Forecast date**), Log Weight button, Fasting card, Sleep (device) | Goal forecast date and streaks are what makes the dashboard feel alive. |
| Trends > Charts | Stacked area of macro kcal (Alcohol, Fat, Carbs, Protein) over months; Weight (kg) line chart with metric dropdown, range dropdown (Last 2 weeks...), day filter (All Days), "Show Full Data", y-axis unit; Chart Library list (Energy Consumed, Single Biometric, Single Nutrient, Weight + Body Fat, Weight + Waist Size, Lipid Panel, Blood Pressure + HR, CGM, Sleep...) | Charts = a metric picker + range picker. Weight + body fat and weight + waist overlays are the ones that matter here. |
| Trends > Nutrition Report | Average over a range ("Daily Averages for: Last 7 days", Include Today, Filter Days, Include Supplements); Energy Summary + Targets + full nutrient table for the averaged period | Reuse the diary nutrient panel with a date-range average. Cheap once the panel exists. |
| Trends > Print Report | Checkboxes: Daily Diary, Calories Summary, Nutrient Targets, Charts | A printable/PDF report. Low priority; Tiffin already exports CSV/JSON. |
| Trends > Snapshots | "Add Snapshot to view your progress over time" (progress photos + measurements) | Defer; body measurements log covers the data need. |
| Foods | Custom Meals (combine foods + recipes, "Explode Meal" to split into entries), Custom Recipes (create / import from website), Custom Foods, Repeat Items, Suggest Food (AI, diet/category/exclusion filters), Ask the Oracle (rank foods by a chosen nutrient, top 25, by category), Search Foods with "My Top Foods" list | Frequent foods ("My Top Foods") are the default empty-state of search. Oracle is a nutrient-ranked query that the bundled DB can answer offline. |
| Display Settings | kcal vs kJ, Timestamps in Diary, Always Explode Meals, Show Diary Groups, group subtotals mode (Macronutrients), Nutrient Balances gauges (Omega-6:3, Ca:Mg, K:Na, Zn:Cu...) | Energy units and "meal as one line or exploded" are settings users actually reach for. |
| Fasting | Enable Fasting, New Fast, Fasting History table (Name, Duration, Start, Finish, Comments), show on Dashboard/Diary, "ask to stop fast when adding food" | Self-contained module; defer. |
| Sync a Device / Sharing / Account | Garmin, Polar, Dexcom, Suunto, Apple Health, Health Connect, Samsung Health; photo-logging data sharing; Account: Export Data (CSV), Bulk Delete, Delete Account, ads, newsletters | Out of scope this milestone (matches PROJECT.md). Export Data and Bulk Delete are the only bits worth copying; Tiffin already exports. |

Note the user's own diary shows Garmin-imported "Daily Activity" as an Uncategorized row with negative kcal. In Tiffin, logged exercise should appear the same way: a row with negative kcal in the diary, which feeds "net".

## Table Stakes

Features users expect. Missing means the product feels incomplete or the numbers are untrustworthy. Complexity is for the Rust logic plus the Svelte UI together.

### Diary

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Per-day diary with Breakfast / Lunch / Dinner / Snacks, date prev/next/calendar jump | Core loop of every tracker | Med | Entries keyed by local date (ISO `YYYY-MM-DD`), not a UTC timestamp, so the day never shifts with the timezone. Per-group kcal + macro subtotal in the header (Cronometer). |
| Add entry: search, pick, set amount + unit, see kcal/macros update live, choose meal group | Core | Med | Same dialog for food, My Food, recipe. Live recalculation as amount changes. Default meal group from time of day. |
| Edit amount / unit / move to another meal group / delete an entry | Core | Low | Inline edit of the amount cell, drag or menu to move between groups. Undo for delete (a toast with Undo) protects the "never lose data" core value. |
| Portion units g, oz, cups (and ml, tbsp, tsp), servings, plus per-item counts (1 egg, 1 slice) | Required by the milestone; every tracker has it | Med-High | g/oz are exact. Cups/tbsp need a density; the repo's `foods.tsv` has `ml=` (grams per ml) for many but not all foods, and `piece=`/`each=` counts. Show only the units that can be computed for the chosen food; never silently fall back to a wrong guess. |
| Default serving per food and remembering the last-used unit/amount per food | Users log the same amount every time (this user weighs bowls in grams) | Low | Store last amount per food id. Saves most clicks of any feature on this page. |
| Recent and frequent foods shown before typing (MFP "Recent / Frequent", Cronometer "My Top Foods") | Typing a search for the same 20 foods daily is the top complaint in every tracker | Low | Derive from diary history, no extra store. |
| Quick Add calories (and optional protein/carbs/fat) with no food attached | MFP has it; used when eating out or for a quick estimate | Low | A diary entry with a name ("Quick add"), kcal and optional macros. Counts in totals but has no micronutrients; flag it so reports can say "x% of calories are unlabelled". |
| Copy previous day / copy to today / copy a single meal group to another day or group | Seen in the Diary "..." menu; MFP "Copy from Yesterday / Copy Meal" | Low-Med | Copy entries, never reference them, so editing history later cannot change a copy. Paste target is a day or a meal group. |
| Clear / delete day entries, with confirmation and undo | Diary "..." menu: Clear All, Clear Amounts | Low | Goes through the existing snapshot path for bulk deletes. |
| Mark day complete | Cronometer check mark by the date; MFP "Complete this entry" | Low | A per-day flag. It is what lets trends and averages ignore days the user forgot to log (an incomplete day looks like a 400 kcal day and ruins averages). Default: days with no entries or not completed are excluded from averages by a setting. |
| Daily totals: kcal, protein, carbs, fat vs targets, with remaining kcal | Core | Low-Med | Remaining = target + exercise burn - food (see Exercise). Bars show amount / target and %. Colour for over/under; amber when over the calorie target, not alarming red. |
| Net carbs shown next to total carbs | Cronometer shows Net Carbs instead of Carbs in the summary; low-carb users need it | Low | Net = carbs - fiber (- sugar alcohols when the data has them). Repo has fiber but no sugar alcohols; ship carbs - fiber and label it, add sugar alcohol later (the Cronometer screenshot's 22 g carbs / 11 g net for a protein bar needs sugar alcohols). |
| Food database search over the bundled USDA + CNF table (12,771 rows), offline, fast, typo-tolerant | Milestone requirement; Cronometer's whole identity is a clean database | Med | Ranking matters more than volume: exact word match, generic foods first, "raw" vs "cooked" visible, source badge (USDA / CNF / Open Food Facts / My Food). |
| Branded / packaged food lookup (Open Food Facts) | MFP's strength is branded foods | Med | Online only, fail gracefully. Show an Open Food Facts result as "unverified" with a source label; cache results locally so a logged food still works offline later. |
| Log a user's own recipe as N servings (or by grams eaten) | Milestone requirement; the reason to put a tracker in a recipe app | Med | Needs a recipe's per-serving nutrition (already computed) and a servings count. Snapshot the nutrition at log time (see Anti-Patterns/Pitfalls: editing a recipe must not rewrite past diary days). |
| Log a My Food (custom food) | Milestone requirement | Low | `MyFood` already has per-serving nutrition and serving grams. |
| Create a custom food by hand (name, serving, kcal/macros, optional micronutrients) | Every tracker has it; the database always has gaps | Low | Reuse `MyFood`. Required fields: name, serving size + unit, kcal, protein, carbs, fat. |
| Water log | Cronometer has a water card in the diary; MFP has it | Low | Glasses/ml per day with a goal. Cheap, but not in the milestone list; include only if time allows. |

### Targets, profile and goals

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Profile: sex, age (or birth date), height, weight, activity level, units (metric/imperial) | Milestone requirement | Low | Store birth date, not age, so it ages by itself. Weight comes from the latest weight log. |
| Calorie target = Mifflin-St Jeor BMR x activity factor +/- goal-rate adjustment | Milestone decision; industry standard | Low-Med | BMR = 10 w(kg) + 6.25 h(cm) - 5 age + 5 (male) or -161 (female). Factors 1.2 / 1.375 / 1.55 / 1.725 / 1.9. 1 kg of body weight ~ 7,700 kcal, so 0.5 kg/week = about 550 kcal/day. Show a "target breakdown" (BMR, activity, goal adjustment) like Cronometer's "Show target breakdown". Offer a manual override. |
| Safety floor on the calorie target and a cap on goal rate | MFP enforces a minimum (1,200 kcal women / 1,500 men) and warns; unbounded math produces unsafe targets | Low | Clamp and tell the user why, rather than silently changing the number. Cap loss at about 1% of body weight per week. |
| Macro goals in grams or percent, linked | Milestone requirement; Cronometer's "Ratios" vs "Fixed Targets" tabs | Med | Store one canonical form (grams) and derive the other, or store the mode and recompute when the calorie target moves. Percent mode must keep summing to 100%; kcal per gram 4/4/9. |
| Macro presets (balanced, high-protein, low-carb, keto) plus a protein-per-kg option | Milestone mentions presets | Low | Presets fill the fields; they are not a locked mode. Protein as g per kg body weight is how this user (high-protein) actually thinks. |
| Goal weight and goal rate | Milestone requirement | Low | Rate in kg/week or lb/week; goal weight enables the forecast date (differentiator below). |
| Recalculate the target when weight changes, but ask first | Weight goes down, BMR goes down, target should follow; surprise changes erode trust | Low | Offer "update target?" after a new weight is logged, do not do it silently. |

### Exercise

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Exercise log: activity, duration (and distance/reps optional), estimated kcal burned | Milestone requirement | Med | kcal = MET x weight(kg) x hours (1 MET = 1 kcal/kg/h). Ship a small built-in MET list from the Compendium of Physical Activities (running by pace, walking, cycling, swimming, weightlifting, yoga, HIIT...). Allow typing kcal directly to override. |
| Burn adds to the day's budget; shown as a negative row and in "net" | Cronometer diary shows exercise as negative kcal and "net"; MFP adds it to Remaining | Low | One rule, stated in the UI: Remaining = Target + Exercise - Food. |
| Activity level means "daily life without logged workouts" | Without this, logged exercise double counts | Low | Put one line of help text on the activity-level field. This is the most common source of "I'm eating back my workout twice" confusion. |
| Eat-back percentage setting | Users and dietitians commonly advise eating back only part of the estimate because MET estimates run high | Low | I decided: default 100% to match the project decision and MFP; expose a 0-100% setting. |
| Recent / repeat exercises, edit and delete | Same convenience as food | Low | Reuse the recent-items pattern. |

### Biometrics and trends

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Log weight (date, value, unit), edit and delete | Core | Low | One value per day; a second log the same day replaces or averages by choice. Store in kg internally. |
| Log body-fat % and body measurements (waist, hips, chest, arm, thigh, neck) | Milestone requirement | Low | Generic "biometric" record: metric id, date, value, unit. The same shape also covers blood pressure etc. later. |
| Weight chart with range selector (2 weeks / month / 3 months / year / all) and a smoothed trend line | Cronometer Trends > Charts; MFP weight chart | Med | Daily weight is noisy. Draw dots plus a trend line (see Differentiators). Show a plain empty state when there are fewer than 2 points (the user's own screenshot shows a flat 2-point line, which tells you little). |
| Weight + body fat overlay chart; weight + waist overlay | In Cronometer's Chart Library | Med | Two y-axes; reuse one chart component with series config. |
| Energy history chart (kcal per day vs target) | Cronometer dashboard "Energy History" | Low-Med | Bars per day with the target as a line; days not marked complete shown faded. |
| Macro history chart (stacked protein/carb/fat kcal) | Cronometer Charts (Alcohol, Fat, Carbs, Protein stacked) | Med | Needs a chart library or hand-rolled SVG; pick once for all charts. |
| Weight change summary (e.g. "-0.8 kg in 30 days") | Dashboard "Weight Change" | Low | |
| Dashboard: today's energy summary, weight card, log weight button | The landing page | Med | Keep it to four cards. Cronometer's dashboard also carries streaks, sleep and fasting; skip those. |

### Scanning and label capture

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Barcode from an image (file picker + drag and drop): decode UPC/EAN, look up, show product, choose amount, log | Milestone requirement; MFP/Cronometer's most loved shortcut (they use the live camera, which is out of scope here) | Med-High | The repo already does barcode-number lookup via Open Food Facts; the new part is decoding the image. Validate the check digit before lookup, and show the decoded number so the user can fix a misread. Handle "not found" with a path to a label photo or a manual custom food. |
| Nutrition-label photo creates a custom food when nothing matches | Milestone requirement | Med | `labels.rs` (Windows OCR) exists. The review step is the feature: show parsed values next to the photo, flag missing fields, let the user correct before saving. Per-serving vs per-100 g toggle is where OCR most often goes wrong. |
| Not-found fallback chain: database, then barcode, then label photo, then manual custom food | Every dead end loses a user | Low | A single "Can't find it?" row at the bottom of search results with those three actions. |

### Data safety (table stakes for this app's Core Value)

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Diary and biometrics saved in the same atomic store, covered by snapshots/backup/restore, included in export | PROJECT.md Core Value | Med | A diary grows every day (a year is about 1,500 entries); decide early whether it stays one JSON document or moves out (flag for the architecture researcher). |
| CSV export of diary, weight and measurements | Cronometer "Export Data"; people leave if their data is trapped | Low | `health.rs` already exports Cronometer/MFP-ready files; extend to the new records. |
| Energy units kcal / kJ | Cronometer Display Settings | Low | Display-only conversion (1 kcal = 4.184 kJ). Canada and Australia use kJ; cheap. |

## Differentiators

Features that set the product apart. Not expected on day one, but valued, and several are cheap here because the recipe app already exists.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| Log straight from the recipe library: "Log this recipe" on a recipe page, plus meal plan to diary ("log today's planned meals") | The unique advantage over Cronometer and MFP, where recipe import is paywalled or clunky (the screenshots show Custom Recipes import is Gold-locked) | Med | Meal plan entries already name recipes and servings. One button turns a planned day into diary entries. This is the strongest reason for the user to open the tracker inside Tiffin. |
| Pantry and grocery awareness: "what can I log from what I have", scale a recipe to what was actually eaten (grams on the plate) | Cooking is the reason this user tracks; weighing portions (bowls, seitan, protein powder) is their workflow | Med | Log by grams eaten of a recipe (not only whole servings). |
| Micronutrient view (full panel: vitamins, minerals, fatty acids, % of target) | Cronometer's signature feature, and the reason people pay for it | High | **Blocked by data**: `foods.tsv` carries only kcal, protein, fat, carbs, fiber, sugar and sodium per 100 g (`Nutrition` has those 7 fields). A real panel means widening the table (USDA FDC has ~60 nutrients per food; CNF has a similar set), `build_foods.py`, the `Nutrition` struct, My Foods and label OCR. Phase it: data pipeline first, then the UI. Quick Add and many My Foods will have gaps, so show "-" not 0 (Cronometer does the same in the screenshot) and never count a missing value as zero. |
| Per-weekday targets ("Macro Scheduler") with named templates (training day, rest day) | Seen in screenshots; Gold-locked at Cronometer; valuable for people who eat differently on lifting days | Low-Med | A named target set plus a weekday-to-template map; the diary shows which template is active and allows a one-day override. Calculation reads "targets for date D", which also fixes a real bug class: changing today's target must not rewrite last month's history, so store the target in effect with each day or keep dated target versions. |
| Weight trend line (exponential moving average) and goal forecast date | Cronometer dashboard "Goal Forecast: May 02, 2027" | Low-Med | EMA with smoothing about 0.1 (Hacker's Diet), forecast from the trend slope, with a plain "not enough data yet" until about 2 weeks of points. Say "forecast", not "promise". |
| Adaptive target check ("your trend says you burn about X kcal/day") from logged intake vs weight trend over 3-4 weeks | MacroFactor's whole pitch; no competitor in the free tier does it | High | Needs consistent logging and complete-day flags to be trustworthy. A later milestone, but "mark day complete" in this milestone is what makes it possible. |
| Custom meals (saved combos like "Weekday breakfast") with explode | Cronometer Foods > Custom Meals; faster than copy-day for repeated breakfasts | Med | A meal is a named list of (food, amount). Logging can add one line or explode into entries (setting "Always explode meals"). Sits well next to recipes; decide if a recipe with no cooking steps already covers it. |
| Repeat Items (foods that auto-add on chosen days) | Cronometer Foods > Repeat Items; for the daily protein shake | Low-Med | Rule: food + amount + meal group + weekdays; materialise entries when the day is opened, so history stays real entries. |
| Nutrient search ("Ask the Oracle": top 25 foods by potassium / protein per kcal) | Fun, useful, and answerable fully offline from the bundled table | Low-Med | Only worth it after micronutrients exist; protein-per-100-kcal works today with the current 7 columns and suits a high-protein user. |
| Remaining-macros hints ("you have 38 g protein left; these foods fit") | Cronometer Suggest Food (AI, paywalled) | Med | Do it without AI: rank database foods and the user's own recipes by how well they fill the remaining protein/carb/fat. Cheap, offline and private. |
| Nutrition report: averages over a period (7/30 days), complete days only | Cronometer Trends > Nutrition Report | Low-Med | Reuse the day panel with an averaging function. |
| Printable or PDF report (diary, summary, charts) for a dietitian or doctor | Cronometer Print Report | Med | Print stylesheet from the same views, not a separate renderer. Defer if time-boxed. |
| Streaks (days logged) | Cronometer dashboard | Low | Cheap, mildly motivating. Only count days marked complete. |
| Water tracking with a goal | Cronometer diary card | Low | Listed here instead of table stakes because the milestone brief does not ask for it. |
| Timestamps on entries | Cronometer setting | Low | Optional per-entry time; "Sort by time" is just a view. Not needed for the four meal groups. |
| Keto / net-carb targeting and a keto calculator preset | Cronometer Targets tab | Low | A preset over the macro engine, if net carbs are shown. |
| Notes on a day | Cronometer "Note" button | Low | A free-text field per day; helpful for explaining outliers. |

## Anti-Features

Features to deliberately NOT build, with the reason and the alternative.

| Anti-Feature | Why Avoid | What to Do Instead |
|--------------|-----------|-------------------|
| Accounts, login, email, 2FA, subscription tiers, Gold upsell banners, ads, referrals | Tiffin is a local-first app; every Cronometer screenshot is full of these and they are noise for the user | Local data only. No locked features: everything shipped is available. |
| Social features (friends, feeds, leaderboards, sharing diaries, community forums) | MFP's social layer is a privacy and moderation burden and nobody asked | The CSV/PDF export covers sharing with a dietitian. |
| AI meal-photo recognition, voice logging, "Suggest Food" powered by an AI API | Already out of scope in PROJECT.md (paid API; deferred) | Rule-based "foods that fit your remaining macros" (Differentiators). |
| Live camera barcode scanner on desktop | Out of scope; desktop reads image files | Image pick/drop now; live scanning arrives with mobile. |
| Wearable and health-platform sync (Garmin, Apple Health, Health Connect, Dexcom, Polar, Suunto) | Out of scope; phone-only platforms | Manual exercise and weight logging. Keep the exercise record shape generic (source field) so imports can be added later. |
| Gamified streak shaming, red "you failed" over-calorie states, calorie-burn "rewards" | Disordered-eating risk; MFP is regularly criticised for it | Neutral colour for over-target, no judgement copy. |
| Aggressive weight-loss defaults (below the 1,200/1,500 kcal floor, or more than about 1 percent of body weight per week) | Real harm; the calculator could produce it if unclamped | Clamp, warn, explain. Add a short "not medical advice" line in the profile screen. |
| Crowd-sourced unverified database as the primary source | Cronometer's reputation is verified data; MFP's user-submitted entries are famously wrong (duplicates, wrong units) | Generic USDA/CNF first; Open Food Facts results marked as unverified; keep the user's corrected foods in My Foods. |
| Sleep, blood glucose (CGM), blood pressure, lipid panel, mood, supplements/medication tracking | In Cronometer's Chart Library but unrelated to the milestone's goal and each needs its own units and range logic | Keep the biometric record generic so these can be added; do not build them now. |
| Fasting timer module | In the screenshots, but a stand-alone module and not in the milestone list | Defer. A later add-on (start/stop, history table); note that "ask to stop fast when adding food" couples it to the diary. |
| Nutrient-balance gauges (Omega-6:3, Ca:Mg, K:Na), nutrition scores (Immune Support, Bone Health), PRAL | Niche, Gold-locked at Cronometer, and need the full micronutrient dataset first | Skip. Revisit only after the micronutrient panel is proven. |
| Progress-photo Snapshots | Photos of the user's body are sensitive and add storage and backup size | Body measurements log gives the numbers. |
| Cloud sync of the diary | Sync is deferred; known merge bugs exist | Local store + backup/restore + export only. |
| Unit conversions that guess (e.g. "1 cup of chicken" from a wrong density) | Silently wrong numbers destroy trust in a tracker faster than anything else | Only offer units the food data supports; otherwise ask for grams. |

## Feature Dependencies

```
Profile (sex, age, height, activity, goal rate) ---> Calorie target (Mifflin-St Jeor)
Calorie target ---> Macro goals (grams or %; presets) ---> Daily totals vs targets
Weight log ---> Profile weight ---> Calorie target (re-prompt on change)
Weight log ---> Weight trend (EMA) ---> Goal forecast date  (also needs Goal weight)
Weight/body-fat/measurement log ---> Biometric charts (shared chart component)

Food database search (bundled USDA/CNF) ---> Add-entry dialog ---> Diary entry
Portion units: g/oz exact; cups/tbsp need density from foods.tsv; servings/each need counts
Diary entry <--- Recipe serving (needs recipe per-serving nutrition, snapshotted at log time)
Diary entry <--- My Food <--- Label photo OCR (labels.rs) <--- also Barcode lookup (Open Food Facts)
Barcode image decode ---> Open Food Facts lookup ---> My Food (cached) ---> Diary entry

Diary entries ---> Recent/Frequent foods ---> Repeat Items, Custom Meals
Diary entries ---> Copy previous day / copy meal / clear day ---> Snapshot safety path
Mark day complete ---> Averages, Energy history, Nutrition report, Streaks, (later) adaptive targets

Exercise log (MET table + weight) ---> Burn ---> Remaining kcal (Target + Exercise - Food)

Per-weekday Macro Scheduler ---> dated target versions (history must not change when targets change)
Meal plan ---> "Log today's plan" into diary   (needs recipe logging first)

Micronutrient panel ---> widen foods.tsv + Nutrition struct + build_foods.py + My Foods + label OCR
Micronutrient panel ---> Nutrition report (full table), Oracle by nutrient, nutrient charts
Net carbs (carbs - fiber) ---> works now; sugar alcohols need the wider data
```

## Repo-specific findings that shape the roadmap

- **Micronutrients are not in the bundled data.** `app/data/foods.tsv` holds, per 100 g: kcal, protein, fat, carbs, fiber, sugar, sodium, plus portion hints (`ml=`, `piece=`, `each=`). `Nutrition` in `app/src/model.rs` has exactly those seven fields. The Cronometer-style vitamin/mineral/fatty-acid panel therefore needs a data and model change first, with a migration for `MyFood` and saved recipe estimates (`ESTIMATOR_VERSION` exists for this).
- **Portion units are partly there.** The table's `ml=` density and `piece=`/`each=` counts already support grams, ounces, cups/tbsp (where a density exists) and "1 egg" style counts. Foods with no density or count only get g/oz/serving.
- **Recipe, My Food, label OCR, barcode lookup and the nutrition-math engine already exist**, so the diary mostly adds a store, a totals engine, a targets engine and UI. The highest-risk new pieces are barcode image decoding, the exercise/MET table, and keeping a long-lived diary safe in the existing single-document store.

## MVP Recommendation

Prioritize (this milestone, in this order, because each unlocks the next):

1. **Targets engine and profile** (Mifflin-St Jeor, goal rate, floor/cap, macro grams/%, presets). Pure Rust, testable on its own, and the diary needs a target to show against.
2. **Diary core**: four meal groups, date nav, add via database search (g/oz/cups/servings), My Foods, recipe serving, edit/delete with undo, per-group and daily totals vs targets, remaining kcal, net carbs.
3. **Speed features that make daily use bearable**: recent/frequent foods with last-used amount, quick add, copy previous day, copy meal, mark day complete.
4. **Exercise log** feeding the budget (MET table, override kcal, eat-back percentage).
5. **Biometrics**: weight, body fat, measurements, weight chart with trend line, energy history chart, dashboard cards.
6. **Barcode-from-image and label-photo-to-custom-food** with the "can't find it" fallback chain.
7. **One differentiator**: "Log this recipe / log today's meal plan", because it uses what Tiffin already has and no competitor does it well.

Cheap additions to take if the schedule allows (each is Low): per-weekday targets with the Macro Scheduler, goal forecast date, water, day notes, kJ display, streaks.

Defer (with reason):
- **Micronutrient panel and Nutrient search ("Oracle")**: needs the wider food dataset; schedule as its own phase or milestone.
- **Custom Meals and Repeat Items**: copy-day plus recent foods cover most of the need first.
- **Adaptive targets**: needs weeks of complete-day data.
- **Fasting, Snapshots, Print Report, Nutrient Balances, Nutrition Scores, sleep/CGM/blood pressure**: not in the brief; each is a separate module.
- **AI, voice, wearables, live camera, accounts, social**: already out of scope.

## Sources

- Cronometer reference screenshots in `C:/Users/Harsh/Documents/RecipeStorageApp/referenceImages/cronometer/` (18 of 41 viewed: nav, Diary and its "..." menu, Energy Summary, nutrient tables, Targets + Profile, Macro Scheduler, Dashboard, Charts and Chart Library, Nutrition Report, Print Report, Snapshots, Custom Meals/Recipes, Search Foods, Suggest Food, Ask the Oracle, Fasting, Display Settings, Sync a Device, Sharing, Account). Confidence HIGH for what Cronometer shows.
- Repo files: `.planning/PROJECT.md`, `app/data/foods.tsv`, `app/src/nutrition.rs`, `app/src/model.rs`. Confidence HIGH.
- MyFitnessPal behaviour (Quick Add, Copy from Yesterday, Copy Meal, Recent/Frequent, Complete Diary, exercise calories added back, 1,200/1,500 kcal floors) and the formulas (Mifflin-St Jeor, activity factors 1.2 to 1.9, MET x kg x hours, about 7,700 kcal per kg, EMA smoothing) are from established, widely documented behaviour in training knowledge. Confidence MEDIUM; the web research-plan tooling was not run for this file, so re-verify the floor values and activity-factor wording against Cronometer/MFP help pages and the Compendium of Physical Activities before they become requirements text.
