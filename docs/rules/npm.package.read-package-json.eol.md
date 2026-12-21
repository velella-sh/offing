---
title: "read-package-json is no longer supported — dates, impact, migration"
description: "npm states that read-package-json is no longer supported and recommends @npmcli/package-json."
layout: doc
permalink: "/rules/npm.package.read-package-json.eol.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.read-package-json.eol.html"
image: "/assets/og/npm.package.read-package-json.eol.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.read-package-json.eol.json"
---

# read-package-json is no longer supported

**End of life.** The source gives no day. Replacement: @npmcli/package-json. Source: [read-package-json package deprecation notice](https://www.npmjs.com/package/read-package-json).

Check a version:

```bash
offing check pkg:npm/read-package-json
```

npm states that read-package-json is no longer supported and recommends @npmcli/package-json.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/read-package-json` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | @npmcli/package-json |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.read-package-json.eol` |

## Sources

- [read-package-json package deprecation notice](https://www.npmjs.com/package/read-package-json) (accessed 2026-12-06)
- [read-package-json registry metadata](https://registry.npmjs.org/read-package-json/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve package normalization, extra metadata loading, error handling, file paths, warnings, and callback or promise timing relied on by callers.

**Steps**

1. **Move to @npmcli/package-json.** Replace the dependency and reads with @npmcli/package-json, adapting its promise-based API and normalized result shape.

**Verification**

- `npm run test --if-present`: Run valid, malformed, missing, and normalized package metadata tests.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [read-package-json is deprecated](npm.package.read-package-json.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.read-package-json.eol`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.read-package-json.eol.html",
      "url": "https://velella.sh/offing/rules/npm.package.read-package-json.eol.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.read-package-json.eol.html",
      "headline": "read-package-json is no longer supported — dates, impact, migration",
      "description": "npm states that read-package-json is no longer supported and recommends @npmcli/package-json.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "read-package-json is no longer supported",
        "identifier": "pkg:npm/read-package-json"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "read-package-json package deprecation notice",
          "url": "https://www.npmjs.com/package/read-package-json"
        },
        {
          "@type": "CreativeWork",
          "name": "read-package-json registry metadata",
          "url": "https://registry.npmjs.org/read-package-json/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.read-package-json.eol.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.read-package-json.eol.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/read-package-json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:npm/*. Source: read-package-json package deprecation notice (https://www.npmjs.com/package/read-package-json)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/read-package-json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@npmcli/package-json"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/read-package-json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/read-package-json."
          }
        }
      ]
    }
  ]
}
</script>
