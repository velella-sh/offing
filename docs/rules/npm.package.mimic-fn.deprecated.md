---
title: "mimic-fn is deprecated — dates, impact, migration"
description: "Renamed to mimic-function"
layout: doc
permalink: "/rules/npm.package.mimic-fn.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html"
image: "/assets/og/npm.package.mimic-fn.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.mimic-fn.deprecated.json"
---

# mimic-fn is deprecated

**Deprecated.** The source gives no day. Replacement: mimic-function. Source: [mimic-fn official npm registry metadata](https://registry.npmjs.org/mimic-fn).

Check a version:

```bash
offing check pkg:npm/mimic-fn
```

Renamed to mimic-function

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/mimic-fn` |
| Affected versions | `vers:npm/5.0.0` |
| Date from the source | The source gives no day |
| Replacement | mimic-function |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.mimic-fn.deprecated` |

## Sources

- [mimic-fn official npm registry metadata](https://registry.npmjs.org/mimic-fn) (accessed 2026-12-19)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.mimic-fn.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "headline": "mimic-fn is deprecated — dates, impact, migration",
      "description": "Renamed to mimic-function",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "mimic-fn is deprecated",
        "identifier": "pkg:npm/mimic-fn"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "mimic-fn official npm registry metadata",
          "url": "https://registry.npmjs.org/mimic-fn"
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
      "@id": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.mimic-fn.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/mimic-fn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/5.0.0. Source: mimic-fn official npm registry metadata (https://registry.npmjs.org/mimic-fn)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/mimic-fn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "mimic-function"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/mimic-fn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/mimic-fn."
          }
        }
      ]
    }
  ]
}
</script>
