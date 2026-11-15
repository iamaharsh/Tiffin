---
name: Recipe Box
description: A home cook's recipe library for Windows with a calm, Mac-like feel. Warm paper neutrals, one teal for anything pressable, a bright tile for each section, and a spice label colour that follows each recipe everywhere.
colors:
  accent-teal: "#1F6F66"
  accent-teal-press: "#185A53"
  accent-text-dark: "#5FB8AC"
  accent-wash: "#E2F0ED"
  accent-wash-dark: "#1C3A36"
  sidebar: "#F1EDE6"
  sidebar-dark: "#1B1917"
  page: "#FBFAF7"
  page-dark: "#22201E"
  card: "#FFFFFF"
  card-dark: "#2B2826"
  well: "#F3F0EB"
  well-dark: "#2A2725"
  ink: "#1F1B18"
  ink-dark: "#ECE7E2"
  ink-2: "#5A534D"
  ink-2-dark: "#B6ADA4"
  ink-3: "#706862"
  ink-3-dark: "#9A9189"
  tile-recipes: "#E4572E"
  tile-browser: "#2F7DE1"
  tile-groceries: "#2E9E5B"
  tile-pantry: "#C98500"
  tile-foods: "#6A9A1F"
  tile-meals: "#8E5BD9"
  tile-menus: "#D6336C"
  label-saffron: "#946300"
  label-paprika: "#B04014"
  label-sage: "#4C7022"
  label-indigo: "#2E4F8A"
  label-cinnamon: "#76482C"
  label-sumac: "#8A2A60"
  label-plum: "#5E3A82"
  label-pepper: "#4A5560"
  label-ocean: "#146896"
  label-olive: "#66620E"
  unlabelled: "#6F6862"
  heart: "#D6334F"
  heart-dark: "#FF5C74"
  star: "#E09A12"
  star-off: "#DCD6CE"
  ok: "#1F7A45"
  ok-dark: "#5CC98A"
  warn: "#9A6200"
  warn-dark: "#E4A850"
  warn-wash: "#FDF3DC"
  protein: "#2F7DE1"
  carbs: "#D99400"
  fat: "#E4572E"
typography:
  display:
    fontFamily: "Segoe UI Variable Display, Segoe UI, system-ui, sans-serif"
    fontSize: "30px"
    fontWeight: 700
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  heading:
    fontFamily: "Segoe UI Variable Display, Segoe UI, system-ui, sans-serif"
    fontSize: "21px"
    fontWeight: 700
    letterSpacing: "-0.012em"
  card-title:
    fontFamily: "Segoe UI Variable Display, Segoe UI, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 600
    lineHeight: 1.25
  body:
    fontFamily: "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "14.5px"
    fontWeight: 400
    lineHeight: 1.45
  fine:
    fontFamily: "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
  label:
    fontFamily: "Barlow Condensed SemiBold, Segoe UI, sans-serif"
    fontSize: "12.5px"
    fontWeight: 600
    letterSpacing: "0.06em"
    textTransform: "uppercase"
rounded:
  swatch: "3px"
  chip: "5px"
  control: "9px"
  card: "14px"
  tile: "14px"
  dialog: "16px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "14px"
  lg: "22px"
  xl: "34px"
components:
  button-primary:
    backgroundColor: "{colors.accent-teal}"
    textColor: "#FFFFFF"
    rounded: "{rounded.control}"
    height: "34px"
    padding: "0 16px"
  button-secondary:
    backgroundColor: "{colors.well}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    height: "34px"
    border: "inset 1px rule"
  sidebar-section:
    tile: "24px square, section colour, white icon"
    height: "36px"
    rounded: "8px"
  recipe-card:
    photo: "square, {rounded.card}, shadow-card, lifts 3px on hover"
    chip: "label colour at 13% behind label-coloured text"
  segmented:
    rounded: "{rounded.control}"
    pill: "slides on a spring"
  dialog:
    rounded: "{rounded.dialog}"
    shadow: "shadow-float"
---

# Design System: Recipe Box

## Overview

Recipe Box is a desktop app (Tauri + Svelte in `desktop/`) for a home cook's own recipes, pantry, shopping and meal plan. It should feel like a well-made Mac app running on Windows: quiet warm surfaces, one confident action colour, soft depth only where things float, and small, physical motion. It must not look like a generic web dashboard or "AI-made" template.

The classic egui window in `app/` still works but is frozen; nothing new is designed for it.

## Colors

### Accent
Teal (`#1F6F66`) is the only colour that means "you can press this": primary buttons, the selected sidebar row and Settings tab, links, focus rings and checkboxes. In dark mode, teal text lifts to `#5FB8AC`.

### Section tiles
Each section owns a bright tile colour (Recipes paprika, Browser blue, Groceries green, Pantry amber, Foods green-olive (#6A9A1F, the same in dark), Meals violet, Menus pink). Tiles appear as the small rounded square behind the sidebar icon, as the big tile heading an empty page, and as that section's own marks: grocery ticks are green, pantry jars are amber. Tile colours are never used for generic buttons.

### Label colours
Ten spice colours (saffron, paprika, sage, indigo, cinnamon, sumac, plum, pepper, ocean, olive) are assigned to top-level categories and follow a recipe everywhere: the category chip on its card, the swatch in the sidebar, the bar on a meal in the calendar, the dot beside a grocery item. In dark mode, label text is lifted toward white (`--label-lift: 45%`) to stay readable.

### Neutrals
Warm paper, not grey: page `#FBFAF7`, cards white, wells `#F3F0EB`, sidebar `#F1EDE6`. Rules are translucent warm brown (`rgba(40,30,20,.09)`). Three ink levels; `ink-3` still meets 4.5:1 on every surface. Dark mode is a warm charcoal (`#22201E` page), never pure black.

### State
Heart red for favourites and destructive actions, star gold for ratings, green for "done/passed", amber for "check this" (import warnings, use-soon). Macros use blue protein, amber carbs, paprika fat.

### Named Rules
- **One pressable colour.** If it isn't teal (or a section's own control), it isn't a button.
- **Colour follows the recipe.** A recipe's label colour is the same on every screen.

## Typography

Segoe UI Variable throughout: Display optical size for headings and card titles, Text for everything else. Barlow Condensed SemiBold, upper-case with a little tracking, is kept for small labels only: category chips, section captions (`.caps`), step numbers. Numbers that line up (counts, times, amounts) use tabular figures (`.num`).

### Hierarchy
- Page title: 26–30px Display Bold, −0.02em.
- Section heading: 21px Display Bold.
- Card title: 15px Display SemiBold, clamped to two lines.
- Body: 14.5px Text. Fine print and hints: 12.5–13px in `ink-2`.

## Layout

A light sidebar (244px) on the left: the seven section tiles at the top, then Library views, pinned recipes and the category tree, with Settings at the foot. The page scrolls on its own to the right of it. Content pages cap their reading width (760–860px) and centre; grids fill the width with 172px-minimum cards. Below 900px wide, secondary columns drop away instead of squeezing.

On Windows 11 the window has a Mica backdrop. The sidebar is 62% opaque so Mica shows through it; the page itself stays solid. With "reduce transparency" on, or on older Windows, everything stays opaque.

## Elevation & Depth

Flat by default. Shadows belong only to things that are lifted or floating: recipe photos (a soft card shadow that deepens when hovered), the URL box on the import page, menus, toasts and dialogs (`shadow-float`). Rows, lists, tables and the sidebar have no shadow; they're separated by hairline rules.

### Named Rules
- **Shadows mean "this floats".** A static panel never gets one.

## Shapes

Generous, consistent rounding: 9px for controls (buttons, inputs, segmented controls, sidebar rows), 14px for cards, photos and tiles, 16px for dialogs, 5px for chips, 3px for swatches. Checkboxes on grocery lists are circles; pantry stock is shown as a little jar that fills and empties.

## Motion

Motion is quick and physical and always has a job: showing where something came from or went.
- A recipe's photo grows from its card into the detail page (view transition).
- The segmented control's pill slides on a spring; grocery ticks pop with a slight overshoot (`--ease-spring`).
- Cards ripple in (22ms stagger, first 15 only) when the shelf changes, never while typing in search.
- Lists slide items in and out (160–220ms); toasts fade.
- With reduced motion, transitions become instant and spinners slow down.

## Components

### Buttons
Primary: teal with white text, 34px tall, 9px radius. Secondary: the well colour with a hairline inset border; hover darkens to the rule colour. Ghost: teal text, no fill. Small: 28px. Every button scales to 0.97 when pressed.

### Sidebar
Section rows show a 24px colour tile with a white icon; the selected Library view or category is filled teal with white text. Categories show their label swatch and recipe count.

### Recipe card (signature)
Square photo (or a painted plate generated from the recipe's seed when there's no photo), the label chip, the title and stars with total time. Favourite and "lines to check" badges sit on the photo in white circles. List mode shows the same facts in one 64px row.

### Segmented control
A Mac-style control for 2–3 choices (Show, Group by, grid/list). Arrow keys move the choice.

### Dialogs and menus
Centred sheet, 16px radius, title, content and a right-aligned action row (Cancel, then the primary). Destructive actions are red and sit at the far left. Context menus open on right-click or the keyboard's menu key.

### Toasts
Bottom-centre pill with an optional single action (Undo, Review). Errors stay until dismissed.

### Fields
Inputs sit in the well colour with a hairline border; on focus they turn card-white with a teal ring.

## Do's and Don'ts

### Do:
- Use teal for anything pressable, and nothing else.
- Keep a recipe's label colour identical everywhere it appears.
- Give floating things shadows and leave everything else flat.
- Keep keyboard access for every action (menu key, arrow keys, Alt+arrows to move meals).
- Check both light and dark mode, and reduced motion/transparency.

### Don't:
- Add gradients, glassy cards or glow effects; Mica in the sidebar is the only translucency.
- Use section tile colours for general buttons.
- Animate anything while the person is typing.
- Add features to the classic egui window.
