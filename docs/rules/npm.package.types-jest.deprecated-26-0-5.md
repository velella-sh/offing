---
title: "@types/jest 26.0.5 is deprecated — dates, impact, migration"
description: "npm marks 26.0.5 deprecated because its mock type inference was broken. The change was reverted in 26.0.6."
layout: doc
permalink: "/rules/npm.package.types-jest.deprecated-26-0-5.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.types-jest.deprecated-26-0-5.html"
image: "/assets/og/npm.package.types-jest.deprecated-26-0-5.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.types-jest.deprecated-26-0-5.json"
---

# @types/jest 26.0.5 is deprecated

**Deprecated.** The source gives no day. Replacement: Use @types/jest 26.0.6 for the revert.. Source: [npm registry: @types/jest@26.0.5](https://registry.npmjs.org/@types%2Fjest/26.0.5).

Check a version:

```bash
offing check pkg:npm/%40types/jest
```

npm marks 26.0.5 deprecated because its mock type inference was broken. The change was reverted in 26.0.6.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40types/jest` |
| Affected versions | `vers:npm/26.0.5` |
| Date from the source | The source gives no day |
| Replacement | Use @types/jest 26.0.6 for the revert. |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.types-jest.deprecated-26-0-5` |

## Sources

- [npm registry: @types/jest@26.0.5](https://registry.npmjs.org/@types%2Fjest/26.0.5) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.types-jest.deprecated-26-0-5`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.types-jest.deprecated-26-0-5.html",
      "url": "https://velella.sh/offing/rules/npm.package.types-jest.deprecated-26-0-5.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.types-jest.deprecated-26-0-5.html",
      "headline": "@types/jest 26.0.5 is deprecated — dates, impact, migration",
      "description": "npm marks 26.0.5 deprecated because its mock type inference was broken. The change was reverted in 26.0.6.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "@types/jest 26.0.5 is deprecated",
        "identifier": "pkg:npm/%40types/jest"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "npm registry: @types/jest@26.0.5",
          "url": "https://registry.npmjs.org/@types%2Fjest/26.0.5"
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
      "@id": "https://velella.sh/offing/rules/npm.package.types-jest.deprecated-26-0-5.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.types-jest.deprecated-26-0-5.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40types/jest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/26.0.5. Source: npm registry: @types/jest@26.0.5 (https://registry.npmjs.org/@types%2Fjest/26.0.5)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40types/jest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use @types/jest 26.0.6 for the revert."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40types/jest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40types/jest."
          }
        }
      ]
    }
  ]
}
</script>
