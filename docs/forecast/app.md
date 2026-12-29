---
title: Browser lifecycle forecast
description: Check a local dependency file or a public GitHub repository for lifecycle deadlines in your browser.
tool:
  module: forecast/tool.ts
  data:
    - forecast/ebb-data-2026.12.04.json
  network: true
  maxBytes: 300000
---

# Browser lifecycle forecast

::tool-island{title="Run a forecast" fallback="Use offing forecast from the command line." href="/forecast/"}
Drop or choose a dependency manifest, lockfile, or GitHub Actions workflow, paste its contents, or open a `#github/owner/repo` link and select **Allow network and run**. Local file and paste runs stay in your browser and request only the signed Ebb lifecycle bundle from this site.
::

See [Browser lifecycle forecast](../forecast-web.md) for supported files, privacy limits, and the `offing.forecast-records.v1` schema.
