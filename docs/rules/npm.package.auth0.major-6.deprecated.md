---
title: "auth0 major 6 is deprecated — dates, impact, migration"
description: "auth0 v6 is deprecated and no longer receives updates. v7 is Management-API-only with no breaking changes for Management API usage; the authentication layer moved to @auth0/auth0-auth-js and…"
layout: doc
permalink: "/rules/npm.package.auth0.major-6.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.auth0.major-6.deprecated.html"
image: "/assets/og/npm.package.auth0.major-6.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.auth0.major-6.deprecated.json"
---

# auth0 major 6 is deprecated

**Deprecated.** The source gives no day. Replacement: @auth0/auth0-auth-js. Source: [auth0 official npm registry metadata](https://registry.npmjs.org/auth0).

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
| Affected versions | `vers:npm/6.0.0\|6.1.0\|6.2.0\|6.3.0\|6.4.0` |
| Date from the source | The source gives no day |
| Replacement | @auth0/auth0-auth-js |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.auth0.major-6.deprecated` |

## Sources

- [auth0 official npm registry metadata](https://registry.npmjs.org/auth0) (accessed 2026-12-19)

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
      "headline": "auth0 major 6 is deprecated — dates, impact, migration",
      "description": "auth0 v6 is deprecated and no longer receives updates. v7 is Management-API-only with no breaking changes for Management API usage; the authentication layer moved to @auth0/auth0-auth-js and…",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "auth0 major 6 is deprecated",
        "identifier": "pkg:npm/auth0"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "auth0 official npm registry metadata",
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
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/6.0.0|6.1.0|6.2.0|6.3.0|6.4.0. Source: auth0 official npm registry metadata (https://registry.npmjs.org/auth0)."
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
