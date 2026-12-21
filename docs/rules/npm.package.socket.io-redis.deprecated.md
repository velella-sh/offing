---
title: "socket.io-redis is deprecated — dates, impact, migration"
description: "npm marks socket.io-redis as deprecated: \"This package has been renamed to '@socket.io/redis-adapter', please see the migration guide here:…"
layout: doc
permalink: "/rules/npm.package.socket.io-redis.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.socket.io-redis.deprecated.html"
image: "/assets/og/npm.package.socket.io-redis.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.socket.io-redis.deprecated.json"
---

# socket.io-redis is deprecated

**Deprecated.** The source gives no day. Replacement: @socket.io/redis-adapter. Source: [socket.io-redis official npm registry metadata](https://registry.npmjs.org/socket.io-redis).

Check a version:

```bash
offing check pkg:npm/socket.io-redis
```

npm marks socket.io-redis as deprecated: "This package has been renamed to '@socket.io/redis-adapter', please see the migration guide here: https://socket.io/docs/v4/redis-adapter/#migrating-from-socketio-redis"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/socket.io-redis` |
| Affected versions | `vers:npm/6.0.0\|6.0.1\|6.1.0\|6.1.1` |
| Date from the source | The source gives no day |
| Replacement | @socket.io/redis-adapter |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.socket.io-redis.deprecated` |

## Sources

- [socket.io-redis official npm registry metadata](https://registry.npmjs.org/socket.io-redis) (accessed 2026-12-19)

## Migration

**Constraints**

- Preserve adapter behavior: pub/sub and request/response channels, key prefixes, and multi-node session routing.

**Steps**

1. **Replace the adapter package.** Replace socket.io-redis with @socket.io/redis-adapter and follow the published migration guide for the adapter options.
2. **Verify multi-node behavior.** Connect clients through more than one server instance and confirm broadcasts, rooms, and acknowledgements still work.

**Verification**

- `npm run test --if-present`: Run the realtime and repository tests when defined.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.socket.io-redis.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.socket.io-redis.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.socket.io-redis.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.socket.io-redis.deprecated.html",
      "headline": "socket.io-redis is deprecated — dates, impact, migration",
      "description": "npm marks socket.io-redis as deprecated: \"This package has been renamed to '@socket.io/redis-adapter', please see the migration guide here:…",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "socket.io-redis is deprecated",
        "identifier": "pkg:npm/socket.io-redis"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "socket.io-redis official npm registry metadata",
          "url": "https://registry.npmjs.org/socket.io-redis"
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
      "@id": "https://velella.sh/offing/rules/npm.package.socket.io-redis.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.socket.io-redis.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/socket.io-redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/6.0.0|6.0.1|6.1.0|6.1.1. Source: socket.io-redis official npm registry metadata (https://registry.npmjs.org/socket.io-redis)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/socket.io-redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@socket.io/redis-adapter"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/socket.io-redis?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/socket.io-redis."
          }
        }
      ]
    }
  ]
}
</script>
