---
title: "sourcemap-codec is deprecated — dates, impact, migration"
description: "npm recommends replacing sourcemap-codec with @jridgewell/sourcemap-codec."
layout: doc
permalink: "/rules/npm.package.sourcemap-codec.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.sourcemap-codec.deprecated.html"
image: "/assets/og/npm.package.sourcemap-codec.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.sourcemap-codec.deprecated.json"
---

# sourcemap-codec is deprecated

**Deprecated.** The source gives no day. Replacement: @jridgewell/sourcemap-codec. Source: [sourcemap-codec registry deprecation notice](https://www.npmjs.com/package/sourcemap-codec).

Check a version:

```bash
offing check pkg:npm/sourcemap-codec
```

npm recommends replacing sourcemap-codec with @jridgewell/sourcemap-codec.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/sourcemap-codec` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | @jridgewell/sourcemap-codec |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.sourcemap-codec.deprecated` |

## Sources

- [sourcemap-codec registry deprecation notice](https://www.npmjs.com/package/sourcemap-codec) (accessed 2026-12-06)
- [sourcemap-codec registry metadata](https://registry.npmjs.org/sourcemap-codec/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve decoded segment ordering, generated and original positions, names, empty lines, and encoded source-map output.

**Steps**

1. **Move to the maintained codec.** Replace the dependency and imports with @jridgewell/sourcemap-codec and adapt any changed exports.

**Verification**

- `npm run test --if-present`: Run source-map round-trip and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.sourcemap-codec.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.sourcemap-codec.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.sourcemap-codec.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.sourcemap-codec.deprecated.html",
      "headline": "sourcemap-codec is deprecated — dates, impact, migration",
      "description": "npm recommends replacing sourcemap-codec with @jridgewell/sourcemap-codec.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "sourcemap-codec is deprecated",
        "identifier": "pkg:npm/sourcemap-codec"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "sourcemap-codec registry deprecation notice",
          "url": "https://www.npmjs.com/package/sourcemap-codec"
        },
        {
          "@type": "CreativeWork",
          "name": "sourcemap-codec registry metadata",
          "url": "https://registry.npmjs.org/sourcemap-codec/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.sourcemap-codec.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.sourcemap-codec.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/sourcemap-codec?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: sourcemap-codec registry deprecation notice (https://www.npmjs.com/package/sourcemap-codec)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/sourcemap-codec?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@jridgewell/sourcemap-codec"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/sourcemap-codec?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/sourcemap-codec."
          }
        }
      ]
    }
  ]
}
</script>
