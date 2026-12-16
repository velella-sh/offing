---
title: "@types/uuid 3.3.27 and 3.3.28 are deprecated — dates, impact, migration"
description: "npm marks these uuid.js declaration releases deprecated. The notice reserves @types/uuid for the uuid package and directs uuid.js users to @types/uuidjs."
layout: doc
permalink: "/rules/npm.package.types-uuid.deprecated-uuidjs-typings.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-uuidjs-typings.html"
image: "/assets/og/npm.package.types-uuid.deprecated-uuidjs-typings.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.types-uuid.deprecated-uuidjs-typings.json"
---

# @types/uuid 3.3.27 and 3.3.28 are deprecated

**Deprecated.** The source gives no day. Replacement: Use @types/uuidjs for the uuid.js package.. Source: [npm registry: @types/uuid@3.3.27](https://registry.npmjs.org/@types%2Fuuid/3.3.27).

Check a version:

```bash
offing check pkg:npm/%40types/uuid
```

npm marks these uuid.js declaration releases deprecated. The notice reserves @types/uuid for the uuid package and directs uuid.js users to @types/uuidjs.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40types/uuid` |
| Affected versions | `vers:npm/3.3.27\|3.3.28` |
| Date from the source | The source gives no day |
| Replacement | Use @types/uuidjs for the uuid.js package. |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.types-uuid.deprecated-uuidjs-typings` |

## Sources

- [npm registry: @types/uuid@3.3.27](https://registry.npmjs.org/@types%2Fuuid/3.3.27) (accessed 2026-12-06)
- [npm registry: @types/uuid@3.3.28](https://registry.npmjs.org/@types%2Fuuid/3.3.28) (accessed 2026-12-06)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [@types/uuid 11.0.0 is a deprecated stub](npm.package.types-uuid.deprecated-stub.html)

### Same ecosystem

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@alwaysmeticulous/cli majors 1 are deprecated](npm.package.alwaysmeticulous.cli.major-1.deprecated.html)
- [@alwaysmeticulous/common majors 1 are deprecated](npm.package.alwaysmeticulous.common.major-1.deprecated.html)
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [Angular 20 long-term support ended on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.types-uuid.deprecated-uuidjs-typings`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-uuidjs-typings.html",
      "url": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-uuidjs-typings.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-uuidjs-typings.html",
      "headline": "@types/uuid 3.3.27 and 3.3.28 are deprecated — dates, impact, migration",
      "description": "npm marks these uuid.js declaration releases deprecated. The notice reserves @types/uuid for the uuid package and directs uuid.js users to @types/uuidjs.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "@types/uuid 3.3.27 and 3.3.28 are deprecated",
        "identifier": "pkg:npm/%40types/uuid"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "npm registry: @types/uuid@3.3.27",
          "url": "https://registry.npmjs.org/@types%2Fuuid/3.3.27"
        },
        {
          "@type": "CreativeWork",
          "name": "npm registry: @types/uuid@3.3.28",
          "url": "https://registry.npmjs.org/@types%2Fuuid/3.3.28"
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
      "@id": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-uuidjs-typings.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.types-uuid.deprecated-uuidjs-typings.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40types/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/3.3.27|3.3.28. Source: npm registry: @types/uuid@3.3.27 (https://registry.npmjs.org/@types%2Fuuid/3.3.27)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40types/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use @types/uuidjs for the uuid.js package."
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
