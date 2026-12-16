---
title: "graphql majors 14 are deprecated — dates, impact, migration"
description: "No longer supported; please update to a newer version. Details: https://github.com/graphql/graphql-js#version-support"
layout: doc
permalink: "/rules/npm.package.graphql.major-14.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.graphql.major-14.deprecated.html"
image: "/assets/og/npm.package.graphql.major-14.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.graphql.major-14.deprecated.json"
---

# graphql majors 14 are deprecated

**Deprecated.** The source gives no day. Source: [graphql on npm](https://www.npmjs.com/package/graphql).

Check a version:

```bash
offing check pkg:npm/graphql
```

No longer supported; please update to a newer version. Details: https://github.com/graphql/graphql-js#version-support

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/graphql` |
| Affected versions | `vers:npm/>=14.0.0\|<15.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.graphql.major-14.deprecated` |

## Sources

- [graphql on npm](https://www.npmjs.com/package/graphql) (accessed 2026-12-06)
- [graphql registry metadata](https://registry.npmjs.org/graphql) (accessed 2026-12-06)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [graphql majors 0 are deprecated](npm.package.graphql.major-0.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.graphql.major-14.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.graphql.major-14.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.graphql.major-14.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.graphql.major-14.deprecated.html",
      "headline": "graphql majors 14 are deprecated — dates, impact, migration",
      "description": "No longer supported; please update to a newer version. Details: https://github.com/graphql/graphql-js#version-support",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "graphql majors 14 are deprecated",
        "identifier": "pkg:npm/graphql"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "graphql on npm",
          "url": "https://www.npmjs.com/package/graphql"
        },
        {
          "@type": "CreativeWork",
          "name": "graphql registry metadata",
          "url": "https://registry.npmjs.org/graphql"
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
      "@id": "https://velella.sh/offing/rules/npm.package.graphql.major-14.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.graphql.major-14.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/graphql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/>=14.0.0|\u003c15.0.0-0. Source: graphql on npm (https://www.npmjs.com/package/graphql)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/graphql?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/graphql."
          }
        }
      ]
    }
  ]
}
</script>
