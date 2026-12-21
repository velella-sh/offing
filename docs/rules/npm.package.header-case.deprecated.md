---
title: "header-case is deprecated — dates, impact, migration"
description: "Use `import { trainCase } from change-case`"
layout: doc
permalink: "/rules/npm.package.header-case.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.header-case.deprecated.html"
image: "/assets/og/npm.package.header-case.deprecated.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/npm.package.header-case.deprecated.json"
---

# header-case is deprecated

**Deprecated.** The source gives no day. Replacement: change-case. Source: [header-case official npm registry metadata](https://registry.npmjs.org/header-case).

Check a version:

```bash
offing check pkg:npm/header-case
```

Use `import { trainCase } from change-case`

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/header-case` |
| Affected versions | `vers:npm/3.0.0` |
| Date from the source | The source gives no day |
| Replacement | change-case |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-21 by ebb-gates@33, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-21 (365 days after the last review) |
| Rule ID | `npm.package.header-case.deprecated` |

## Sources

- [header-case official npm registry metadata](https://registry.npmjs.org/header-case) (accessed 2026-12-21)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.header-case.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.header-case.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.header-case.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.header-case.deprecated.html",
      "headline": "header-case is deprecated — dates, impact, migration",
      "description": "Use `import { trainCase } from change-case`",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "header-case is deprecated",
        "identifier": "pkg:npm/header-case"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "header-case official npm registry metadata",
          "url": "https://registry.npmjs.org/header-case"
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
      "@id": "https://velella.sh/offing/rules/npm.package.header-case.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.header-case.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/header-case?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/3.0.0. Source: header-case official npm registry metadata (https://registry.npmjs.org/header-case)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/header-case?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "change-case"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/header-case?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/header-case."
          }
        }
      ]
    }
  ]
}
</script>
