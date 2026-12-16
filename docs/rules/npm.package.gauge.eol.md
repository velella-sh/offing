---
title: "gauge is no longer supported — dates, impact, migration"
description: "npm states that the gauge package is no longer supported."
layout: doc
permalink: "/rules/npm.package.gauge.eol.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.gauge.eol.html"
image: "/assets/og/npm.package.gauge.eol.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.gauge.eol.json"
---

# gauge is no longer supported

**End of life.** The source gives no day. Source: [gauge registry deprecation notice](https://www.npmjs.com/package/gauge).

Check a version:

```bash
offing check pkg:npm/gauge
```

npm states that the gauge package is no longer supported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/gauge` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.gauge.eol` |

## Sources

- [gauge registry deprecation notice](https://www.npmjs.com/package/gauge) (accessed 2026-12-06)
- [gauge registry metadata](https://registry.npmjs.org/gauge/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve terminal detection, redraw behavior, themes, templates, progress values, status sections, and non-TTY output.

**Steps**

1. **Replace the terminal gauge.** Select a maintained terminal progress implementation, migrate rendering and update calls, then remove gauge.

**Verification**

- `npm run test --if-present`: Run TTY, non-TTY, redraw, and repository tests.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@alwaysmeticulous/cli majors 1 are deprecated](npm.package.alwaysmeticulous.cli.major-1.deprecated.html)
- [@alwaysmeticulous/common majors 1 are deprecated](npm.package.alwaysmeticulous.common.major-1.deprecated.html)
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [Angular 20 long-term support ended on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.gauge.eol`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.gauge.eol.html",
      "url": "https://velella.sh/offing/rules/npm.package.gauge.eol.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.gauge.eol.html",
      "headline": "gauge is no longer supported — dates, impact, migration",
      "description": "npm states that the gauge package is no longer supported.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "gauge is no longer supported",
        "identifier": "pkg:npm/gauge"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "gauge registry deprecation notice",
          "url": "https://www.npmjs.com/package/gauge"
        },
        {
          "@type": "CreativeWork",
          "name": "gauge registry metadata",
          "url": "https://registry.npmjs.org/gauge/latest"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/npm.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/npm.package.gauge.eol.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.gauge.eol.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/gauge?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:npm/*. Source: gauge registry deprecation notice (https://www.npmjs.com/package/gauge)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/gauge?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/gauge."
          }
        }
      ]
    }
  ]
}
</script>
