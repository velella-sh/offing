---
title: "resolve-url is deprecated — dates, impact, migration"
description: "The maintainer deprecated resolve-url and recommends the platform URL API for resolving URLs in browsers."
layout: doc
permalink: "/rules/npm.package.resolve-url.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.resolve-url.deprecated.html"
image: "/assets/og/npm.package.resolve-url.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.resolve-url.deprecated.json"
---

# resolve-url is deprecated

**Deprecated.** The source gives no day. Replacement: URL. Source: [resolve-url maintainer deprecation notice](https://github.com/lydell/resolve-url#deprecated).

Check a version:

```bash
offing check pkg:npm/resolve-url
```

The maintainer deprecated resolve-url and recommends the platform URL API for resolving URLs in browsers.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/resolve-url` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | URL |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.resolve-url.deprecated` |

## Sources

- [resolve-url maintainer deprecation notice](https://github.com/lydell/resolve-url#deprecated) (accessed 2026-12-05)
- [resolve-url registry metadata](https://registry.npmjs.org/resolve-url/latest) (accessed 2026-12-06)
- [resolve-url registry deprecation notice](https://www.npmjs.com/package/resolve-url) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve base URL selection, sequential resolution, protocol-relative URLs, absolute URLs, encoding, and browser compatibility.

**Steps**

1. **Use the URL API.** Replace resolve-url calls with URL construction, applying each base explicitly and returning the same string form expected by callers.

**Verification**

- `npm run test --if-present`: Run relative, absolute, protocol-relative, encoded, multi-base, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.resolve-url.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.resolve-url.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.resolve-url.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.resolve-url.deprecated.html",
      "headline": "resolve-url is deprecated — dates, impact, migration",
      "description": "The maintainer deprecated resolve-url and recommends the platform URL API for resolving URLs in browsers.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "resolve-url is deprecated",
        "identifier": "pkg:npm/resolve-url"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "resolve-url maintainer deprecation notice",
          "url": "https://github.com/lydell/resolve-url#deprecated"
        },
        {
          "@type": "CreativeWork",
          "name": "resolve-url registry metadata",
          "url": "https://registry.npmjs.org/resolve-url/latest"
        },
        {
          "@type": "CreativeWork",
          "name": "resolve-url registry deprecation notice",
          "url": "https://www.npmjs.com/package/resolve-url"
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
      "@id": "https://velella.sh/offing/rules/npm.package.resolve-url.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.resolve-url.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/resolve-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: resolve-url maintainer deprecation notice (https://github.com/lydell/resolve-url#deprecated)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/resolve-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "URL"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/resolve-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/resolve-url."
          }
        }
      ]
    }
  ]
}
</script>
