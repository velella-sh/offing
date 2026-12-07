---
title: "@apollo/server majors 4 are deprecated — dates, impact, migration"
description: "Apollo Server v4 is end-of-life since January 26, 2026. As long as you are already using a non-EOL version of Node.js, upgrading to v5 should take only a few minutes."
layout: doc
permalink: "/rules/npm.package.apollo.server.major-4.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.apollo.server.major-4.deprecated.html"
image: "/assets/og/npm.package.apollo.server.major-4.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.apollo.server.major-4.deprecated.json"
---

# @apollo/server majors 4 are deprecated

**Deprecated.** The source gives no day. Source: [@apollo/server on npm](https://www.npmjs.com/package/@apollo/server).

Check a version:

```bash
offing check pkg:npm/%40apollo/server
```

Apollo Server v4 is end-of-life since January 26, 2026. As long as you are already using a non-EOL version of Node.js, upgrading to v5 should take only a few minutes. See https://www.apollographql.com/docs/apollo-server/previous-versions for details.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40apollo/server` |
| Affected versions | `vers:npm/>=4.0.0\|<5.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.apollo.server.major-4.deprecated` |

## Sources

- [@apollo/server on npm](https://www.npmjs.com/package/@apollo/server) (accessed 2026-12-06)
- [@apollo/server registry metadata](https://registry.npmjs.org/@apollo%2fserver) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.apollo.server.major-4.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.apollo.server.major-4.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.apollo.server.major-4.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.apollo.server.major-4.deprecated.html",
      "headline": "@apollo/server majors 4 are deprecated — dates, impact, migration",
      "description": "Apollo Server v4 is end-of-life since January 26, 2026. As long as you are already using a non-EOL version of Node.js, upgrading to v5 should take only a few minutes.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@apollo/server majors 4 are deprecated",
        "identifier": "pkg:npm/%40apollo/server"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@apollo/server on npm",
          "url": "https://www.npmjs.com/package/@apollo/server"
        },
        {
          "@type": "CreativeWork",
          "name": "@apollo/server registry metadata",
          "url": "https://registry.npmjs.org/@apollo%2fserver"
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
      "@id": "https://velella.sh/offing/rules/npm.package.apollo.server.major-4.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.apollo.server.major-4.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40apollo/server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/>=4.0.0|\u003c5.0.0-0. Source: @apollo/server on npm (https://www.npmjs.com/package/@apollo/server)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40apollo/server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40apollo/server."
          }
        }
      ]
    }
  ]
}
</script>
