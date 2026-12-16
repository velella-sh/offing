---
title: "boom is deprecated — dates, impact, migration"
description: "npm states that boom moved to @hapi/boom and that the old distribution is no longer maintained."
layout: doc
permalink: "/rules/npm.package.boom.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.boom.deprecated.html"
image: "/assets/og/npm.package.boom.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.boom.deprecated.json"
---

# boom is deprecated

**Deprecated.** The source gives no day. Replacement: @hapi/boom. Source: [boom official npm registry metadata](https://registry.npmjs.org/boom).

Check a version:

```bash
offing check pkg:npm/boom
```

npm states that boom moved to @hapi/boom and that the old distribution is no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/boom` |
| Affected versions | `vers:npm/0.0.1\|0.0.2\|0.1.0\|0.2.0\|0.2.1\|0.3.0\|0.3.1\|0.3.2\|0.3.3\|0.3.4\|0.3.5\|0.3.6\|0.3.7\|0.3.8\|0.4.0\|0.4.1\|0.4.2\|1.0.0\|1.0.1\|1.0.2\|1.1.0\|1.1.1\|1.1.2\|1.2.0\|1.2.1\|2.0.0\|2.1.0\|2.2.0\|2.2.1\|2.2.2\|2.3.0\|2.4.0\|2.4.1\|2.4.2\|2.5.0\|2.5.1\|2.6.0\|2.6.1\|2.7.0\|2.7.1\|2.7.2\|2.8.0\|2.9.0\|2.10.0\|2.10.1\|3.0.0\|3.1.0\|3.1.1\|3.1.2\|3.1.3\|3.2.0\|3.2.1\|3.2.2\|4.0.0\|4.1.0\|4.2.0\|4.3.0\|4.3.1\|5.0.0\|5.1.0\|5.2.0\|5.3.2\|5.3.3\|6.0.0\|7.1.1\|7.2.0\|7.2.1\|7.2.2\|7.3.0` |
| Date from the source | The source gives no day |
| Replacement | @hapi/boom |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.boom.deprecated` |

## Sources

- [boom official npm registry metadata](https://registry.npmjs.org/boom) (accessed 2026-12-09)

## Migration

**Constraints**

- Preserve HTTP status codes, payload shape, headers, and error classification.

**Steps**

1. **Replace boom.** Move the dependency and imports from boom to @hapi/boom and update changed API calls.
2. **Verify HTTP errors.** Compare status codes and serialized error payloads for every affected error path.

**Verification**

- `npm run test --if-present`: Run HTTP error behavior and repository tests when defined.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.boom.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.boom.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.boom.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.boom.deprecated.html",
      "headline": "boom is deprecated — dates, impact, migration",
      "description": "npm states that boom moved to @hapi/boom and that the old distribution is no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "boom is deprecated",
        "identifier": "pkg:npm/boom"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "boom official npm registry metadata",
          "url": "https://registry.npmjs.org/boom"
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
      "@id": "https://velella.sh/offing/rules/npm.package.boom.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.boom.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/boom?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.1|0.0.2|0.1.0|0.2.0|0.2.1|0.3.0|0.3.1|0.3.2|0.3.3|0.3.4|0.3.5|0.3.6|0.3.7|0.3.8|0.4.0|0.4.1|0.4.2|1.0.0|1.0.1|1.0.2|1.1.0|1.1.1|1.1.2|1.2.0|1.2.1|2.0.0|2.1.0|2.2.0|2.2.1|2.2.2|2.3.0|2.4.0|2.4.1|2.4.2|2.5.0|2.5.1|2.6.0|2.6.1|2.7.0|2.7.1|2.7.2|2.8.0|2.9.0|2.10.0|2.10.1|3.0.0|3.1.0|3.1.1|3.1.2|3.1.3|3.2.0|3.2.1|3.2.2|4.0.0|4.1.0|4.2.0|4.3.0|4.3.1|5.0.0|5.1.0|5.2.0|5.3.2|5.3.3|6.0.0|7.1.1|7.2.0|7.2.1|7.2.2|7.3.0. Source: boom official npm registry metadata (https://registry.npmjs.org/boom)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/boom?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@hapi/boom"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/boom?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/boom."
          }
        }
      ]
    }
  ]
}
</script>
