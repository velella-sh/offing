---
title: "mimic-fn is deprecated — dates, impact, migration"
description: "Renamed to mimic-function"
layout: doc
permalink: "/rules/npm.package.mimic-fn.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html"
image: "/assets/og/npm.package.mimic-fn.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.mimic-fn.deprecated.json"
---

# mimic-fn is deprecated

**Deprecated.** The source gives no day. Replacement: mimic-function. Source: [mimic-fn on npm](https://www.npmjs.com/package/mimic-fn).

Check a version:

```bash
offing check pkg:npm/mimic-fn
```

Renamed to mimic-function

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/mimic-fn` |
| Affected versions | `vers:npm/5.0.0` |
| Date from the source | The source gives no day |
| Replacement | mimic-function |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.mimic-fn.deprecated` |

## Sources

- [mimic-fn on npm](https://www.npmjs.com/package/mimic-fn) (accessed 2026-12-06)
- [mimic-fn registry metadata](https://registry.npmjs.org/mimic-fn) (accessed 2026-12-06)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [@angular/core v20 reaches end of life on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)
- [@angular/platform-browser-dynamic is deprecated](npm.package.angular.platform-browser-dynamic.deprecated.html)
- [antd majors 0 are deprecated](npm.package.antd.major-0.deprecated.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.mimic-fn.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "headline": "mimic-fn is deprecated — dates, impact, migration",
      "description": "Renamed to mimic-function",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "mimic-fn is deprecated",
        "identifier": "pkg:npm/mimic-fn"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "mimic-fn on npm",
          "url": "https://www.npmjs.com/package/mimic-fn"
        },
        {
          "@type": "CreativeWork",
          "name": "mimic-fn registry metadata",
          "url": "https://registry.npmjs.org/mimic-fn"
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
      "@id": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/mimic-fn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/5.0.0. Source: mimic-fn on npm (https://www.npmjs.com/package/mimic-fn)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/mimic-fn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "mimic-function"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/mimic-fn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/mimic-fn."
          }
        }
      ]
    }
  ]
}
</script>
