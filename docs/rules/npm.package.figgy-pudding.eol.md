---
title: "figgy-pudding is no longer supported — dates, impact, migration"
description: "npm states that the figgy-pudding module is no longer supported."
layout: doc
permalink: "/rules/npm.package.figgy-pudding.eol.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.figgy-pudding.eol.html"
image: "/assets/og/npm.package.figgy-pudding.eol.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.figgy-pudding.eol.json"
---

# figgy-pudding is no longer supported

**End of life.** The source gives no day. Source: [figgy-pudding package deprecation notice](https://www.npmjs.com/package/figgy-pudding).

Check a version:

```bash
offing check pkg:npm/figgy-pudding
```

npm states that the figgy-pudding module is no longer supported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/figgy-pudding` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.figgy-pudding.eol` |

## Sources

- [figgy-pudding package deprecation notice](https://www.npmjs.com/package/figgy-pudding) (accessed 2026-12-06)
- [figgy-pudding registry metadata](https://registry.npmjs.org/figgy-pudding/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve option defaults, validation, inheritance, provider lookup, key enumeration, and sensitive-value handling.

**Steps**

1. **Replace configuration wrappers.** Replace figgy-pudding instances with explicit validated configuration objects or a maintained configuration library, then remove the package.

**Verification**

- `npm run test --if-present`: Run configuration defaults, validation, inheritance, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.figgy-pudding.eol`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.figgy-pudding.eol.html",
      "url": "https://velella.sh/offing/rules/npm.package.figgy-pudding.eol.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.figgy-pudding.eol.html",
      "headline": "figgy-pudding is no longer supported — dates, impact, migration",
      "description": "npm states that the figgy-pudding module is no longer supported.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "figgy-pudding is no longer supported",
        "identifier": "pkg:npm/figgy-pudding"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "figgy-pudding package deprecation notice",
          "url": "https://www.npmjs.com/package/figgy-pudding"
        },
        {
          "@type": "CreativeWork",
          "name": "figgy-pudding registry metadata",
          "url": "https://registry.npmjs.org/figgy-pudding/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.figgy-pudding.eol.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.figgy-pudding.eol.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/figgy-pudding?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:npm/*. Source: figgy-pudding package deprecation notice (https://www.npmjs.com/package/figgy-pudding)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/figgy-pudding?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/figgy-pudding."
          }
        }
      ]
    }
  ]
}
</script>
