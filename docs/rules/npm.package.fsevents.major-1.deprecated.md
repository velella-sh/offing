---
title: "fsevents majors 1 are deprecated — dates, impact, migration"
description: "Upgrade to fsevents v2 to mitigate potential security issues"
layout: doc
permalink: "/rules/npm.package.fsevents.major-1.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.fsevents.major-1.deprecated.html"
image: "/assets/og/npm.package.fsevents.major-1.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.fsevents.major-1.deprecated.json"
---

# fsevents majors 1 are deprecated

**Deprecated.** The source gives no day. Source: [fsevents official npm registry metadata](https://registry.npmjs.org/fsevents).

Check a version:

```bash
offing check pkg:npm/fsevents
```

Upgrade to fsevents v2 to mitigate potential security issues

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/fsevents` |
| Affected versions | `vers:npm/1.0.0\|1.0.1\|1.0.2\|1.0.3\|1.0.4\|1.0.5\|1.0.6\|1.0.7\|1.0.8\|1.0.9\|1.0.10\|1.0.11\|1.0.12\|1.0.14\|1.0.15\|1.0.17\|1.0.18-0\|1.1.0\|1.1.1\|1.1.2\|1.1.3\|1.2.0\|1.2.2\|1.2.3\|1.2.4\|1.2.6\|1.2.7\|1.2.8\|1.2.9\|1.2.10\|1.2.11\|1.2.12\|1.2.13` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.fsevents.major-1.deprecated` |

## Sources

- [fsevents official npm registry metadata](https://registry.npmjs.org/fsevents) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.fsevents.major-1.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.fsevents.major-1.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.fsevents.major-1.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.fsevents.major-1.deprecated.html",
      "headline": "fsevents majors 1 are deprecated — dates, impact, migration",
      "description": "Upgrade to fsevents v2 to mitigate potential security issues",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "fsevents majors 1 are deprecated",
        "identifier": "pkg:npm/fsevents"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "fsevents official npm registry metadata",
          "url": "https://registry.npmjs.org/fsevents"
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
      "@id": "https://velella.sh/offing/rules/npm.package.fsevents.major-1.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.fsevents.major-1.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/fsevents?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/1.0.0|1.0.1|1.0.2|1.0.3|1.0.4|1.0.5|1.0.6|1.0.7|1.0.8|1.0.9|1.0.10|1.0.11|1.0.12|1.0.14|1.0.15|1.0.17|1.0.18-0|1.1.0|1.1.1|1.1.2|1.1.3|1.2.0|1.2.2|1.2.3|1.2.4|1.2.6|1.2.7|1.2.8|1.2.9|1.2.10|1.2.11|1.2.12|1.2.13. Source: fsevents official npm registry metadata (https://registry.npmjs.org/fsevents)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/fsevents?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/fsevents."
          }
        }
      ]
    }
  ]
}
</script>
