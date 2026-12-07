---
title: "auth0 majors 6 are deprecated — dates, impact, migration"
description: "auth0 v6 is deprecated and no longer receives updates. v7 is Management-API-only with no breaking changes for Management API usage; the authentication layer moved to @auth0/auth0-auth-js and…"
layout: doc
permalink: "/rules/npm.package.auth0.major-6.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.auth0.major-6.deprecated.html"
image: "/assets/og/npm.package.auth0.major-6.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.auth0.major-6.deprecated.json"
---

# auth0 majors 6 are deprecated

**Deprecated.** The source gives no day. Replacement: @auth0/auth0-auth-js. Source: [auth0 on npm](https://www.npmjs.com/package/auth0).

Check a version:

```bash
offing check pkg:npm/auth0
```

auth0 v6 is deprecated and no longer receives updates. v7 is Management-API-only with no breaking changes for Management API usage; the authentication layer moved to @auth0/auth0-auth-js and @auth0/auth0-server-js, which receive all new features. Migration guide: https://github.com/auth0/node-auth0/blob/master/v7_MIGRATION_GUIDE.md

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/auth0` |
| Affected versions | `vers:npm/>=6.0.0\|<7.0.0-0` |
| Date from the source | The source gives no day |
| Replacement | @auth0/auth0-auth-js |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.auth0.major-6.deprecated` |

## Sources

- [auth0 on npm](https://www.npmjs.com/package/auth0) (accessed 2026-12-06)
- [auth0 registry metadata](https://registry.npmjs.org/auth0) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.auth0.major-6.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.auth0.major-6.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.auth0.major-6.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.auth0.major-6.deprecated.html",
      "headline": "auth0 majors 6 are deprecated — dates, impact, migration",
      "description": "auth0 v6 is deprecated and no longer receives updates. v7 is Management-API-only with no breaking changes for Management API usage; the authentication layer moved to @auth0/auth0-auth-js and…",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "auth0 majors 6 are deprecated",
        "identifier": "pkg:npm/auth0"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "auth0 on npm",
          "url": "https://www.npmjs.com/package/auth0"
        },
        {
          "@type": "CreativeWork",
          "name": "auth0 registry metadata",
          "url": "https://registry.npmjs.org/auth0"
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
      "@id": "https://velella.sh/offing/rules/npm.package.auth0.major-6.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.auth0.major-6.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/auth0?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/>=6.0.0|\u003c7.0.0-0. Source: auth0 on npm (https://www.npmjs.com/package/auth0)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/auth0?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@auth0/auth0-auth-js"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/auth0?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/auth0."
          }
        }
      ]
    }
  ]
}
</script>
