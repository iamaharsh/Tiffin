# Phase 4: Targets, Exercise and Body - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md. This log keeps the alternatives that were considered.

**Date:** 2026-11-17
**Phase:** 04-targets-exercise-and-body
**Areas discussed:** Targets setup and weight, Macros and weekday plans, Exercise logging, Body log and weight chart

---

## Targets setup and weight

| Question | Options | Selected |
|---|---|---|
| Where targets live | New Targets sidebar page / Section in Settings / Combined Goals & Body page | New Targets sidebar page |
| Units for body numbers | One choice on the Targets page / Per-field unit pickers | **Per-field unit pickers** (not the recommended option) |
| Target on weight drift | Offer, don't change / Auto from trend / Never | Offer, don't change |
| Manual calorie target | Yes with floor / Yes no floor / No | Yes, with the same floor |
| Sex options | Male/Female/Other / Male/Female only | Male / Female / Other |
| Weight source | Body log only / Separate profile weight | Body log only |
| Goal rate entry | Presets + custom box / Number only / Goal weight + date | Presets + custom box |

## Macros and weekday plans

| Question | Options | Selected |
|---|---|---|
| Protein | g/kg option / Grams or % only | g/kg option |
| Macros when kcal changes | Follow chosen mode / Always grams / Always % | Follow chosen mode |
| Per-weekday | Named templates + picker / 7-day grid / Calorie offset per day | Named templates + picker |
| Template kcal | Offset from calculated / Fixed number | Offset from calculated |
| Diary bar | Remaining + bars / Numbers only | Remaining + bars |

## Exercise logging

| Question | Options | Selected |
|---|---|---|
| In diary | Own Exercise section / Top button, mixed rows | Own Exercise section after Snacks |
| Activity list | Compendium + recents + custom / Compendium + recents | Compendium + recents + custom |
| Add-back setting | Targets page / Settings | Targets page |
| Override vs duration edit | Override sticks / Duration resets | Override sticks |
| Weight for estimate | Trend weight, frozen / Recompute | Trend weight, frozen |
| Copy with day | Yes / No | Yes |

**Free-text:** "For exercise section build in openGym into the entire tab: https://github.com/DuarteSantos8/openGym.git and integrate it into the app."
Claude reported that openGym is AGPL-3.0 (Tiffin is MIT), that its exercise media is licensed for openGym only, and that it is built on React, Node and Capacitor. The options offered were: a new phase with a native Workouts tab / expand Phase 4 / import openGym's exports / relicense Tiffin as AGPL and port the code. **Selected: a new phase with Tiffin's own Workouts tab.**

## Body log and weight chart

| Question | Options | Selected |
|---|---|---|
| Location | Body page + Diary "Log weight" / On Targets page / Body page only | Body page + Diary "Log weight" |
| Measures | Standard + custom / Standard only / Minimal | Standard + custom |
| Chart and forecast | Ranges + forecast after ~2 wk & 5 weigh-ins / Forecast always | Ranges + gated forecast |
| Implausible value | Ask once / Save silently | Ask once |
| Same-day value | Replaces / Ask | Replaces |
| Tone | Neutral, trend-first / Daily change up front | Neutral, trend-first |

## Claude's Discretion

The floor rule for Other, the drift threshold, the EWMA factor, which Compendium activities to ship, the page layouts, the form of the Log weight control, and display rounding.

## Deferred Ideas

The openGym-style Workouts tab, as a new phase after Phase 4.
