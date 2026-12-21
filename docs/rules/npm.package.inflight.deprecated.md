---
title: "inflight is deprecated — dates, impact, migration"
description: "npm states that inflight is unsupported, leaks memory, and recommends lru-cache for keyed request coalescing."
layout: doc
permalink: "/rules/npm.package.inflight.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.inflight.deprecated.html"
image: "/assets/og/npm.package.inflight.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.inflight.deprecated.json"
---

# inflight is deprecated

**Deprecated.** The source gives no day. Replacement: lru-cache. Source: [inflight official npm registry metadata](https://registry.npmjs.org/inflight).

Check a version:

```bash
offing check pkg:npm/inflight
```

npm states that inflight is unsupported, leaks memory, and recommends lru-cache for keyed request coalescing.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/inflight` |
| Affected versions | `vers:npm/1.0.0\|1.0.1\|1.0.2\|1.0.3\|1.0.4\|1.0.5\|1.0.6` |
| Date from the source | The source gives no day |
| Replacement | lru-cache |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-19 by ebb-gates@20, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.inflight.deprecated` |

## Sources

- [inflight official npm registry metadata](https://registry.npmjs.org/inflight) (accessed 2026-12-19)

## Migration

**Constraints**

- Preserve request coalescing, callback delivery, cache-key identity, and cleanup on success and failure.

**Steps**

1. **Replace inflight.** Implement keyed coalescing with lru-cache or another maintained primitive and remove inflight.
2. **Verify concurrent behavior.** Test duplicate concurrent requests, failures, retries, and cleanup after completion.

**Verification**

- `npm run test --if-present`: Run concurrency, memory-lifecycle, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.inflight.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.inflight.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.inflight.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.inflight.deprecated.html",
      "headline": "inflight is deprecated — dates, impact, migration",
      "description": "npm states that inflight is unsupported, leaks memory, and recommends lru-cache for keyed request coalescing.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "inflight is deprecated",
        "identifier": "pkg:npm/inflight"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "inflight official npm registry metadata",
          "url": "https://registry.npmjs.org/inflight"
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
      "@id": "https://velella.sh/offing/rules/npm.package.inflight.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.inflight.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/inflight?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/1.0.0|1.0.1|1.0.2|1.0.3|1.0.4|1.0.5|1.0.6. Source: inflight official npm registry metadata (https://registry.npmjs.org/inflight)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/inflight?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "lru-cache"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/inflight?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/inflight."
          }
        }
      ]
    }
  ]
}
</script>
