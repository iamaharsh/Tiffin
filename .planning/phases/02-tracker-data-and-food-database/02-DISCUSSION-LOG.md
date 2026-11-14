# Phase 2: Tracker Data and Food Database - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-11-14
**Phase:** 02-tracker-data-and-food-database
**Areas discussed:** Where food search lives, Custom food form, Online search & contact, Units & portions

---

## Where food search lives

| Question | Options | Selected |
|----------|---------|----------|
| Where search opens | New Foods page / Inside Settings / You decide | New Foods page |
| Result row | Name, source, kcal + P/C/F / Name and source only / You decide | Name, source, kcal + P/C/F |
| Grouping | One ranked list, tagged / Sections / You decide | One ranked list, tagged |
| Opening a food | See nutrition for an amount / Also copy into a new custom food / You decide | See nutrition for an amount |

## Custom food form

| Question | Options | Selected |
|----------|---------|----------|
| Basis | Per serving, as on the label / Per serving or per 100 g toggle / You decide | Per serving, as on the label |
| Required | Name, serving grams, calories / + P/C/F / You decide | Name, serving grams, calories |
| Fields | The seven we have / Seven + saturated fat / You decide | The seven we have |
| Pieces | Yes, optional piece / No / You decide | Yes, optional piece |

## Online search & contact

| Question | Options | Selected |
|----------|---------|----------|
| OFF contact | Use my git email / A different one / Placeholder | Use my git email |
| Online pick | Cache + save by button / Save automatically / You decide | Cache + save by button |
| Rate limit | Wait and say so / Queue it / You decide | Wait and say so |

**Notes:** The owner chose their git email. A privacy hook refused writing the email into the plan, so D-09 reads the contact from the `TIFFIN_OFF_CONTACT` environment variable, which the owner sets themselves.

## Units & portions

| Question | Options | Selected |
|----------|---------|----------|
| Default unit | Serving if any, else 100 g / Always grams / You decide | Serving if any, else 100 g |
| No density | Hidden / Greyed out with reason / You decide | Hidden |
| Rounding | Follow the units setting / Always show grams too / You decide | Follow the units setting |

**Notes:** There is no global units setting, so Claude decided on a Metric/US switch on the Foods page (D-15).

## Claude's Discretion

Ranking and typo method, restore dialog wording, sync privacy note wording, panel layout, journal snapshot cadence.

## Deferred Ideas

None.
