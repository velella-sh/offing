---
title: "node-abort-controller is deprecated — dates, impact, migration"
description: "This package is no longer needed on supported Node.js versions. Node.js 16+ includes AbortController and AbortSignal as built-in globals. All Node.js versions requiring this polyfill are end-of-life."
layout: doc
permalink: "/rules/npm.package.node-abort-controller.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.node-abort-controller.deprecated.html"
image: "/assets/og/npm.package.node-abort-controller.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.node-abort-controller.deprecated.json"
---

# node-abort-controller is deprecated

**Deprecated.** The source gives no day. Source: [node-abort-controller official npm registry metadata](https://registry.npmjs.org/node-abort-controller).

Check a version:

```bash
offing check pkg:npm/node-abort-controller
```

This package is no longer needed on supported Node.js versions. Node.js 16+ includes AbortController and AbortSignal as built-in globals. All Node.js versions requiring this polyfill are end-of-life. Use the built-in globals instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/node-abort-controller` |
| Affected versions | `vers:npm/1.0.0\|1.0.1\|1.0.2\|1.0.3\|1.0.4\|1.1.0\|1.2.0\|1.2.1\|2.0.0\|3.0.0\|3.0.1\|3.1.0\|3.1.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.node-abort-controller.deprecated` |

## Sources

- [node-abort-controller official npm registry metadata](https://registry.npmjs.org/node-abort-controller) (accessed 2026-12-19)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.node-abort-controller.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.node-abort-controller.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.node-abort-controller.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.node-abort-controller.deprecated.html",
      "headline": "node-abort-controller is deprecated — dates, impact, migration",
      "description": "This package is no longer needed on supported Node.js versions. Node.js 16+ includes AbortController and AbortSignal as built-in globals. All Node.js versions requiring this polyfill are end-of-life.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "node-abort-controller is deprecated",
        "identifier": "pkg:npm/node-abort-controller"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "node-abort-controller official npm registry metadata",
          "url": "https://registry.npmjs.org/node-abort-controller"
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
      "@id": "https://velella.sh/offing/rules/npm.package.node-abort-controller.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.node-abort-controller.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/node-abort-controller?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/1.0.0|1.0.1|1.0.2|1.0.3|1.0.4|1.1.0|1.2.0|1.2.1|2.0.0|3.0.0|3.0.1|3.1.0|3.1.1. Source: node-abort-controller official npm registry metadata (https://registry.npmjs.org/node-abort-controller)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/node-abort-controller?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/node-abort-controller."
          }
        }
      ]
    }
  ]
}
</script>
