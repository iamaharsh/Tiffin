// Copy a recipe, a grocery list or a diary day as formatted text: HTML for apps that keep formatting (notes, mail,
// documents) and plain text for everything else, from what is on screen (so a scaled recipe copies scaled).
import { dayLabel, type DayView, type Detail, type GroceryItem, type Meal, type MenuOut } from './api';
import { tx } from './i18n.svelte';

/** Imported recipes are untrusted: every value is escaped before it goes into the HTML. */
const esc = (s: string) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
const kcal = (n: number | null) => (n == null ? '–' : `${Math.round(n).toLocaleString()} ${tx('kcal')}`);
const grams = (n: number | null) => (n == null ? '–' : `${Math.round(n * 10) / 10} g`);

/** Put both forms on the clipboard; a web view without rich clipboard support still gets the text. */
export async function copyRich(plain: string, html: string): Promise<void> {
  try {
    await navigator.clipboard.write([new ClipboardItem({
      'text/plain': new Blob([plain], { type: 'text/plain' }),
      'text/html': new Blob([html], { type: 'text/html' }),
    })]);
  } catch {
    await navigator.clipboard.writeText(plain);
  }
}

export function recipeText(d: Detail): { plain: string; html: string } {
  const p: string[] = [d.card.name];
  const h: string[] = [`<h2>${esc(d.card.name)}</h2>`];
  const facts = [d.servings && (/^[\d.\s/–-]+$/.test(d.servings) ? tx('Serves {servings}', { servings: d.servings }) : d.servings), d.prep_time && tx('Prep {time}', { time: d.prep_time }), d.cook_time && tx('Cook {time}', { time: d.cook_time })].filter(Boolean) as string[];
  if (facts.length) { p.push(facts.join(' · ')); h.push(`<p>${esc(facts.join(' · '))}</p>`); }
  if (d.description) { p.push('', d.description); h.push(`<p>${esc(d.description)}</p>`); }
  if (d.rows.length) {
    p.push('', tx('Ingredients'));
    h.push(`<h3>${esc(tx('Ingredients'))}</h3>`);
    let open = false;
    for (const r of d.rows) {
      if (r.heading) {
        if (open) { h.push('</ul>'); open = false; }
        p.push('', r.text);
        h.push(`<h4>${esc(r.text)}</h4>`);
      } else {
        const line = [r.amount, r.text].filter(Boolean).join(' ');
        if (!open) { h.push('<ul>'); open = true; }
        p.push(`- ${line}`);
        h.push(`<li>${esc(line)}</li>`);
      }
    }
    if (open) h.push('</ul>');
  }
  if (d.steps.length) {
    p.push('', tx('Directions'));
    h.push(`<h3>${esc(tx('Directions'))}</h3><ol>`);
    d.steps.forEach((s, i) => {
      const text = s.map((x) => x.text).join('');
      p.push(`${i + 1}. ${text}`);
      h.push(`<li>${esc(text)}</li>`);
    });
    h.push('</ol>');
  }
  if (d.notes) { p.push('', tx('Notes'), d.notes); h.push(`<h3>${esc(tx('Notes'))}</h3><p>${esc(d.notes).replace(/\n/g, '<br>')}</p>`); }
  const url = /^https?:\/\//i.test(d.source_url) ? d.source_url : '';
  if (d.source || url) {
    const name = d.source || url;
    p.push('', `${tx('Source:')} ${name}${url && url !== name ? ` (${url})` : ''}`);
    h.push(`<p>${esc(tx('Source:'))} ${url ? `<a href="${esc(url)}">${esc(name)}</a>` : esc(name)}</p>`);
  }
  return { plain: p.join('\n') + '\n', html: h.join('') };
}

/** The items still to buy, by store section, in the list's order. */
export function groceryText(name: string, items: GroceryItem[]): { plain: string; html: string } {
  const p: string[] = [name];
  const h: string[] = [`<h2>${esc(name)}</h2>`];
  const left = items.filter((i) => !i.purchased);
  if (!left.length) { const done = tx('Everything is bought.'); return { plain: `${name}\n${done}\n`, html: `<h2>${esc(name)}</h2><p>${esc(done)}</p>` }; }
  const sections = new Map<string, GroceryItem[]>();
  for (const i of left) { const aisle = tx(i.aisle || 'Other'); sections.set(aisle, [...(sections.get(aisle) ?? []), i]); }
  for (const [aisle, list] of sections) {
    p.push('', aisle);
    h.push(`<h3>${esc(aisle)}</h3><ul>`);
    for (const i of list) {
      const line = [i.quantity, i.name].filter(Boolean).join(' ') + (i.note ? ` (${i.note})` : '');
      p.push(`- ${line}`);
      h.push(`<li>${esc(line)}</li>`);
    }
    h.push('</ul>');
  }
  return { plain: p.join('\n') + '\n', html: h.join('') };
}

/** A diary day: each meal's foods with amount and calories, exercise, then the day's totals. */
export function dayText(title: string, v: DayView): { plain: string; html: string } {
  const p: string[] = [title];
  const h: string[] = [`<h2>${esc(title)}</h2>`];
  for (const s of v.slots) {
    if (!s.entries.length) continue;
    p.push('', `${s.label} (${kcal(s.totals.calories)})`);
    h.push(`<h3>${esc(s.label)} <small>${esc(kcal(s.totals.calories))}</small></h3><ul>`);
    for (const e of s.entries) {
      const line = `${e.name}, ${e.amount_text}: ${kcal(e.calories)}`;
      p.push(`- ${line}`);
      h.push(`<li>${esc(line)}</li>`);
    }
    h.push('</ul>');
  }
  if (v.exercise.entries.length) {
    p.push('', tx('Exercise'));
    h.push(`<h3>${esc(tx('Exercise'))}</h3><ul>`);
    for (const x of v.exercise.entries) {
      const line = [x.name, x.minutes_text, x.kcal_text].filter(Boolean).join(', ');
      p.push(`- ${line}`);
      h.push(`<li>${esc(line)}</li>`);
    }
    h.push('</ul>');
  }
  if (!v.slots.some((s) => s.entries.length) && !v.exercise.entries.length) { const none = tx('Nothing logged.'); p.push('', none); h.push(`<p>${esc(none)}</p>`); }
  const t = v.totals;
  const total = tx('Total: {calories} · Protein {protein} · Carbs {carbs} · Fat {fat}', { calories: kcal(t.calories), protein: grams(t.protein), carbs: grams(t.carbs), fat: grams(t.fat) });
  p.push('', total);
  h.push(`<p><strong>${esc(total)}</strong></p>`);
  return { plain: p.join('\n') + '\n', html: h.join('') };
}

/** A title, then headed groups of lines (a group with an empty heading has none). Shared by the pantry, menus and meal plan. */
export function listText(title: string, groups: [string, string[]][], empty = tx('Nothing here yet.')): { plain: string; html: string } {
  const p: string[] = [title];
  const h: string[] = [`<h2>${esc(title)}</h2>`];
  const kept = groups.filter(([, lines]) => lines.length);
  if (!kept.length) return { plain: `${title}\n${empty}\n`, html: `<h2>${esc(title)}</h2><p>${esc(empty)}</p>` };
  for (const [heading, lines] of kept) {
    p.push('');
    if (heading) { p.push(heading); h.push(`<h3>${esc(heading)}</h3>`); }
    h.push('<ul>');
    for (const l of lines) { p.push(`- ${l}`); h.push(`<li>${esc(l)}</li>`); }
    h.push('</ul>');
  }
  return { plain: p.join('\n') + '\n', html: h.join('') };
}

const MEAL_ORDER = ['Breakfast', 'Lunch', 'Dinner', 'Snack'];
/** a calendar day (days since 1970-01-01) as "Thu, Dec 10" */
export const dayName = (day: number) => dayLabel(day);

/** The menu's days in order, each with its meals in meal order; recipes past the menu's length are hidden, as on screen. */
export function menuText(m: MenuOut): { plain: string; html: string } {
  const groups: [string, string[]][] = [];
  for (let d = 1; d <= m.days; d++) {
    const es = m.entries.filter((e) => e.day === d).sort((a, b) => MEAL_ORDER.indexOf(a.kind) - MEAL_ORDER.indexOf(b.kind));
    groups.push([tx('Day {n}', { n: d }), es.map((e) => `${tx(e.kind)}: ${e.name}`)]);
  }
  return listText(m.name, groups, tx('No recipes on this menu yet.'));
}

/** The planned meals from `from` to `to` (calendar days), a heading per day. */
export function mealPlanText(title: string, meals: Meal[], from: number, to: number): { plain: string; html: string } {
  const groups: [string, string[]][] = [];
  for (let d = from; d <= to; d++) {
    const ms = meals.filter((m) => m.day === d).sort((a, b) => MEAL_ORDER.indexOf(a.kind) - MEAL_ORDER.indexOf(b.kind));
    groups.push([dayName(d), ms.map((m) => `${tx(m.kind)}: ${m.name}`)]);
  }
  return listText(title, groups, tx('Nothing planned.'));
}
