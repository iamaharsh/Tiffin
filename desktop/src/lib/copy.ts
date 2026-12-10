// Copy a recipe, a grocery list or a diary day as formatted text: HTML for apps that keep formatting (notes, mail,
// documents) and plain text for everything else, from what is on screen (so a scaled recipe copies scaled).
import type { DayView, Detail, GroceryItem } from './api';

/** Imported recipes are untrusted: every value is escaped before it goes into the HTML. */
const esc = (s: string) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
const kcal = (n: number | null) => (n == null ? '–' : `${Math.round(n).toLocaleString()} kcal`);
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
  const facts = [d.servings && (/^[\d.\s/–-]+$/.test(d.servings) ? `Serves ${d.servings}` : d.servings), d.prep_time && `Prep ${d.prep_time}`, d.cook_time && `Cook ${d.cook_time}`].filter(Boolean) as string[];
  if (facts.length) { p.push(facts.join(' · ')); h.push(`<p>${esc(facts.join(' · '))}</p>`); }
  if (d.description) { p.push('', d.description); h.push(`<p>${esc(d.description)}</p>`); }
  if (d.rows.length) {
    p.push('', 'Ingredients');
    h.push('<h3>Ingredients</h3>');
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
    p.push('', 'Directions');
    h.push('<h3>Directions</h3><ol>');
    d.steps.forEach((s, i) => {
      const text = s.map((x) => x.text).join('');
      p.push(`${i + 1}. ${text}`);
      h.push(`<li>${esc(text)}</li>`);
    });
    h.push('</ol>');
  }
  if (d.notes) { p.push('', 'Notes', d.notes); h.push(`<h3>Notes</h3><p>${esc(d.notes).replace(/\n/g, '<br>')}</p>`); }
  const url = /^https?:\/\//i.test(d.source_url) ? d.source_url : '';
  if (d.source || url) {
    const name = d.source || url;
    p.push('', `Source: ${name}${url && url !== name ? ` (${url})` : ''}`);
    h.push(`<p>Source: ${url ? `<a href="${esc(url)}">${esc(name)}</a>` : esc(name)}</p>`);
  }
  return { plain: p.join('\n') + '\n', html: h.join('') };
}

/** The items still to buy, by store section, in the list's order. */
export function groceryText(name: string, items: GroceryItem[]): { plain: string; html: string } {
  const p: string[] = [name];
  const h: string[] = [`<h2>${esc(name)}</h2>`];
  const left = items.filter((i) => !i.purchased);
  if (!left.length) return { plain: `${name}\nEverything is bought.\n`, html: `<h2>${esc(name)}</h2><p>Everything is bought.</p>` };
  const sections = new Map<string, GroceryItem[]>();
  for (const i of left) sections.set(i.aisle || 'Other', [...(sections.get(i.aisle || 'Other') ?? []), i]);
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
    p.push('', 'Exercise');
    h.push('<h3>Exercise</h3><ul>');
    for (const x of v.exercise.entries) {
      const line = [x.name, x.minutes_text, x.kcal_text].filter(Boolean).join(', ');
      p.push(`- ${line}`);
      h.push(`<li>${esc(line)}</li>`);
    }
    h.push('</ul>');
  }
  if (!v.slots.some((s) => s.entries.length) && !v.exercise.entries.length) { p.push('', 'Nothing logged.'); h.push('<p>Nothing logged.</p>'); }
  const t = v.totals;
  const total = `Total: ${kcal(t.calories)} · Protein ${grams(t.protein)} · Carbs ${grams(t.carbs)} · Fat ${grams(t.fat)}`;
  p.push('', total);
  h.push(`<p><strong>${esc(total)}</strong></p>`);
  return { plain: p.join('\n') + '\n', html: h.join('') };
}
