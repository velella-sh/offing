---
title: "cryptiles is deprecated — dates, impact, migration"
description: "npm states that cryptiles moved to @hapi/cryptiles and that the old distribution is no longer maintained."
layout: doc
permalink: "/rules/npm.package.cryptiles.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.cryptiles.deprecated.html"
image: "/assets/og/npm.package.cryptiles.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.cryptiles.deprecated.json"
---

# cryptiles is deprecated

**Deprecated.** The source gives no day. Replacement: @hapi/cryptiles. Source: [cryptiles package deprecation notice](https://www.npmjs.com/package/cryptiles).

Check a version:

```bash
offing check pkg:npm/cryptiles
```

npm states that cryptiles moved to @hapi/cryptiles and that the old distribution is no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/cryptiles` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | @hapi/cryptiles |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.cryptiles.deprecated` |

## Sources

- [cryptiles package deprecation notice](https://www.npmjs.com/package/cryptiles) (accessed 2026-12-06)
- [cryptiles registry metadata](https://registry.npmjs.org/cryptiles/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve random-token entropy, timing-safe comparisons, and cryptographic input and output encodings.

**Steps**

1. **Replace cryptiles.** Move the dependency and imports from cryptiles to @hapi/cryptiles and adapt changed APIs.
2. **Verify cryptographic behavior.** Exercise token generation and comparison paths with their existing encodings and lengths.

**Verification**

- `npm run test --if-present`: Run security-sensitive behavior and repository tests when defined.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.cryptiles.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.cryptiles.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.cryptiles.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.cryptiles.deprecated.html",
      "headline": "cryptiles is deprecated — dates, impact, migration",
      "description": "npm states that cryptiles moved to @hapi/cryptiles and that the old distribution is no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "cryptiles is deprecated",
        "identifier": "pkg:npm/cryptiles"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "cryptiles package deprecation notice",
          "url": "https://www.npmjs.com/package/cryptiles"
        },
        {
          "@type": "CreativeWork",
          "name": "cryptiles registry metadata",
          "url": "https://registry.npmjs.org/cryptiles/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.cryptiles.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.cryptiles.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/cryptiles?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: cryptiles package deprecation notice (https://www.npmjs.com/package/cryptiles)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/cryptiles?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@hapi/cryptiles"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/cryptiles?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/cryptiles."
          }
        }
      ]
    }
  ]
}
</script>
