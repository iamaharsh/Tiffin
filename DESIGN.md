---
name: Tiffin
description: A home cook's recipe library for Windows with a calm, Mac-like feel. Warm cream and cocoa neutrals, one terracotta for anything pressable, a bright tile for each section, and a spice label colour that follows each recipe everywhere.
colors:
  accent: "#B04630"
  accent-press: "#963A27"
  accent-text: "#A94530"
  accent-text-dark: "#E8806A"
  accent-wash: "#FBE3D8"
  accent-wash-dark: "#4A2A20"
  focus-ring: "#B04630"
  focus-ring-dark: "#E8806A"
  brand: "#C8553D"
  brand-dark: "#FFF6E9"
  leaf: "#6B7A3A"
  leaf-dark: "#9CAE5C"
  olive-text: "#5E6C31"
  olive-text-dark: "#9CAE5C"
  pill: "#FFFCF6"
  pill-dark: "#4A3B2D"
  sidebar: "#F3E9DA"
  sidebar-dark: "#211810"
  page: "#FFF6E9"
  page-dark: "#2B2118"
  card: "#FFFCF6"
  card-dark: "#382B20"
  well: "#F3EDE3"
  well-dark: "#33271D"
  ink: "#2B2118"
  ink-dark: "#FFF6E9"
  ink-2: "#5A4C3F"
  ink-2-dark: "#C9BBA8"
  ink-3: "#6E5E50"
  ink-3-dark: "#A89A87"
  tile-recipes: "#E4572E"
  tile-browser: "#2F7DE1"
  tile-groceries: "#2E9E5B"
  tile-pantry: "#C98500"
  tile-foods: "#6A9A1F"
  tile-diary: "#0F9AB8"
  tile-meals: "#8E5BD9"
  tile-menus: "#D6336C"
  tile-targets: "#4F5FD8"
  tile-body: "#139585"
  label-saffron: "#8A5C00"
  label-paprika: "#B04014"
  label-sage: "#4C7022"
  label-indigo: "#2E4F8A"
  label-cinnamon: "#76482C"
  label-sumac: "#8A2A60"
  label-plum: "#5E3A82"
  label-pepper: "#4A5560"
  label-ocean: "#146896"
  label-olive: "#66620E"
  unlabelled: "#665E58"
  heart: "#C22844"
  heart-dark: "#FF5C74"
  star: "#E09A12"
  star-off: "#DCD6CE"
  ok: "#1F7A45"
  ok-dark: "#5CC98A"
  warn: "#8A5700"
  warn-dark: "#E4A850"
  warn-wash: "#FBEBCB"
  warn-wash-dark: "#4A3716"
  toast-ok: "#9CAE5C"
  toast-act: "#E8806A"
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
    backgroundColor: "{colors.accent}"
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

# Design System: Tiffin

## Overview

Tiffin is a desktop app (Tauri + Svelte in `desktop/`) for a home cook's own recipes, pantry, shopping and meal plan. It should feel like a well-made Mac app running on Windows: quiet warm surfaces, one confident action colour, soft depth only where things float, and small, physical motion. It must not look like a generic web dashboard or "AI-made" template.

## Colors

### Accent
Terracotta is the only colour that means "you can press this": primary buttons, the selected Library row and Settings tab, links, focus rings and checkboxes. The fill is `#B04630` (white text on it measures 5.58:1); terracotta text is `#A94530` on light surfaces and `#E8806A` in dark mode. The keyboard focus ring is a solid 2px outline (`#B04630` light, `#E8806A` dark); the soft halo on fields is the same colour at 25%.

The brand terracotta `#C8553D` is the logo colour only (tins and wordmark; cream in dark mode). It is never used for text, buttons or links. Olive (`#6B7A3A` leaf, `#9CAE5C` in dark, `#5E6C31` for text) is reserved for the leaf in the logo and the "up to date" mark.

Every text pair and the focus ring are checked at WCAG AA by `node desktop/tools/contrast-check.mjs`; run it after any token change.

### Section tiles
Each section owns a bright tile colour (Recipes paprika, Browser blue, Groceries green, Pantry amber, Foods green-olive (#6A9A1F, the same in dark), Diary cyan (#0F9AB8, the same in dark), Meals violet, Menus pink). Tiles appear as the small rounded square behind the sidebar icon, as the big tile heading an empty page, and as that section's own marks: grocery ticks are green, pantry jars are amber. Diary is the tracker pair with Foods; its page title uses the same 35% ink mix as Foods (`color-mix(in srgb, var(--tile-diary), var(--ink) 35%)`). Targets (indigo, #4F5FD8) and Body (teal, #139585) are the tracker pages after the Diary, with the `target` and `trend` icons; both are the same in dark, and white on each clears 3:1 (5.3:1 and 3.7:1). Home (cocoa, #8A5A3B, the same in dark; white on it 5.8:1) heads the sidebar with the `home` icon, its title in `--home-ink`; Reports (slate, #52677A, the same in dark) follows it with the `report` icon and `--reports-ink`. Their page titles use the same 35% ink mix, defined once in app.css as `--targets-ink` and `--body-ink` (`color-mix(in srgb, <tile>, var(--ink) 35%)`); on `--page` they measure 7.5:1 and 5.8:1 in light, 5.6:1 and 6.7:1 in dark. Tile colours are never used for generic buttons.

### Label colours
Ten spice colours (saffron, paprika, sage, indigo, cinnamon, sumac, plum, pepper, ocean, olive) are assigned to top-level categories and follow a recipe everywhere: the category chip on its card, the swatch in the sidebar, the bar on a meal in the calendar, the dot beside a grocery item. In dark mode, label text is lifted toward white (`--label-lift: 45%`) to stay readable.

### Neutrals
Cream and cocoa, not grey: page `#FFF6E9`, cards `#FFFCF6`, wells `#F3EDE3`, sidebar `#F3E9DA`, text cocoa `#2B2118`. Rules are translucent warm brown (`rgba(40,30,20,.09)`). Three ink levels; `ink-3` still meets 4.5:1 on every surface. Dark mode inverts to a cocoa page (`#2B2118`) with cream text (`#FFF6E9`), never pure black. Light or dark follows Windows unless Settings › Appearance picks Light or Dark; the choice is kept on this computer, and the title bar and Mica follow it.

### State
Heart red (`#C22844`) for favourites and destructive actions, star gold for ratings, green for "done/passed", amber for "check this" (import warnings, use-soon). Macros use blue protein, amber carbs, paprika fat.

### Named Rules
- **One pressable colour.** If it isn't terracotta (or a section's own control), it isn't a button.
- **Colour follows the recipe.** A recipe's label colour is the same on every screen.

## Typography

Segoe UI Variable throughout: Display optical size for headings and card titles, Text for everything else. Barlow Condensed SemiBold, upper-case with a little tracking, is kept for small labels only: category chips, section captions (`.caps`), step numbers. Numbers that line up (counts, times, amounts) use tabular figures (`.num`).

### Hierarchy
- Page title: 26–30px Display Bold, −0.02em.
- Section heading: 21px Display Bold.
- Card title: 15px Display SemiBold, clamped to two lines.
- Body: 14.5px Text. Fine print and hints: 12.5–13px in `ink-2`.

## Layout

A cream sidebar (244px) on the left: the seven section tiles at the top, then Library views, pinned recipes and the category tree, with Settings at the foot. The page scrolls on its own to the right of it. Content pages cap their reading width (760–860px) and centre; grids fill the width with 172px-minimum cards. Below 900px wide, secondary columns drop away instead of squeezing.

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

## Brand

The Tiffin lockup (stacked tins, the lowercase wordmark and a leaf) is the owner's concept C Canva export, a keyed raster in `desktop/src/lib/Logo.svelte` (not SVG, never live text). It appears only in Settings › About at 160px, never below 96px; the sidebar has no lockup (owner, UAT 2026-11-17). Clear space around it equals the handle width. The art is terracotta and olive, so in dark mode it sits on a small cream tile instead of recolouring. No stretching, rotating, outlines, shadows or gradients, and no text inside the tins.

## Components

### Buttons
Primary: terracotta with white text, 34px tall, 9px radius. Secondary: the well colour with a hairline inset border; hover darkens to the rule colour. Ghost: terracotta text, no fill. Small: 28px. Every button scales to 0.97 when pressed.

### Sidebar
Section rows show a 24px colour tile with a white icon; the selected Library view or category is filled terracotta with white text. Categories show their label swatch and recipe count.

### Recipe card (signature)
Square photo (or a painted plate generated from the recipe's seed when there's no photo), the label chip, the title and stars with total time. Favourite and "lines to check" badges sit on the photo in white circles. List mode shows the same facts in one 64px row.

### Segmented control
A Mac-style control for 2–4 choices (Show, Group by, grid/list, Sort by). The pill (`--pill`) sits on a `well` track with a `rule-strong` edge. Arrow keys move the choice.

### Dialogs and menus
Centred sheet, 16px radius, title, content and a right-aligned action row (Cancel, then the primary). Destructive actions are red and sit at the far left. Context menus open on right-click or the keyboard's menu key.

### Toasts
Bottom-centre pill with an optional single action (Undo, Review). Errors stay until dismissed.

### Fields
Inputs sit in the well colour with a hairline border; on focus they turn card-coloured with a terracotta ring.

## Do's and Don'ts

### Do:
- Use terracotta for anything pressable, and nothing else.
- Keep a recipe's label colour identical everywhere it appears.
- Give floating things shadows and leave everything else flat.
- Keep keyboard access for every action (menu key, arrow keys, Alt+arrows to move meals).
- Check both light and dark mode, and reduced motion/transparency.

### Don't:
- Add gradients, glassy cards or glow effects; Mica in the sidebar is the only translucency.
- Use section tile colours for general buttons.
- Animate anything while the person is typing.
- Use the brand terracotta (`#C8553D`) for text, buttons or links, or recolour the logo outside the palette.
