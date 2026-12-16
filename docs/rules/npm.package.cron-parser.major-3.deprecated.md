---
title: "cron-parser majors 3–4 are deprecated — dates, impact, migration"
description: "v4 is no longer maintained, upgrade to v5"
layout: doc
permalink: "/rules/npm.package.cron-parser.major-3.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.cron-parser.major-3.deprecated.html"
image: "/assets/og/npm.package.cron-parser.major-3.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.cron-parser.major-3.deprecated.json"
---

# cron-parser majors 3–4 are deprecated

**Deprecated.** The source gives no day. Source: [cron-parser official npm registry metadata](https://registry.npmjs.org/cron-parser).

Check a version:

```bash
offing check pkg:npm/cron-parser
```

v4 is no longer maintained, upgrade to v5

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/cron-parser` |
| Affected versions | `vers:npm/3.0.0\|3.1.0\|3.2.0\|3.3.0\|3.4.0\|3.5.0\|4.0.0\|4.1.0\|4.2.0\|4.2.1\|4.3.0\|4.4.0\|4.5.0\|4.6.0\|4.7.0\|4.7.1\|4.8.0\|4.8.1\|4.9.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.cron-parser.major-3.deprecated` |

## Sources

- [cron-parser official npm registry metadata](https://registry.npmjs.org/cron-parser) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.cron-parser.major-3.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.cron-parser.major-3.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.cron-parser.major-3.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.cron-parser.major-3.deprecated.html",
      "headline": "cron-parser majors 3–4 are deprecated — dates, impact, migration",
      "description": "v4 is no longer maintained, upgrade to v5",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "cron-parser majors 3–4 are deprecated",
        "identifier": "pkg:npm/cron-parser"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "cron-parser official npm registry metadata",
          "url": "https://registry.npmjs.org/cron-parser"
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
      "@id": "https://velella.sh/offing/rules/npm.package.cron-parser.major-3.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.cron-parser.major-3.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/cron-parser?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/3.0.0|3.1.0|3.2.0|3.3.0|3.4.0|3.5.0|4.0.0|4.1.0|4.2.0|4.2.1|4.3.0|4.4.0|4.5.0|4.6.0|4.7.0|4.7.1|4.8.0|4.8.1|4.9.0. Source: cron-parser official npm registry metadata (https://registry.npmjs.org/cron-parser)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/cron-parser?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/cron-parser."
          }
        }
      ]
    }
  ]
}
</script>
