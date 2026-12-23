---
title: Organization dashboard
description: End-of-life deadlines across every repository.
layout: list
list:
  collection: repositories
  columns:
    - { field: repository, label: Repository }
    - { field: status, label: Status, kind: status }
    - { field: findings, label: Findings, kind: number }
    - { field: noData, label: No data, kind: number }
    - { field: nearestDeadline, label: Nearest deadline, kind: date }
    - { field: due3, label: Due in 3 months, kind: number }
    - { field: due6, label: Due in 3 to 6 months, kind: number }
    - { field: due12, label: Due in 6 to 12 months, kind: number }
stats: []
---

::stat-strip

<!-- org-dashboard-evidence --> Download the [dashboard data](dashboard.json) and the [fleet forecast](forecast.json).

## Progress

<!-- org-dashboard-progress -->

## Forecast

::record-table{from=forecast caption="Findings reaching a deadline, by window" columns='[{"field":"months","label":"Window end (months)","kind":"number"},{"field":"findings","label":"Findings","kind":"number"},{"field":"repositories","label":"Repositories","kind":"number"}]'}

<!-- org-dashboard-chart -->

## Deadlines

::record-table{from=deadlines caption="All recorded deadlines" columns='[{"field":"deadline","label":"Deadline","kind":"date"},{"field":"findings","label":"Findings","kind":"number"},{"field":"repositories","label":"Repositories","kind":"number"}]'}
