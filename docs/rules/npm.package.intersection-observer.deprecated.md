---
title: "intersection-observer is deprecated — dates, impact, migration"
description: "The Intersection Observer polyfill is no longer needed and can safely be removed. Intersection Observer has been Baseline since 2019."
layout: doc
permalink: "/rules/npm.package.intersection-observer.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html"
image: "/assets/og/npm.package.intersection-observer.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.intersection-observer.deprecated.json"
---

# intersection-observer is deprecated

**Deprecated.** The source gives no day. Source: [intersection-observer official npm registry metadata](https://registry.npmjs.org/intersection-observer).

Check a version:

```bash
offing check pkg:npm/intersection-observer
```

The Intersection Observer polyfill is no longer needed and can safely be removed. Intersection Observer has been Baseline since 2019.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/intersection-observer` |
| Affected versions | `vers:npm/0.1.0\|0.1.1\|0.2.0\|0.2.1\|0.3.0\|0.3.1\|0.3.2\|0.3.3\|0.3.4\|0.4.0\|0.4.1\|0.4.2\|0.4.3\|0.5.0\|0.5.1\|0.6.0\|0.7.0\|0.8.0\|0.9.0\|0.10.0\|0.11.0\|0.12.0\|0.12.1\|0.12.2` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.intersection-observer.deprecated` |

## Sources

- [intersection-observer official npm registry metadata](https://registry.npmjs.org/intersection-observer) (accessed 2026-12-19)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.intersection-observer.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "headline": "intersection-observer is deprecated — dates, impact, migration",
      "description": "The Intersection Observer polyfill is no longer needed and can safely be removed. Intersection Observer has been Baseline since 2019.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "intersection-observer is deprecated",
        "identifier": "pkg:npm/intersection-observer"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "intersection-observer official npm registry metadata",
          "url": "https://registry.npmjs.org/intersection-observer"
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
      "@id": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.intersection-observer.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/intersection-observer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.1.0|0.1.1|0.2.0|0.2.1|0.3.0|0.3.1|0.3.2|0.3.3|0.3.4|0.4.0|0.4.1|0.4.2|0.4.3|0.5.0|0.5.1|0.6.0|0.7.0|0.8.0|0.9.0|0.10.0|0.11.0|0.12.0|0.12.1|0.12.2. Source: intersection-observer official npm registry metadata (https://registry.npmjs.org/intersection-observer)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/intersection-observer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/intersection-observer."
          }
        }
      ]
    }
  ]
}
</script>
