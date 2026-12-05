---
title: Show signed Ebb estimates in the browser forecast
---

# 0108. Show signed Ebb estimates in the browser forecast

The standalone forecast builds with a pinned Ebb dataset manifest verified with
Ebb's Sigstore signer policy. The signed digest must match the installed Ebb
prediction table. The build directs Ebb to the signed lifecycle bundle from
that same release and projects its eligible estimates and the dated
version ranges that can supersede them. The browser matches declared versions
using Ebb's VERS matcher. This lets it use the released estimate without bundling
Ebb's filesystem loader or making extra requests from the page.

The site reads Go, Ruby and Rust runtime pin files while it has a prediction
table. The standalone page labels estimates with confidence and their range.
Forecast Records v1 time buckets can include a `predictions` array. The list is
omitted for buckets without estimates. Announced event totals keep their
existing meaning. The packaged tool continues to work with its existing signed
registry asset and does not require the separate predictions dataset.
