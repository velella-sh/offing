---
title: Campaign board
description: Recorded migration campaign progress.
layout: list
list:
  collection: repositories
  columns:
    - { field: repository, label: Repository }
    - { field: batch, label: Batch, kind: number }
    - { field: owners, label: Owners }
    - { field: status, label: Status, kind: status }
    - { field: deadline, label: Deadline, kind: date }
stats: [{"value":4,"label":"Repositories"},{"value":1,"label":"Merged"},{"value":2,"label":"Completed"},{"value":1,"label":"Awaiting review"},{"value":1,"label":"Omitted"}]
---

::stat-strip

Projected finish: **2026-11-27 UTC** (estimate). 2 completed batches, 2 remaining. Evidence through [..]. Mean time between recorded batch completions: 2.00 days.

## Owner progress

::record-table{from=owners caption="Repository progress by owner" columns='[{"field":"owner","label":"Owner"},{"field":"total","label":"Repositories","kind":"number"},{"field":"merged","label":"Merged","kind":"number"},{"field":"complete","label":"Completed","kind":"number"},{"field":"awaitingReview","label":"Awaiting review","kind":"number"}]'}

## Batch activity

::timeline{from=activity caption="Recorded batch activity"}

::charts{title="Repository progress" rows='[{"label":"Completed","value":2},{"label":"Awaiting review","value":1},{"label":"Other open","value":1}]'}
