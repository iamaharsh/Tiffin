# Recipe Box — mechanics sheet

What the rebuild takes from the original (Paprika Recipe Manager 3, v3.3.2, `Paprika.exe`) and
what is our own design. The same values are in `mechanics.json`. Addresses are .NET method
tokens (`0x06…`), the address form this program has.

## How the original was read

* `Paprika.exe` is a .NET Framework 4.6.1 program (x64, IL-only). It contains **no machine code**:
  Ghidra / the native engine find 0 functions (evidence `ev_5137b5a8…`), and
  `native_function_pseudocode` reports "no function" at method bodies (e.g. `Main`, RVA
  0x37963). Its real code is IL bytecode, so every method body was decoded from IL instead
  (read-only reflection; nothing executed): 5,037 method bodies scanned for constants and
  references, and the methods below disassembled instruction by instruction.
* Protection: `SuppressIldasm`, stripped names, control-flow flattening, and all text moved into
  an encrypted table. String lookups go through `0x06001513` (`table[n]`), filled at start-up by
  `0x06001512` from an embedded resource whose name is XOR-decoded by `0x06001514` and whose
  content is decrypted with DES + RSA by `0x0600152c`. **I did not break that encryption.** So
  every text value (regex patterns, SQL, labels) is unreadable, and its wording here is estimated.
  All numbers, branches and calls are read from the code.
* Readable data also used: enum names/values, model property names, embedded resources
  `Ingredients.*.json` (units, conversions, store sections) and `Javascript.browser.js`.
* The person confirmed: pages are parsed inside the app; no duplicate detection; no nutrition.

## Rules read from the code

| Rule | Value | Where |
|---|---|---|
| Amounts are exact fractions | numerator/denominator as BigInteger, reduced by GCD, sign kept on the numerator, 0 stored as 0/1 | `0x060007b9` (ctor), `0x060007c1` (reduce) |
| Typed decimals → fraction | continued-fraction expansion, stop when remainder ≤ tol·k² | `0x060007c6` |
| Decimal parse tolerance | **1E‑06** | `0x060007c7` (`ldc.r8 1E-06`) |
| Unicode fractions | ¼=1/4 ½=1/2 ¾=3/4 (chars 188–190); ⅓ ⅔ ⅕ ⅖ ⅗ ⅘ ⅙ ⅚ ⅛ ⅜ ⅝ ⅞ (chars 8531–8542) | `0x060007c8` |
| Largest denominator shown | **16** — finer amounts try a simpler fraction, else decimal | `0x060006a0` (`ldc.i4.s 16`) → `0x060007d7` |
| Metric vs US display | measurement-system flag picks decimal (`0x060007d6`) or fraction (`0x060007d7`) | `0x060006a0` |
| Decimal places | value ≥ **100**, ≥ **10**, else smaller — three formats (0 / 1 / 2 places estimated; format text encrypted) | `0x060007d6` (`ldc.r8 100`, `ldc.r8 10`) |
| Fraction text | "n/d" below 1, "w" whole, "w n/d" mixed | `0x060007d8` |
| Adjacent numbers | whole + fraction are added ("1 1/2"); quantity × quantity multiplied ("2 x 400 g") | `0x06000790` |
| Percentages | "N%" read as N/100 | `0x06000791` (`ldc.i4.s 100`) |
| Scaling | multiplies both ends of a range, then re-applies unit roll-up | `0x06000811` |
| ±1 amount steps | +1 / −1 on both ends; never below **0** | `0x06000813`, `0x06000814` (`ldc.r8 0`) |
| Same-ingredient test | one name each: names equal; several: name sets equal | `0x06000773` (`HashSet.SetEquals`) |
| Tagger | pattern searches over word-class sequences (e.g. Fraction, Other, Modifier, Number, Ingredient) | `0x06000807`, `Search` `0x06000801` |
| Pantry expiry categories | before today → expired; same day; same week; same month; otherwise later — used as section headings when sorted by Expiration Date (heading wording estimated) | `0x060004c1` with `0x06000945`, `0x06000946`, `0x06000947` |
| Pantry row date line | "Bought: d", then "Expired: d" if before today else "Expires: d", then a red "Out of Stock" | `PantryItemViewModel.get_DateText` `0x06000f8a` |
| When the date line shows | bought date set, or expiry date set, or Out of Stock | `get_ShowDate` `0x06000f89` |
| Pantry → grocery list | the chosen items go through a chooser dialog (pick which, then add) | `0x06000f63` (`ChooseIngredientsDialog`) |
| Week start | (dayOfWeek − locale's first day + 7) mod 7 | `0x06000950` |
| Periodic sync | **300 s** | sync service static ctor `0x060003a2` (`ldc.i4 300`), timer built ×1000 ms in `0x06000386` |
| Sync retry back-off | 5 × (failures + 1)² s, capped at **600 s**; failure counter +1 each retry | `0x0600039d` (`Math.Pow(n+1, 2)`), base 5 / cap 600 from `0x060003a2` |
| Retry after reconnect | **1 s** | `0x0600039c` (`ldc.r8 1` → scheduler `0x0600039f`) |
| Other 120 s timers | purpose unknown (labels encrypted); not used for sync | `0x060005c6` (`TimeSpan.FromSeconds(120)`) |
| New cooking timer | starts at **300 s** (5 min) | `TimerDialog` ctor `0x06000d3d` (`ldc.r8 300`) |
| Timer time entry | hours × 3600 + minutes × 60 + seconds (three steppers) | `0x06000d49`; reverse split `0x06000d4a` |
| Update "remind me later" | **7 days** | `0x060012a6` (`TimeSpan.FromDays(7)`) |
| Timer interval unit | seconds × **1000** ms | `0x0600039f` |
| Recipe search | split on spaces (empty parts dropped); a recipe matches if ANY word is found, ignoring case (`StringComparison` 5), in ANY of name, ingredients, directions, description, notes, source, source URL | `0x06000b7d` (`String.IndexOf(…, 5)`, flag set → match), fields from enum `RecipeSearchContext` |
| Trash filter | Trash (filter 5) shows only trashed recipes; every other view hides them | `0x06000b7d` (`ldc.i4.5`) |
| Favorites / Uncategorized | filter 3 needs the favorite flag; filter 4 needs zero categories | `0x06000b7d` (`ldc.i4.3`, `ldc.i4.4`, `Count ≤ 0`) |
| Several categories selected | "match all" setting: intersection size = number selected; otherwise any overlap | `0x06000b7d` (`Enumerable.Intersect`/`Count`) |
| Photo JPEG quality | **90** | `0x060005f6` (`JpegBitmapEncoder.QualityLevel = 90`) |
| Photo orientation | camera orientation 3 → rotate 180°, 6 → 90°, 8 → 270°; others untouched | `0x060005f8` |
| Photo scaling | fit: max ÷ longer side; fill: max ÷ shorter side then centre-crop to max × max; only when factor < 1; sizes rounded | `0x060005f3` (scale), `0x060005f4` (crop), `0x060005f8` |
| Photo DPI | normalised to 72 | `0x060005fa` (`ldc.r8 72`) |
| Photo size limit | passed in by callers inside the protected code, not readable — 1200 px is my estimate | — |
| Move to Trash / Restore | works on the whole selection; sets the recipe's trash flag (field `0x04000222`) true / false, saves, and sends an update to sync (`Send(recipe, 2, 1)`) | `0x06000f04` (trash, `ldc.i4.1`), `0x06000f06` (restore, `ldc.i4.0`), setter `0x06000500` |
| Delete for good | only recipes **already in Trash** are removed (others skipped); each sends a delete to sync (`Send(recipe, 1, 1)`); asked to confirm first | `0x06000f00` (`DeleteEntity` after the trash-flag check), `0x06000ef0` (`ConfirmDelete`) |
| Empty Trash button | shown only while the Trash category (filter 5) is selected | `0x06000ed0` (`EmptyTrashButton`) |
| Recipe right-click menu | in Trash: Restore only. Otherwise: Open, Edit (one recipe) · Print, Email, Duplicate (one recipe) · Add to Grocery List, Add to Meal Plan, Favorite, Pin · Export · Delete (last) | `0x06000ee2` (`AddItem` order) |
| One instance per user | app starts only if it is the first instance; the lock is a Mutex named from the app id **plus the Windows user name** | `Main` `0x06000bd5`, `0x06000bca` (`Environment.UserName`, `Mutex`) |
| Second launch | hands its command line to the running instance over a local IPC channel, then quits | `0x06000bcd` (IPC server), `0x06000bce` (IPC client) |
| Running window on a second launch | if minimized (state 1) → Normal (0); `Activate()`; if exactly one item was passed (argument count 2) the window opens it | `App.SignalExternalCommandLineArgs` `0x06000bd8` |
| Start-up file | first argument, or the ClickOnce activation data's local path | `0x06000bdb` |
| Scale (Scale & Convert) | typed or chosen **fraction**, read with the ingredient fraction reader; unreadable text means **1**; list of **8** presets (their text is encrypted — mine are ¼, ⅓, ½, 1, 1½, 2, 3, 4, estimated) | `IngredientScaleDialog` ctor `0x06000db2` (9-item array: blank + 8), `WindowLoaded` `0x06000db3` (`0x060007cd` parse, default 1/1) |
| Convert choices | **3**: keep units (no system) · US (system 1) · metric (system 0) | `0x06000db3` (select index from system), `0x06000db4` (index 1 → system 1, index 2 → system 0) |
| Clear grocery list | `ClearGroceryList(list, flag)` removes the list's items whose bought state is the **opposite** of the flag: flag false → bought items, flag true → still-to-buy items; each removal is sent to sync as a delete (`Send(item, 1, 1)`) | `0x0600092a`; callers `0x0600123e` (false), `0x0600123d` (true) |
| Grocery "Filters" menu | two groups: bought state (current one ticked), then recipe — an "all" choice plus one entry per recipe found on the list; picking one shows only that recipe's items | `0x0600122d` (`PurchasedMenu`, `RecipesMenu`; names from `0x06000a4d`) |
| Remove grocery / pantry items | selected items, after a confirmation | grocery `0x06001224`, pantry `0x06000f55` (`ConfirmDelete`) → `0x06000f73` (`DeleteEntity`) |
| Clear-all dialog (new) | the original has no one-click "all lists + pantry"; mine adds it with the original's three grocery choices (all / only bought / only still to buy), a confirmation, Undo for 10 s and a Version History snapshot | — |
| Top Rated / Most Recent | SQL text is encrypted (`0x06000aad`). The person confirmed: **no limit** on recipe count, so Most Recent lists every recipe newest first (no cut-off); Top Rated keeps ≥ 4 stars (estimated) sorted best first | person (2026-11-04) |
| Decimal numbers | follow the device locale: "1,5 kg" and "1.5 kg" both read as 1.5; three digits after a comma ("1,000 g") = thousands; decimals shown with the system's separator (Windows Region `sDecimal`) | person (2026-11-04); format thresholds `0x060007d6` |
| Ingredient format | quantity · unit · ingredient, with the number (whole, fraction, decimal, Unicode fraction) at the start | person (2026-11-04); fraction code `0x060007c6`–`0x060007c8` |
| Pantry wording | "In Stock" / "Out of Stock"; sorts Aisle, Date Added, Expiration Date, In Stock; Out of Stock items can be moved onto the grocery list | person (2026-11-04); enum `PantrySortOrder` |
| Free-version 50-recipe cap | not copied (a paywall, not a feature) | person (2026-11-04) |

## From readable data

| Item | Value | Source |
|---|---|---|
| Word classes | Other, Number, Fraction, Amount, Measurement, Unit, Modifier, Instruction, Ingredient, Punctuation, Adverb | enum `Paprika.Shared.Ingredients.Tag` |
| Volume per litre | tsp 202.88414, tbsp 67.628045, fl oz 33.814023, cup 4.2267528, pint 2.1133764, quart 1.0566882, gallon 0.26417205, ml 1000, cl 100, l 1 | resource `Ingredients.conversions.json` |
| Deciliter | file says 100 per litre; **corrected to 10** | same |
| Weight per gram | mg 1000, g 1, kg 0.001, oz 0.035273962, lb 0.0022046228 | same |
| Roll-up thresholds | 16 oz→lb, 1000 mg→g, 1000 g→kg, 3 tsp→tbsp, 16 tbsp→cup, 2 pt→qt, 4 qt→gal, 1000 ml→l | same, `thresholds` |
| Store sections | 24 sections | resource `Ingredients.ingredients.json` |
| Filters / sorts / views | All, Most Recent, Top Rated, Favorites, Uncategorized, Trash; Name/Rating/Most Recent; grocery by Aisle/Recipe; pantry Aisle/Added/Expires/In stock; meals Day/Week/Month | enums in `Paprika.Shared.Database.Queries`, `Paprika.Windows.*` |
| Layout | 1040×768; sidebar 208; categories 189; grocery lists 249; toolbar 48; cards 140 px on 160×230; blue #4A90E2 | reference pictures 1–5 (measured) |

## Our own design (estimated / new features)

| Item | Value |
|---|---|
| Simpler-fraction closeness | 0.001 (must be tighter than 1/300, since the original shows "4.33 tablespoons") |
| Expiry wording | "Expired:", "Expires today", "Expires this week", "Expires this month", "Expires:" |
| Review flag threshold | confidence < 0.75 (penalties: junk 0.5, clutter 0.6, unknown unit 0.4, sentence 0.45, no name 0.6, odd amount 0.3, unknown food 0.15) |
| Import order | page recipe data → site rule → plugin layouts → headings; >2-ingredient disagreement flagged |
| Site rules | 12 sites; Allrecipes v5, BBC Good Food v4, Delish v2, Tasty v2 checked live 2026-11-03 |
| Duplicates | same page, or 0.55·title + 0.45·ingredient overlap ≥ 0.72 |
| Snapshots | every 600 s of changes plus before risky actions; keep 50 |
| Top Rated | ≥ 4 stars (estimated), best first; Most Recent has no cut-off (confirmed) |
| Nutrition | 77-food table per 100 g with densities and item weights |
| Health tracker export | per-serving CSV + ingredient list, or JSON |
| Cuisines | "Cuisines" group with 25 sub-categories (African … Vietnamese); added to older libraries on open |
| Cuisine filing on import | page's `recipeCuisine` first (unlisted names become new sub-categories), else a guess needing a score ≥ 2 (hint word in the name = 2, in the ingredients = 1) |
| Recipe photos | upload (file picker or drag-and-drop) or the page's own picture on import; stored as JPEG (quality from the original), longest side ≤ 1200 px (estimated); drawn centre-cropped; kept in backups (base64) and copied both ways by folder sync |
