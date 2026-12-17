---
title: "Is Angular end of life? — versions, dates, sources"
description: "Angular has releases that are out of support. Angular 20 long-term support ended on 2026-11-28."
permalink: "/eol/npm-angular-core.html"
canonical_url: "https://velella.sh/offing/eol/npm-angular-core.html"
---

# Is Angular end of life?

**Angular has releases that are out of support.** Angular 20 long-term support ended on 2026-11-28. This page lists 5 reviewed lifecycle rules for `pkg:npm/%40angular/core`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:npm/%40angular/core
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Angular 20 long-term support ended on 2026-11-28](../rules/npm.package.angular.core.v20.scheduled-end-of-life.html) | End of support | 2026-11-28 | `vers:npm/>=20.0.0-0\|<21.0.0-0` | [Angular v21 release policy and historical Angular v20 schedule](https://v21.angular.dev/reference/releases), [Angular release policy and current support status](https://raw.githubusercontent.com/angular/angular/main/adev/src/content/reference/releases.md), [Angular Update Guide](https://angular.dev/update-guide), [Angular supported Node.js versions](https://angular.dev/reference/versions) |
| [@angular/core v19 is no longer supported](../rules/npm.package.angular.core.v19.end-of-support.html) | End of support | 2026-05-19 | `vers:npm/>=19.0.0-0\|<20.0.0-0` | [Angular release schedule for v19](https://github.com/angular/angular/blob/8a7f955f0fd7484cfc23e6e3fe91453973908f1f/adev/src/content/reference/releases.md), [Angular Update Guide](https://angular.dev/update-guide), [Angular supported Node.js versions](https://angular.dev/reference/versions) |
| [@angular/core v18 and older are no longer supported](../rules/npm.package.angular.core.v18-and-older.end-of-support.html) | End of support | 2025-11-21 | `vers:npm/<19.0.0-0` | [Angular release schedule for v18](https://github.com/angular/angular/blob/26fed34e0e340166b70702d6177ad639bbfa94aa/adev/src/content/reference/releases.md), [Angular Update Guide](https://angular.dev/update-guide), [Angular supported Node.js versions](https://angular.dev/reference/versions) |
| [@angular/core v22 reaches end of life on 2028-06-30](../rules/npm.package.angular.core.v22.scheduled-end-of-life.html) | Scheduled end of life | 2028-06-30 | `vers:npm/>=22.0.0-0\|<23.0.0-0` | [Angular release and support schedule](https://angular.dev/reference/releases), [Angular Update Guide](https://angular.dev/update-guide) |
| [@angular/core v21 reaches end of life on 2027-06-30](../rules/npm.package.angular.core.v21.scheduled-end-of-life.html) | Scheduled end of life | 2027-06-30 | `vers:npm/>=21.0.0-0\|<22.0.0-0` | [Angular release and support schedule](https://angular.dev/reference/releases), [Angular Update Guide](https://angular.dev/update-guide), [Angular supported Node.js versions](https://angular.dev/reference/versions) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/npm-angular-core.html#faq",
  "url": "https://velella.sh/offing/eol/npm-angular-core.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Angular end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Angular has releases that are out of support. Angular 20 long-term support ended on 2026-11-28. This page lists 5 reviewed lifecycle rules for pkg:npm/%40angular/core, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Angular?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:npm/%40angular/core."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Angular dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
