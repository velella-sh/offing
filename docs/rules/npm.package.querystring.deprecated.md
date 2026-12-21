---
title: "querystring is deprecated — dates, impact, migration"
description: "npm describes the querystring API as legacy and recommends URLSearchParams for new code."
layout: doc
permalink: "/rules/npm.package.querystring.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.querystring.deprecated.html"
image: "/assets/og/npm.package.querystring.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.querystring.deprecated.json"
---

# querystring is deprecated

**Deprecated.** The source gives no day. Replacement: URLSearchParams. Source: [querystring package deprecation notice](https://www.npmjs.com/package/querystring).

Check a version:

```bash
offing check pkg:npm/querystring
```

npm describes the querystring API as legacy and recommends URLSearchParams for new code.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/querystring` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | URLSearchParams |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.querystring.deprecated` |

## Sources

- [querystring package deprecation notice](https://www.npmjs.com/package/querystring) (accessed 2026-12-06)
- [querystring registry metadata](https://registry.npmjs.org/querystring/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve percent encoding, repeated keys, empty values, ordering, array handling, and input coercion expected by callers.

**Steps**

1. **Replace querystring.** Translate parse and stringify usages to URLSearchParams and remove the querystring dependency.
2. **Verify query-string behavior.** Compare representative and malformed inputs, including repeated keys and non-ASCII values, before and after migration.

**Verification**

- `npm run test --if-present`: Run query parsing, serialization, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.querystring.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.querystring.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.querystring.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.querystring.deprecated.html",
      "headline": "querystring is deprecated — dates, impact, migration",
      "description": "npm describes the querystring API as legacy and recommends URLSearchParams for new code.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "querystring is deprecated",
        "identifier": "pkg:npm/querystring"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "querystring package deprecation notice",
          "url": "https://www.npmjs.com/package/querystring"
        },
        {
          "@type": "CreativeWork",
          "name": "querystring registry metadata",
          "url": "https://registry.npmjs.org/querystring/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.querystring.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.querystring.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/querystring?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: querystring package deprecation notice (https://www.npmjs.com/package/querystring)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/querystring?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "URLSearchParams"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/querystring?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/querystring."
          }
        }
      ]
    }
  ]
}
</script>
