// Words that reach the screen as data rather than as text in a component: meal names kept in the library, the store sections the
// crate sorts groceries into, and the crate's fixed labels. They are translated where they are shown, with tx(word), and are listed
// here so the translation catalogue has them (tools/i18n-check.mjs reads every txm()). A word the crate adds later shows in English
// until it is listed here. Sentences the crate builds around a number or a date ("13 days logged in a row.") are not words: they
// stay in English until the crate hands the front end the parts instead (see the README note on translation).
import { tx, txm } from './i18n.svelte';

export const dataWords = [
  // meal names (stored in the library as these exact words, so only the display is translated)
  txm('Breakfast'), txm('Lunch'), txm('Dinner'), txm('Snack'),
  // store sections (app/src/groceries.rs AISLES, and the default one)
  txm('Produce'), txm('Meat'), txm('Seafood'), txm('Dairy'), txm('Breads and Cereals'), txm('Bakery'), txm('Baking Goods'),
  txm('Spices and Seasonings'), txm('Oils and Dressings'), txm('Sauces and Condiments'), txm('Canned and Jar Goods'),
  txm('Pasta, Rice and Beans'), txm('Frozen Foods'), txm('Beverages'), txm('Beer, Wine and Spirits'), txm('Snacks'), txm('Deli'),
  txm('International Cuisine'), txm('Baby Products'), txm('Health and Beauty'), txm('Pet Products'), txm('Cleaning Supplies'),
  txm('Home and Garden'), txm('Miscellaneous'),
  // an activity's value kind (stored as one of these two words)
  txm('kcal per hour'),
  // the day's budget (app/src/tracker/diary.rs) and the hit-rate ranges (trends.rs)
  txm('Over by'), txm('Week'), txm('Month'), txm('Year'),
  // activity levels and what each means (goals.rs)
  txm('Mostly sitting'), txm('Desk, study or home most of the day'), txm('Light movement'), txm('On your feet some of the day'),
  txm('On your feet'), txm('On your feet most of the day'), txm('Physical work'), txm('Hard physical work most of the day'),
  // macro presets (goals.rs)
  txm('Balanced'), txm('High Protein'), txm('Low Carb'), txm('Keto'),
  // the Reports page: its macro and nutrient names, and what it says when a food didn't report one (reports.rs)
  txm('Protein'), txm('Carbs'), txm('Fat'), txm('Net Carbs'), txm('Calories'), txm('Fiber'), txm('Net carbs'), txm('Sugar'), txm('Sodium'),
  txm('Not reported'), txm('Resting energy'), txm('Logged exercise'), txm('A day on average'),
  // the eight body measures every install has (body.rs BUILT_IN)
  txm('Weight'), txm('Body fat'), txm('Waist'), txm('Hips'), txm('Chest'), txm('Neck'), txm('Arms'), txm('Thighs'),
];

const builtInMeasures = ['weight', 'body_fat', 'waist', 'hips', 'chest', 'neck', 'arms', 'thighs'];

/** A body measure's name: the crate's word for the eight built-in ones, translated; a measure the person added keeps the name they gave it. */
export const measureName = (id: string, name: string): string => (builtInMeasures.includes(id) ? tx(name) : name);
