---
title: "har-validator is deprecated — dates, impact, migration"
description: "npm states that har-validator is no longer supported."
layout: doc
permalink: "/rules/npm.package.har-validator.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.har-validator.deprecated.html"
image: "/assets/og/npm.package.har-validator.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.har-validator.deprecated.json"
---

# har-validator is deprecated

**Deprecated.** The source gives no day. Source: [har-validator official npm registry metadata](https://registry.npmjs.org/har-validator).

Check a version:

```bash
offing check pkg:npm/har-validator
```

npm states that har-validator is no longer supported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/har-validator` |
| Affected versions | `vers:npm/1.0.0\|1.0.1\|1.0.2\|1.1.0\|1.1.1\|1.1.2\|1.1.3\|1.2.0\|1.3.0\|1.3.1\|1.4.0\|1.5.0\|1.5.1\|1.6.0\|1.6.1\|1.7.0\|1.7.1\|1.8.0\|2.0.0\|2.0.1\|2.0.2\|2.0.3\|2.0.4\|2.0.5\|2.0.6\|2.1.0\|2.1.1\|2.1.2\|2.1.3\|3.0.0\|3.1.0\|3.2.0\|3.3.0\|3.3.1\|3.4.0\|4.0.0\|4.0.1\|4.0.2\|4.0.3\|4.0.4\|4.1.0\|4.1.1\|4.1.2\|4.2.0\|4.2.1\|5.0.0\|5.0.1\|5.0.2\|5.0.3\|5.1.0\|5.1.3\|5.1.4\|5.1.5` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.har-validator.deprecated` |

## Sources

- [har-validator official npm registry metadata](https://registry.npmjs.org/har-validator) (accessed 2026-12-19)

## Migration

**Constraints**

- Preserve the accepted HAR specification version, validation strictness, and error reporting.

**Steps**

1. **Select a maintained HAR validator.** Choose a maintained validator that supports the project's HAR version and required validation semantics.
2. **Replace validation calls.** Translate har-validator calls and handle the replacement's result and error format explicitly.

**Verification**

- `npm run test --if-present`: Run valid and invalid HAR fixtures and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.har-validator.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.har-validator.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.har-validator.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.har-validator.deprecated.html",
      "headline": "har-validator is deprecated — dates, impact, migration",
      "description": "npm states that har-validator is no longer supported.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "har-validator is deprecated",
        "identifier": "pkg:npm/har-validator"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "har-validator official npm registry metadata",
          "url": "https://registry.npmjs.org/har-validator"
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
      "@id": "https://velella.sh/offing/rules/npm.package.har-validator.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.har-validator.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/har-validator?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/1.0.0|1.0.1|1.0.2|1.1.0|1.1.1|1.1.2|1.1.3|1.2.0|1.3.0|1.3.1|1.4.0|1.5.0|1.5.1|1.6.0|1.6.1|1.7.0|1.7.1|1.8.0|2.0.0|2.0.1|2.0.2|2.0.3|2.0.4|2.0.5|2.0.6|2.1.0|2.1.1|2.1.2|2.1.3|3.0.0|3.1.0|3.2.0|3.3.0|3.3.1|3.4.0|4.0.0|4.0.1|4.0.2|4.0.3|4.0.4|4.1.0|4.1.1|4.1.2|4.2.0|4.2.1|5.0.0|5.0.1|5.0.2|5.0.3|5.1.0|5.1.3|5.1.4|5.1.5. Source: har-validator official npm registry metadata (https://registry.npmjs.org/har-validator)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/har-validator?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/har-validator."
          }
        }
      ]
    }
  ]
}
</script>
