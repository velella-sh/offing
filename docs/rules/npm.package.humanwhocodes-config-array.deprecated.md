---
title: "@humanwhocodes/config-array is deprecated — dates, impact, migration"
description: "npm recommends replacing @humanwhocodes/config-array with @eslint/config-array."
layout: doc
permalink: "/rules/npm.package.humanwhocodes-config-array.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.humanwhocodes-config-array.deprecated.html"
image: "/assets/og/npm.package.humanwhocodes-config-array.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.humanwhocodes-config-array.deprecated.json"
---

# @humanwhocodes/config-array is deprecated

**Deprecated.** The source gives no day. Replacement: @eslint/config-array. Source: [@humanwhocodes/config-array official npm registry metadata](https://registry.npmjs.org/@humanwhocodes%2fconfig-array).

Check a version:

```bash
offing check pkg:npm/%40humanwhocodes/config-array
```

npm recommends replacing @humanwhocodes/config-array with @eslint/config-array.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40humanwhocodes/config-array` |
| Affected versions | `vers:npm/0.1.0\|0.2.0\|0.2.1\|0.2.2\|0.3.0\|0.3.1\|0.3.2\|0.4.0\|0.5.0\|0.6.0\|0.7.0\|0.8.0\|0.9.0\|0.9.1\|0.9.2\|0.9.3\|0.9.5\|0.10.0\|0.10.1\|0.10.2\|0.10.3\|0.10.4\|0.10.5\|0.10.6\|0.10.7\|0.11.0\|0.11.1\|0.11.2\|0.11.3\|0.11.4\|0.11.5\|0.11.6\|0.11.7\|0.11.8\|0.11.9\|0.11.10\|0.11.11\|0.11.12\|0.11.13\|0.11.14\|0.12.1\|0.12.2\|0.12.3\|0.13.0` |
| Date from the source | The source gives no day |
| Replacement | @eslint/config-array |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.humanwhocodes-config-array.deprecated` |

## Sources

- [@humanwhocodes/config-array official npm registry metadata](https://registry.npmjs.org/@humanwhocodes%2fconfig-array) (accessed 2026-12-09)

## Migration

**Constraints**

- Preserve config matching, normalization, naming, ignore handling, cache behavior, and exported API semantics.

**Steps**

1. **Move to the ESLint package.** Replace the dependency and imports with @eslint/config-array, then adapt renamed or changed exports using its maintained API.

**Verification**

- `npm run test --if-present`: Run configuration selection and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.humanwhocodes-config-array.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.humanwhocodes-config-array.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.humanwhocodes-config-array.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.humanwhocodes-config-array.deprecated.html",
      "headline": "@humanwhocodes/config-array is deprecated — dates, impact, migration",
      "description": "npm recommends replacing @humanwhocodes/config-array with @eslint/config-array.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@humanwhocodes/config-array is deprecated",
        "identifier": "pkg:npm/%40humanwhocodes/config-array"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@humanwhocodes/config-array official npm registry metadata",
          "url": "https://registry.npmjs.org/@humanwhocodes%2fconfig-array"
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
      "@id": "https://velella.sh/offing/rules/npm.package.humanwhocodes-config-array.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.humanwhocodes-config-array.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40humanwhocodes/config-array?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.1.0|0.2.0|0.2.1|0.2.2|0.3.0|0.3.1|0.3.2|0.4.0|0.5.0|0.6.0|0.7.0|0.8.0|0.9.0|0.9.1|0.9.2|0.9.3|0.9.5|0.10.0|0.10.1|0.10.2|0.10.3|0.10.4|0.10.5|0.10.6|0.10.7|0.11.0|0.11.1|0.11.2|0.11.3|0.11.4|0.11.5|0.11.6|0.11.7|0.11.8|0.11.9|0.11.10|0.11.11|0.11.12|0.11.13|0.11.14|0.12.1|0.12.2|0.12.3|0.13.0. Source: @humanwhocodes/config-array official npm registry metadata (https://registry.npmjs.org/@humanwhocodes%2fconfig-array)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40humanwhocodes/config-array?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@eslint/config-array"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40humanwhocodes/config-array?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40humanwhocodes/config-array."
          }
        }
      ]
    }
  ]
}
</script>
