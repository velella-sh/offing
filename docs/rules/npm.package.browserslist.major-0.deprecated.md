---
title: "browserslist majors 0–2 are deprecated — dates, impact, migration"
description: "Browserslist 2 could fail on reading Browserslist >3.0 config used in other tools."
layout: doc
permalink: "/rules/npm.package.browserslist.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.browserslist.major-0.deprecated.html"
image: "/assets/og/npm.package.browserslist.major-0.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.browserslist.major-0.deprecated.json"
---

# browserslist majors 0–2 are deprecated

**Deprecated.** The source gives no day. Source: [browserslist official npm registry metadata](https://registry.npmjs.org/browserslist).

Check a version:

```bash
offing check pkg:npm/browserslist
```

Browserslist 2 could fail on reading Browserslist &gt;3.0 config used in other tools.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/browserslist` |
| Affected versions | `vers:npm/0.1.0\|0.1.1\|0.1.2\|0.1.3\|0.2.0\|0.3.0\|0.3.1\|0.3.2\|0.3.3\|0.4.0\|0.5.0\|1.0.0\|1.0.1\|1.1.0\|1.1.1\|1.1.2\|1.1.3\|1.2.0\|1.3.0\|1.3.1\|1.3.2\|1.3.3\|1.3.4\|1.3.5\|1.3.6\|1.4.0\|1.5.0\|1.5.1\|1.5.2\|1.6.0\|1.7.0\|1.7.1\|1.7.2\|1.7.3\|1.7.4\|1.7.5\|1.7.6\|1.7.7\|2.0.0\|2.1.0\|2.1.1\|2.1.2\|2.1.3\|2.1.4\|2.1.5\|2.2.0\|2.2.1\|2.2.2\|2.3.0\|2.3.1\|2.3.2\|2.3.3\|2.4.0\|2.5.0\|2.5.1\|2.6.0\|2.6.1\|2.7.0\|2.8.0\|2.9.0\|2.9.1\|2.10.0\|2.10.1\|2.10.2\|2.11.0\|2.11.1\|2.11.2\|2.11.3` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.browserslist.major-0.deprecated` |

## Sources

- [browserslist official npm registry metadata](https://registry.npmjs.org/browserslist) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.browserslist.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.browserslist.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.browserslist.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.browserslist.major-0.deprecated.html",
      "headline": "browserslist majors 0–2 are deprecated — dates, impact, migration",
      "description": "Browserslist 2 could fail on reading Browserslist >3.0 config used in other tools.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "browserslist majors 0–2 are deprecated",
        "identifier": "pkg:npm/browserslist"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "browserslist official npm registry metadata",
          "url": "https://registry.npmjs.org/browserslist"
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
      "@id": "https://velella.sh/offing/rules/npm.package.browserslist.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.browserslist.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/browserslist?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.1.0|0.1.1|0.1.2|0.1.3|0.2.0|0.3.0|0.3.1|0.3.2|0.3.3|0.4.0|0.5.0|1.0.0|1.0.1|1.1.0|1.1.1|1.1.2|1.1.3|1.2.0|1.3.0|1.3.1|1.3.2|1.3.3|1.3.4|1.3.5|1.3.6|1.4.0|1.5.0|1.5.1|1.5.2|1.6.0|1.7.0|1.7.1|1.7.2|1.7.3|1.7.4|1.7.5|1.7.6|1.7.7|2.0.0|2.1.0|2.1.1|2.1.2|2.1.3|2.1.4|2.1.5|2.2.0|2.2.1|2.2.2|2.3.0|2.3.1|2.3.2|2.3.3|2.4.0|2.5.0|2.5.1|2.6.0|2.6.1|2.7.0|2.8.0|2.9.0|2.9.1|2.10.0|2.10.1|2.10.2|2.11.0|2.11.1|2.11.2|2.11.3. Source: browserslist official npm registry metadata (https://registry.npmjs.org/browserslist)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/browserslist?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/browserslist."
          }
        }
      ]
    }
  ]
}
</script>
