---
title: "@humanwhocodes/object-schema is deprecated — dates, impact, migration"
description: "npm recommends replacing @humanwhocodes/object-schema with @eslint/object-schema."
layout: doc
permalink: "/rules/npm.package.humanwhocodes-object-schema.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.humanwhocodes-object-schema.deprecated.html"
image: "/assets/og/npm.package.humanwhocodes-object-schema.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.humanwhocodes-object-schema.deprecated.json"
---

# @humanwhocodes/object-schema is deprecated

**Deprecated.** The source gives no day. Replacement: @eslint/object-schema. Source: [humanwhocodes-object-schema registry deprecation notice](https://www.npmjs.com/package/@humanwhocodes/object-schema).

Check a version:

```bash
offing check pkg:npm/%40humanwhocodes/object-schema
```

npm recommends replacing @humanwhocodes/object-schema with @eslint/object-schema.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40humanwhocodes/object-schema` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | @eslint/object-schema |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.humanwhocodes-object-schema.deprecated` |

## Sources

- [humanwhocodes-object-schema registry deprecation notice](https://www.npmjs.com/package/@humanwhocodes/object-schema) (accessed 2026-12-06)
- [@humanwhocodes/object-schema registry metadata](https://registry.npmjs.org/@humanwhocodes%2Fobject-schema/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve validation, merge strategies, required keys, defaults, error behavior, and exported API semantics.

**Steps**

1. **Move to the ESLint package.** Replace the dependency and imports with @eslint/object-schema, then adapt renamed or changed exports using its maintained API.

**Verification**

- `npm run test --if-present`: Run schema validation, merge, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.humanwhocodes-object-schema.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.humanwhocodes-object-schema.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.humanwhocodes-object-schema.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.humanwhocodes-object-schema.deprecated.html",
      "headline": "@humanwhocodes/object-schema is deprecated — dates, impact, migration",
      "description": "npm recommends replacing @humanwhocodes/object-schema with @eslint/object-schema.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@humanwhocodes/object-schema is deprecated",
        "identifier": "pkg:npm/%40humanwhocodes/object-schema"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "humanwhocodes-object-schema registry deprecation notice",
          "url": "https://www.npmjs.com/package/@humanwhocodes/object-schema"
        },
        {
          "@type": "CreativeWork",
          "name": "@humanwhocodes/object-schema registry metadata",
          "url": "https://registry.npmjs.org/@humanwhocodes%2Fobject-schema/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.humanwhocodes-object-schema.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.humanwhocodes-object-schema.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40humanwhocodes/object-schema?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: humanwhocodes-object-schema registry deprecation notice (https://www.npmjs.com/package/@humanwhocodes/object-schema)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40humanwhocodes/object-schema?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@eslint/object-schema"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40humanwhocodes/object-schema?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40humanwhocodes/object-schema."
          }
        }
      ]
    }
  ]
}
</script>
