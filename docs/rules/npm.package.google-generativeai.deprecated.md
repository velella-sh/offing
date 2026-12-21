---
title: "@google/generativeai deprecation — dates, impact, migration"
description: "Google Gemini API legacy libraries and migration gives 2025-11-30 as the deprecation date for @google/generativeai."
layout: doc
permalink: "/rules/npm.package.google-generativeai.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.google-generativeai.deprecated.html"
image: "/assets/og/npm.package.google-generativeai.deprecated.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/npm.package.google-generativeai.deprecated.json"
---

# @google/generativeai deprecation

**Deprecated** as of 2025-11-30. Replacement: @google/genai. Source: [Google Gemini API legacy libraries and migration](https://aistudio.google.com/docs/libraries).

Check a version:

```bash
offing check pkg:npm/%40google/generativeai
```

Google Gemini API legacy libraries and migration gives 2025-11-30 as the deprecation date for @google/generativeai.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40google/generativeai` |
| Affected versions | `vers:npm/*` |
| Date from the source | 2025-11-30 |
| Replacement | @google/genai |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-21 by ebb-gates@35, drafted by the `platform-google-genai` importer |
| Review due | 2027-12-21 (365 days after the last review) |
| Rule ID | `npm.package.google-generativeai.deprecated` |

## Sources

- [Google Gemini API legacy libraries and migration](https://aistudio.google.com/docs/libraries) (accessed 2026-12-21)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.google-generativeai.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.google-generativeai.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.google-generativeai.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.google-generativeai.deprecated.html",
      "headline": "@google/generativeai deprecation — dates, impact, migration",
      "description": "Google Gemini API legacy libraries and migration gives 2025-11-30 as the deprecation date for @google/generativeai.",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@google/generativeai deprecation",
        "identifier": "pkg:npm/%40google/generativeai"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Google Gemini API legacy libraries and migration",
          "url": "https://aistudio.google.com/docs/libraries"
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
      "@id": "https://velella.sh/offing/rules/npm.package.google-generativeai.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.google-generativeai.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40google/generativeai?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2025-11-30. Affected versions: vers:npm/*. Source: Google Gemini API legacy libraries and migration (https://aistudio.google.com/docs/libraries)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40google/generativeai?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@google/genai"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40google/generativeai?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40google/generativeai."
          }
        }
      ]
    }
  ]
}
</script>
