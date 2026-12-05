---
title: Reading predicted end-of-life dates
description: Read the estimate, range, and confidence that Ebb provides for a runtime release line.
---

# Reading predicted end-of-life dates

Offing’s local forecast can show a planning estimate for a runtime release line whose maintainer has yet to announce an end date. Read the estimate, its date range, and its confidence together. The terminal timeline labels predictions, the calendar marks them tentative, and the SVG puts them in a dedicated lane. On the [standalone browser forecast](https://velella.sh/offing/forecast-web/app/), selected runtime pin files can show the same estimates as text within each time bucket. Confirmed deadlines come from the lifecycle registry. [Forecast commands](https://velella.sh/offing/forecast/) · [Prediction format](https://velella.sh/offing/spec/predicted-eol/v1/)

## How Ebb estimates dates

- **Policy** applies a published support rule to an expected successor release. Ebb uses a tentative schedule when available or projects successor dates from recent release intervals.
- **Cadence** uses the median observed lifetime of past release lines and spans the shortest and longest observed lifetimes.

Each estimate includes its source URLs and model version. The current example and thresholds below refer to Ebb model `1.0.0` as shipped in Ebb `0.2.1`. [Pinned model methods and backtest](https://github.com/velella-sh/ebb/blob/v0.2.1/docs/predict.md#historical-replay)

## How to read confidence

Run `offing forecast . --min-confidence medium` to keep medium and high estimates,
or `offing forecast . --no-predicted` to hide all estimates. Both commands keep announced deadlines.

| Label | Historical range coverage for the product and method |
| --- | --- |
| High | At least eight scored release lines and a hit rate of at least 90%. |
| Medium | At least four scored release lines and a hit rate of at least 75% when the high threshold is unmet. |
| Low | Fewer scored lines or lower coverage. |

The hit rate counts historical end dates inside the modeled range. Month-only observations count when their month overlaps the range. For example, the Go 1.26 estimate in Ebb `0.2.1` has medium confidence and spans 25 January to 7 March 2027, with 15 February as the point estimate. Plan against the range and follow the vendor’s announcements. [Pinned prediction records](https://github.com/velella-sh/ebb/blob/v0.2.1/registry/tables/predictions.json) · [Go release policy](https://go.dev/doc/devel/release)

## Limits

The historical replay reconstructs what the model could use from official release histories. Those histories can record events differently from what was publicly known at the time. A vendor can change its future schedule or support policy. Offing omits estimates outside the selected horizon and snapshots newer than the forecast reference date. An empty prediction list can reflect limited model coverage, an unmatched declaration, or an announced end date that supersedes the estimate. [Ebb backtest](https://github.com/velella-sh/ebb/blob/v0.2.1/docs/predict.md#historical-replay)
