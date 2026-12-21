---
title: "request-promise-native is deprecated — dates, impact, migration"
description: "npm states that request-promise-native is deprecated because it extends the deprecated request package."
layout: doc
permalink: "/rules/npm.package.request-promise-native.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.request-promise-native.deprecated.html"
image: "/assets/og/npm.package.request-promise-native.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.request-promise-native.deprecated.json"
---

# request-promise-native is deprecated

**Deprecated.** The source gives no day. Replacement: Native fetch or a maintained promise-based HTTP client. Source: [request-promise-native package deprecation notice](https://www.npmjs.com/package/request-promise-native).

Check a version:

```bash
offing check pkg:npm/request-promise-native
```

npm states that request-promise-native is deprecated because it extends the deprecated request package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/request-promise-native` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | Native fetch or a maintained promise-based HTTP client |
| Replacement requires | Node.js 18.0.0 or newer |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.request-promise-native.deprecated` |

## Sources

- [request-promise-native package deprecation notice](https://www.npmjs.com/package/request-promise-native) (accessed 2026-10-16)
- [request-promise-native registry metadata](https://registry.npmjs.org/request-promise-native/latest) (accessed 2026-12-06)
- [Node.js 18 release announcement: global fetch](https://nodejs.org/en/blog/announcements/v18-release-announce) (accessed 2026-10-16)

## Migration

**Constraints**

- Preserve request options, authentication, redirects, timeouts, transforms, full-response mode, and native-Promise rejection behavior.

**Steps**

1. **Select the target HTTP client.** Choose native fetch or one maintained promise-based client that covers the affected request-promise-native behavior.
2. **Replace request-promise-native.** Rewrite requests, response handling, and errors for the selected client, then remove request-promise-native.

**Verification**

- `npm run test --if-present`: Run HTTP behavior and repository tests when defined.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.request-promise-native.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.request-promise-native.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.request-promise-native.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.request-promise-native.deprecated.html",
      "headline": "request-promise-native is deprecated — dates, impact, migration",
      "description": "npm states that request-promise-native is deprecated because it extends the deprecated request package.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "request-promise-native is deprecated",
        "identifier": "pkg:npm/request-promise-native"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "request-promise-native package deprecation notice",
          "url": "https://www.npmjs.com/package/request-promise-native"
        },
        {
          "@type": "CreativeWork",
          "name": "request-promise-native registry metadata",
          "url": "https://registry.npmjs.org/request-promise-native/latest"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js 18 release announcement: global fetch",
          "url": "https://nodejs.org/en/blog/announcements/v18-release-announce"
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
      "@id": "https://velella.sh/offing/rules/npm.package.request-promise-native.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.request-promise-native.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/request-promise-native?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: request-promise-native package deprecation notice (https://www.npmjs.com/package/request-promise-native)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/request-promise-native?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Native fetch or a maintained promise-based HTTP client"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/request-promise-native?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/request-promise-native."
          }
        }
      ]
    }
  ]
}
</script>
