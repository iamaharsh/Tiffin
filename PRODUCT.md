# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

One Recipe Box design language on every platform (confirmed): Windows, macOS, iOS, iPadOS, Android and a website share one look rather than following each OS's native conventions. The recorded value is `web` because the product draws its own interface (egui today) instead of adopting iOS or Android design language; it does not mean the product is web-only.

## Users

The public (confirmed: a public release, not a personal tool). Home cooks who collect recipes from websites, cook from them at the stove, plan meals and shop for them, and track what they eat. Research into specific audience segments has not been done.

## Product Purpose

A recipe manager that keeps someone's whole recipe library safe, accurate and usable on every device they own. It saves recipes from the web, helps them cook, plans meals and groceries, and calculates nutrition. Success means a recipe imported once comes out right (or clearly flagged), is never lost to an update, reinstall or device change, and is the same on the phone, the desktop and the website.

All four core jobs are equal priorities (confirmed):

1. **Saving recipes from the web:** import, review flagged lines, one-pass cleanup, duplicate merge.
2. **Cooking from a recipe:** step-by-step mode, timers, scaling.
3. **Planning and shopping:** meal plans, grocery lists grouped by store section, pantry with expiry.
4. **Tracking nutrition:** calculated, editable nutrition and export to Cronometer and similar trackers.

## Positioning

An importer that says when it is unsure. Every imported line gets a confidence score, anything below the threshold is flagged for review, and a single cleanup view fixes an import in one pass. Data safety comes alongside it: automatic snapshots with rollback, one-file backup and restore, and protection of favourites and collections through updates and reinstalls.

The product began as an improved rebuild of Paprika Recipe Manager 3. The improvements are the review-first importer, duplicate detection, nutrition, pantry-aware grocery lists, rollback, and health-tracker export.

## Operating Context

- Recipes arrive from recipe websites. Built-in, tested import rules cover 12 sites, and a rules update file can replace a rule when a site changes layout. Recipes can also arrive through an inbox folder (`Documents\Recipe Box Inbox`) and the `--import` command-line flag.
- Cooking happens at the stove, from step-by-step mode with timers.
- Shopping happens in a store, from a grocery list grouped by store section with pantry items removed.
- Nutrition goes to an external tracker. Cronometer and MyFitnessPal have no public recipe-upload API for desktop apps, so the app writes ready-to-import files (per-serving CSV plus ingredient list, or JSON) to `Documents\Recipe Box Tracker Exports`.
- Today's sync runs through a shared folder (OneDrive, Dropbox) with a merge, a snapshot before each sync, and a periodic interval with retry back-off.

## Capabilities and Constraints

**Built today** (Windows desktop, Rust + egui/eframe, `app/`): recipes, review and cleanup, groceries, meal plans, pantry, My Foods, photos, settings; importer with confidence flags and site rules; duplicate detection; snapshots (every 600 s of changes and before risky actions, keep 50); one-file backup/restore; folder sync; nutrition from a 77-food table (`app/data/foods.tsv`); tracker export; Cuisines categories. 49 unit tests across the modules.

**Committed but not built:**

- Apps for macOS, iOS, iPadOS and Android, plus a website, with feature parity, so users find the same tools and layout everywhere.
- Sync that ties the apps and the website together.
- A beta channel for releases.
- Pre-release regression testing of timers, step-by-step mode and video playback.

**Undecided:**

- **Product name.** "Recipe Box" is the working name in the code; the public name is not decided. Internal build files (`craft.json`) say "Paprika"; that name is not to be used publicly.
- **Sync backend** for app-to-website sync: hosted service, accounts, or something else. Folder sync does not reach a website.
- **Cross-platform stack.** egui on mobile and web, or another framework.
- **What may ship.** `app/MECHANICS.md` and `mechanics.json` record values read from Paprika 3's decompiled code (method tokens cited). Whether that derived material is acceptable in a public release, and what to replace with original work, has not been reviewed.
- Pricing, licensing and distribution channels.

**Terminology in use:** Inbox, Review, Cleanup, Snapshots, Tracker outbox / Tracker Exports, Pantry, My Foods, Cuisines.

## Brand Commitments

None confirmed. No name, logo or voice is committed yet. The product must not use Paprika's name, branding or assets.

## Evidence on Hand

- `reference/picture-1.png` to `picture-5.png` (also `referenceImages/`): screenshots of Paprika 3 used during the rebuild. These are reference only, not shippable assets.
- `app/shots/`: screenshots of Recipe Box's own screens.
- `app/data/foods.tsv`: the 77-food nutrition table.
- Site import rules with live-verification dates (for example Allrecipes v5, BBC Good Food v4, checked 2026-11-03).
- No users, testimonials, reviews, press, download numbers, benchmarks or pricing exist. Do not fabricate any.

## Product Principles

1. **Never lose a recipe.** Every risky action is preceded by a snapshot, and every library can be backed up, restored and rolled back.
2. **Flag uncertainty instead of hiding it.** Imports show what the app is not confident about, so the user fixes it once instead of discovering it while cooking.
3. **One product everywhere.** The same tools, layout and data on every device and on the website.
4. **Serve the moment of use.** Saving, cooking, shopping and tracking happen in different places; each mode is built for where it happens.
5. **Original work for release.** Anything shipped publicly is Recipe Box's own, not borrowed from the product it was rebuilt from.
