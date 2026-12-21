---
title: "@types/uuid 11.0.0 is a deprecated stub — dates, impact, migration"
description: "npm marks this declaration stub deprecated because uuid provides its own TypeScript declarations."
layout: doc
permalink: "/rules/npm.package.types-uuid.deprecated-stub.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-stub.html"
image: "/assets/og/npm.package.types-uuid.deprecated-stub.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.types-uuid.deprecated-stub.json"
---

# @types/uuid 11.0.0 is a deprecated stub

**Deprecated.** The source gives no day. Replacement: Use the declarations bundled with uuid.. Source: [@types/uuid official npm registry metadata](https://registry.npmjs.org/@types%2fuuid).

Check a version:

```bash
offing check pkg:npm/%40types/uuid
```

npm marks this declaration stub deprecated because uuid provides its own TypeScript declarations.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40types/uuid` |
| Affected versions | `vers:npm/11.0.0` |
| Date from the source | The source gives no day |
| Replacement | Use the declarations bundled with uuid. |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-09 by ebb-gates@6 |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.types-uuid.deprecated-stub` |

## Sources

- [@types/uuid official npm registry metadata](https://registry.npmjs.org/@types%2fuuid) (accessed 2026-12-09)
- [DefinitelyTyped package replacement and first bundled declaration version](https://github.com/DefinitelyTyped/DefinitelyTyped/blob/master/notNeededPackages.json) (accessed 2026-12-09)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [@types/uuid 3.3.27 and 3.3.28 are deprecated](npm.package.types-uuid.deprecated-uuidjs-typings.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.types-uuid.deprecated-stub`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-stub.html",
      "url": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-stub.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-stub.html",
      "headline": "@types/uuid 11.0.0 is a deprecated stub — dates, impact, migration",
      "description": "npm marks this declaration stub deprecated because uuid provides its own TypeScript declarations.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "@types/uuid 11.0.0 is a deprecated stub",
        "identifier": "pkg:npm/%40types/uuid"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@types/uuid official npm registry metadata",
          "url": "https://registry.npmjs.org/@types%2fuuid"
        },
        {
          "@type": "CreativeWork",
          "name": "DefinitelyTyped package replacement and first bundled declaration version",
          "url": "https://github.com/DefinitelyTyped/DefinitelyTyped/blob/master/notNeededPackages.json"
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
      "@id": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-stub.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-stub.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40types/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/11.0.0. Source: @types/uuid official npm registry metadata (https://registry.npmjs.org/@types%2fuuid)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40types/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use the declarations bundled with uuid."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40types/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40types/uuid."
          }
        }
      ]
    }
  ]
}
</script>
