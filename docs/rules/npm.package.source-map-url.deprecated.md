---
title: "source-map-url is deprecated — dates, impact, migration"
description: "The maintainer deprecated source-map-url and recommends convert-source-map for working with source map comments."
layout: doc
permalink: "/rules/npm.package.source-map-url.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html"
image: "/assets/og/npm.package.source-map-url.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.source-map-url.deprecated.json"
---

# source-map-url is deprecated

**Deprecated.** The source gives no day. Replacement: convert-source-map. Source: [source-map-url official npm registry metadata](https://registry.npmjs.org/source-map-url).

Check a version:

```bash
offing check pkg:npm/source-map-url
```

The maintainer deprecated source-map-url and recommends convert-source-map for working with source map comments.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/source-map-url` |
| Affected versions | `vers:npm/0.1.0\|0.2.0\|0.3.0\|0.4.0\|0.4.1` |
| Date from the source | The source gives no day |
| Replacement | convert-source-map |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.source-map-url.deprecated` |

## Sources

- [source-map-url official npm registry metadata](https://registry.npmjs.org/source-map-url) (accessed 2026-12-09)
- [source-map-url maintainer deprecation notice](https://github.com/lydell/source-map-url#deprecated) (accessed 2026-12-09)

## Migration

**Constraints**

- Preserve JavaScript and CSS comment forms, inline and external map URLs, insertion position, removal behavior, and malformed-input handling.

**Steps**

1. **Move to convert-source-map.** Replace source-map-url parsing and mutation calls with convert-source-map equivalents and explicit handling for any unsupported comment forms.

**Verification**

- `npm run test --if-present`: Run inline, external, JavaScript, CSS, malformed, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.source-map-url.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "headline": "source-map-url is deprecated — dates, impact, migration",
      "description": "The maintainer deprecated source-map-url and recommends convert-source-map for working with source map comments.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "source-map-url is deprecated",
        "identifier": "pkg:npm/source-map-url"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "source-map-url official npm registry metadata",
          "url": "https://registry.npmjs.org/source-map-url"
        },
        {
          "@type": "CreativeWork",
          "name": "source-map-url maintainer deprecation notice",
          "url": "https://github.com/lydell/source-map-url#deprecated"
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
      "@id": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/source-map-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.1.0|0.2.0|0.3.0|0.4.0|0.4.1. Source: source-map-url official npm registry metadata (https://registry.npmjs.org/source-map-url)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/source-map-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "convert-source-map"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/source-map-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/source-map-url."
          }
        }
      ]
    }
  ]
}
</script>
