---
title: "@humanwhocodes/config-array is deprecated — dates, impact, migration"
description: "npm recommends replacing @humanwhocodes/config-array with @eslint/config-array."
layout: doc
permalink: "/rules/npm.package.humanwhocodes-config-array.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.humanwhocodes-config-array.deprecated.html"
image: "/assets/og/npm.package.humanwhocodes-config-array.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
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
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.humanwhocodes-config-array.deprecated` |

## Sources

- [@humanwhocodes/config-array official npm registry metadata](https://registry.npmjs.org/@humanwhocodes%2fconfig-array) (accessed 2026-12-19)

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

- [@angular/animations 20 upstream LTS ended](npm.framework.angular.angular.animations.20.support.html)
- [@angular/common 20 upstream LTS ended](npm.framework.angular.angular.common.20.support.html)
- [@angular/compiler-cli 20 upstream LTS ended](npm.framework.angular.angular.compiler-cli.20.support.html)
- [@angular/compiler 20 upstream LTS ended](npm.framework.angular.angular.compiler.20.support.html)
- [@angular/elements 20 upstream LTS ended](npm.framework.angular.angular.elements.20.support.html)
- [@angular/forms 20 upstream LTS ended](npm.framework.angular.angular.forms.20.support.html)
- [@angular/language-service 20 upstream LTS ended](npm.framework.angular.angular.language-service.20.support.html)
- [@angular/localize 20 upstream LTS ended](npm.framework.angular.angular.localize.20.support.html)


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
      "dateModified": "2026-12-19",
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
