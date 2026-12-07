---
title: "boom is deprecated — dates, impact, migration"
description: "npm states that boom moved to @hapi/boom and that the old distribution is no longer maintained."
layout: doc
permalink: "/rules/npm.package.boom.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.boom.deprecated.html"
image: "/assets/og/npm.package.boom.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.boom.deprecated.json"
---

# boom is deprecated

**Deprecated.** The source gives no day. Replacement: @hapi/boom. Source: [boom package deprecation notice](https://www.npmjs.com/package/boom).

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
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | @hapi/boom |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.boom.deprecated` |

## Sources

- [boom package deprecation notice](https://www.npmjs.com/package/boom) (accessed 2026-12-06)
- [boom registry metadata](https://registry.npmjs.org/boom/latest) (accessed 2026-12-06)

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
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [@angular/core v20 reaches end of life on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)
- [@angular/platform-browser-dynamic is deprecated](npm.package.angular.platform-browser-dynamic.deprecated.html)
- [antd majors 0 are deprecated](npm.package.antd.major-0.deprecated.html)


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
      "dateModified": "2026-12-06",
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
          "name": "boom package deprecation notice",
          "url": "https://www.npmjs.com/package/boom"
        },
        {
          "@type": "CreativeWork",
          "name": "boom registry metadata",
          "url": "https://registry.npmjs.org/boom/latest"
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
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: boom package deprecation notice (https://www.npmjs.com/package/boom)."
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
