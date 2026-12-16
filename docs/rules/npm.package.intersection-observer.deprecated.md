---
title: "intersection-observer is deprecated — dates, impact, migration"
description: "The Intersection Observer polyfill is no longer needed and can safely be removed. Intersection Observer has been Baseline since 2019."
layout: doc
permalink: "/rules/npm.package.intersection-observer.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html"
image: "/assets/og/npm.package.intersection-observer.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.intersection-observer.deprecated.json"
---

# intersection-observer is deprecated

**Deprecated.** The source gives no day. Source: [intersection-observer official npm registry metadata](https://registry.npmjs.org/intersection-observer).

Check a version:

```bash
offing check pkg:npm/intersection-observer
```

The Intersection Observer polyfill is no longer needed and can safely be removed. Intersection Observer has been Baseline since 2019.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/intersection-observer` |
| Affected versions | `vers:npm/0.1.0\|0.1.1\|0.2.0\|0.2.1\|0.3.0\|0.3.1\|0.3.2\|0.3.3\|0.3.4\|0.4.0\|0.4.1\|0.4.2\|0.4.3\|0.5.0\|0.5.1\|0.6.0\|0.7.0\|0.8.0\|0.9.0\|0.10.0\|0.11.0\|0.12.0\|0.12.1\|0.12.2` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.intersection-observer.deprecated` |

## Sources

- [intersection-observer official npm registry metadata](https://registry.npmjs.org/intersection-observer) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.intersection-observer.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "headline": "intersection-observer is deprecated — dates, impact, migration",
      "description": "The Intersection Observer polyfill is no longer needed and can safely be removed. Intersection Observer has been Baseline since 2019.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "intersection-observer is deprecated",
        "identifier": "pkg:npm/intersection-observer"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "intersection-observer official npm registry metadata",
          "url": "https://registry.npmjs.org/intersection-observer"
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
      "@id": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/intersection-observer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.1.0|0.1.1|0.2.0|0.2.1|0.3.0|0.3.1|0.3.2|0.3.3|0.3.4|0.4.0|0.4.1|0.4.2|0.4.3|0.5.0|0.5.1|0.6.0|0.7.0|0.8.0|0.9.0|0.10.0|0.11.0|0.12.0|0.12.1|0.12.2. Source: intersection-observer official npm registry metadata (https://registry.npmjs.org/intersection-observer)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/intersection-observer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/intersection-observer."
          }
        }
      ]
    }
  ]
}
</script>
