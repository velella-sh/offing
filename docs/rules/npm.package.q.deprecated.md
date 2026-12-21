---
title: "q is deprecated — dates, impact, migration"
description: "The q maintainer states that consumers can almost certainly migrate to native JavaScript promises."
layout: doc
permalink: "/rules/npm.package.q.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.q.deprecated.html"
image: "/assets/og/npm.package.q.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.q.deprecated.json"
---

# q is deprecated

**Deprecated.** The source gives no day. Replacement: Native Promise. Source: [q package deprecation notice](https://www.npmjs.com/package/q).

Check a version:

```bash
offing check pkg:npm/q
```

The q maintainer states that consumers can almost certainly migrate to native JavaScript promises.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/q` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | Native Promise |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.q.deprecated` |

## Sources

- [q package deprecation notice](https://www.npmjs.com/package/q) (accessed 2026-12-06)
- [q registry metadata](https://registry.npmjs.org/q/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve fulfillment and rejection timing, chaining, progress behavior where used, error propagation, and cancellation assumptions.

**Steps**

1. **Audit Q-specific behavior.** Identify Q-only APIs and semantic assumptions before translating promise chains.
2. **Use native promises.** Rewrite Q construction, combinators, and chains with native Promise and async/await equivalents, then remove q.

**Verification**

- `npm run test --if-present`: Run asynchronous success, rejection, ordering, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.q.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.q.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.q.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.q.deprecated.html",
      "headline": "q is deprecated — dates, impact, migration",
      "description": "The q maintainer states that consumers can almost certainly migrate to native JavaScript promises.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "q is deprecated",
        "identifier": "pkg:npm/q"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "q package deprecation notice",
          "url": "https://www.npmjs.com/package/q"
        },
        {
          "@type": "CreativeWork",
          "name": "q registry metadata",
          "url": "https://registry.npmjs.org/q/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.q.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.q.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/q?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: q package deprecation notice (https://www.npmjs.com/package/q)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/q?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Native Promise"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/q?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/q."
          }
        }
      ]
    }
  ]
}
</script>
