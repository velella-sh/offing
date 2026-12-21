---
title: "electron 30 upstream support ended — dates, impact, migration"
description: "Electron 30 upstream support has ended for this package."
layout: doc
permalink: "/rules/npm.framework.electron.electron.30.support.html"
canonical_url: "https://velella.sh/offing/rules/npm.framework.electron.electron.30.support.html"
image: "/assets/og/npm.framework.electron.electron.30.support.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/npm.framework.electron.electron.30.support.json"
---

# electron 30 upstream support ended

**End of life** as of 2024-10-14. Source: [Electron release schedule](https://releases.electronjs.org/schedule).

Check a version:

```bash
offing check pkg:npm/electron
```

Electron 30 upstream support has ended for this package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/electron` |
| Affected versions | `vers:npm/>=30.0.0\|<31.0.0-0` |
| Date from the source | 2024-10-14 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@28, drafted by the `framework-electron` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `npm.framework.electron.electron.30.support` |

## Sources

- [Electron release schedule](https://releases.electronjs.org/schedule) (accessed 2026-12-20)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [electron 42 upstream support ended](npm.framework.electron.electron.42.support.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.framework.electron.electron.30.support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.framework.electron.electron.30.support.html",
      "url": "https://velella.sh/offing/rules/npm.framework.electron.electron.30.support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.framework.electron.electron.30.support.html",
      "headline": "electron 30 upstream support ended — dates, impact, migration",
      "description": "Electron 30 upstream support has ended for this package.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "electron 30 upstream support ended",
        "identifier": "pkg:npm/electron"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Electron release schedule",
          "url": "https://releases.electronjs.org/schedule"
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
      "@id": "https://velella.sh/offing/rules/npm.framework.electron.electron.30.support.html#faq",
      "url": "https://velella.sh/offing/rules/npm.framework.electron.electron.30.support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/electron?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-10-14. Affected versions: vers:npm/>=30.0.0|\u003c31.0.0-0. Source: Electron release schedule (https://releases.electronjs.org/schedule)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/electron?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/electron."
          }
        }
      ]
    }
  ]
}
</script>
