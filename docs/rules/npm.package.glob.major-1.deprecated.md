---
title: "glob majors 1–11 are deprecated — dates, impact, migration"
description: "Old versions of glob are not supported, and contain widely publicized security vulnerabilities, which have been fixed in the current version. Please update."
layout: doc
permalink: "/rules/npm.package.glob.major-1.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.glob.major-1.deprecated.html"
image: "/assets/og/npm.package.glob.major-1.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.glob.major-1.deprecated.json"
---

# glob majors 1–11 are deprecated

**Deprecated.** The source gives no day. Source: [glob official npm registry metadata](https://registry.npmjs.org/glob).

Check a version:

```bash
offing check pkg:npm/glob
```

Old versions of glob are not supported, and contain widely publicized security vulnerabilities, which have been fixed in the current version. Please update. Support for old versions may be purchased (at exorbitant rates) by contacting i@izs.me

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/glob` |
| Affected versions | `vers:npm/1.1.0\|2.0.7\|2.0.8\|2.0.9\|2.1.0\|3.0.0\|3.0.1\|3.1.0\|3.1.1\|3.1.2\|3.1.3\|3.1.4\|3.1.5\|3.1.6\|3.1.7\|3.1.9\|3.1.10\|3.1.11\|3.1.12\|3.1.13\|3.1.14\|3.1.15\|3.1.16\|3.1.17\|3.1.18\|3.1.19\|3.1.20\|3.1.21\|3.2.0\|3.2.1\|3.2.3\|3.2.4\|3.2.5\|3.2.6\|3.2.7\|3.2.8\|3.2.9\|3.2.10\|3.2.11\|4.0.0\|4.0.1\|4.0.2\|4.0.3\|4.0.4\|4.0.5\|4.0.6\|4.1.2-beta\|4.1.2\|4.1.3\|4.1.4\|4.1.5\|4.1.6\|4.2.0\|4.2.1\|4.2.2\|4.3.0\|4.3.1\|4.3.2\|4.3.3\|4.3.4\|4.3.5\|4.4.0\|4.4.2\|4.5.0\|4.5.1\|4.5.2\|4.5.3\|5.0.0\|5.0.1\|5.0.2\|5.0.3\|5.0.4\|5.0.5\|5.0.6\|5.0.7\|5.0.9\|5.0.10\|5.0.11\|5.0.12\|5.0.13\|5.0.14\|5.0.15\|6.0.1\|6.0.2\|6.0.3\|6.0.4\|7.0.0\|7.0.1\|7.0.3\|7.0.4\|7.0.5\|7.0.6\|7.1.0\|7.1.1\|7.1.2\|7.1.3\|7.1.4\|7.1.5\|7.1.6\|7.1.7\|7.2.0\|7.2.2\|7.2.3\|8.0.1\|8.0.2\|8.0.3\|8.1.0\|9.0.0\|9.0.1\|9.0.2\|9.1.0\|9.1.1\|9.1.2\|9.2.0\|9.2.1\|9.3.0\|9.3.1\|9.3.2\|9.3.3\|9.3.4\|9.3.5\|10.0.0\|10.1.0\|10.2.0\|10.2.1\|10.2.2\|10.2.3\|10.2.4\|10.2.5\|10.2.6\|10.2.7\|10.3.0\|10.3.1\|10.3.2\|10.3.3\|10.3.4\|10.3.5\|10.3.6\|10.3.7\|10.3.8\|10.3.9\|10.3.10\|10.3.11\|10.3.12\|10.3.13\|10.3.14\|10.3.15\|10.3.16\|10.4.0\|10.4.1\|10.4.2\|10.4.3\|10.4.4\|10.4.5\|10.5.0\|11.0.0\|11.0.1\|11.0.2\|11.0.3\|11.1.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.glob.major-1.deprecated` |

## Sources

- [glob official npm registry metadata](https://registry.npmjs.org/glob) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.glob.major-1.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.glob.major-1.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.glob.major-1.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.glob.major-1.deprecated.html",
      "headline": "glob majors 1–11 are deprecated — dates, impact, migration",
      "description": "Old versions of glob are not supported, and contain widely publicized security vulnerabilities, which have been fixed in the current version. Please update.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "glob majors 1–11 are deprecated",
        "identifier": "pkg:npm/glob"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "glob official npm registry metadata",
          "url": "https://registry.npmjs.org/glob"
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
      "@id": "https://velella.sh/offing/rules/npm.package.glob.major-1.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.glob.major-1.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/glob?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/1.1.0|2.0.7|2.0.8|2.0.9|2.1.0|3.0.0|3.0.1|3.1.0|3.1.1|3.1.2|3.1.3|3.1.4|3.1.5|3.1.6|3.1.7|3.1.9|3.1.10|3.1.11|3.1.12|3.1.13|3.1.14|3.1.15|3.1.16|3.1.17|3.1.18|3.1.19|3.1.20|3.1.21|3.2.0|3.2.1|3.2.3|3.2.4|3.2.5|3.2.6|3.2.7|3.2.8|3.2.9|3.2.10|3.2.11|4.0.0|4.0.1|4.0.2|4.0.3|4.0.4|4.0.5|4.0.6|4.1.2-beta|4.1.2|4.1.3|4.1.4|4.1.5|4.1.6|4.2.0|4.2.1|4.2.2|4.3.0|4.3.1|4.3.2|4.3.3|4.3.4|4.3.5|4.4.0|4.4.2|4.5.0|4.5.1|4.5.2|4.5.3|5.0.0|5.0.1|5.0.2|5.0.3|5.0.4|5.0.5|5.0.6|5.0.7|5.0.9|5.0.10|5.0.11|5.0.12|5.0.13|5.0.14|5.0.15|6.0.1|6.0.2|6.0.3|6.0.4|7.0.0|7.0.1|7.0.3|7.0.4|7.0.5|7.0.6|7.1.0|7.1.1|7.1.2|7.1.3|7.1.4|7.1.5|7.1.6|7.1.7|7.2.0|7.2.2|7.2.3|8.0.1|8.0.2|8.0.3|8.1.0|9.0.0|9.0.1|9.0.2|9.1.0|9.1.1|9.1.2|9.2.0|9.2.1|9.3.0|9.3.1|9.3.2|9.3.3|9.3.4|9.3.5|10.0.0|10.1.0|10.2.0|10.2.1|10.2.2|10.2.3|10.2.4|10.2.5|10.2.6|10.2.7|10.3.0|10.3.1|10.3.2|10.3.3|10.3.4|10.3.5|10.3.6|10.3.7|10.3.8|10.3.9|10.3.10|10.3.11|10.3.12|10.3.13|10.3.14|10.3.15|10.3.16|10.4.0|10.4.1|10.4.2|10.4.3|10.4.4|10.4.5|10.5.0|11.0.0|11.0.1|11.0.2|11.0.3|11.1.0. Source: glob official npm registry metadata (https://registry.npmjs.org/glob)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/glob?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/glob."
          }
        }
      ]
    }
  ]
}
</script>
