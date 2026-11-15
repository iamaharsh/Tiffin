# Recipe Box (new design)

The Tauri version of Recipe Box: Svelte screens in `src/`, a thin Rust layer in `src-tauri/`
that uses all the logic from the `recipe_box` crate in `../app`.

Ported so far:

- **Recipes**: shelves, categories, pinned recipes, search, grid and list, right-click menu; the
  recipe page with scaling, units, rating, favorites, nutrition (also typed in by hand); new and
  edit (photo by button or drag-and-drop, Tidy formatting); duplicate; Trash with Undo, Put Back,
  Delete Forever and Empty Trash; Add to Meal Plan; Add to Grocery List; cook mode and timers.
- **Browser**: import by web address or pasted text, the review step (Fix All Formatting,
  duplicate merge), site rules and rules update files, and the recipe inbox folder.
- **Groceries**: lists, quick add, tick off, amounts ±1, sections, group by section or recipe,
  filters, add from the meal plan, pantry clean-up, clearing, all removals with Undo.

- **Pantry**: quick add, in/out of stock, bought and expiry dates, a "Use soon" strip, sorting
  and bands, out-of-stock items to a grocery list, removals with Undo.

- **Meals**: day, week and month views; drag a recipe from the picker onto a day (or pick one
  and click a day); drag meals between days; change breakfast/lunch/dinner/snack; remove or
  clear with Undo; make a grocery list for the days shown.

- **Menus**: reusable sets of meals over 1–28 days; add recipes to a day, drag them between
  days, rename, and put the menu on the meal plan from any start date (also from Meals ⋯).
  Deleting a menu has Undo.

- **Settings**: sync folder (and automatic sync every 5 minutes), one-file backup and restore,
  Version History rollback, health tracker export, the Claude inbox, update channel.

- **Foods**: search the bundled food tables and (on request) Open Food Facts; My Foods (your own
  foods, typed in or filled from a link, barcode or label photo) are added, edited and deleted here.

On Windows PowerShell, use `npm.cmd` if `npm` is blocked by the script policy.

## Run

```
npm install
npm run tauri dev                              # your real library
npx tauri dev -- -- --data-dir <folder>        # another library folder (e.g. a copy of app/shots/demo-data)
npm run tauri build                            # installer in src-tauri/target/release/bundle
```

Command-line flags (after `--` when started through `tauri dev`; directly on the built
`recipe-box-desktop.exe`):

```
--import <file or link>    drop a recipe file or web link in the inbox for the open window (or the next start) and quit
--self-test                run the built-in release checks, print each one, exit 1 if any fails
--data-dir <folder>        use another library folder
```
