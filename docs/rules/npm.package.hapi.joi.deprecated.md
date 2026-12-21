---
title: "@hapi/joi is deprecated — dates, impact, migration"
description: "npm marks @hapi/joi as deprecated and directs users to the joi package."
layout: doc
permalink: "/rules/npm.package.hapi.joi.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.hapi.joi.deprecated.html"
image: "/assets/og/npm.package.hapi.joi.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.hapi.joi.deprecated.json"
---

# @hapi/joi is deprecated

**Deprecated.** The source gives no day. Replacement: joi. Source: [@hapi/joi official npm registry metadata](https://registry.npmjs.org/@hapi%2fjoi).

Check a version:

```bash
offing check pkg:npm/%40hapi/joi
```

npm marks @hapi/joi as deprecated and directs users to the joi package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40hapi/joi` |
| Affected versions | `vers:npm/14.4.0\|14.4.1\|14.5.0\|15.0.0\|15.0.1\|15.0.2\|15.0.3\|15.1.0\|15.1.1\|16.0.0-preview\|16.0.0-rc1\|16.0.0-rc2\|16.0.0\|16.0.1\|16.1.0\|16.1.1\|16.1.2\|16.1.3\|16.1.4\|16.1.5\|16.1.6\|16.1.7\|16.1.8\|17.0.0\|17.0.1\|17.0.2\|17.1.0\|17.1.1` |
| Date from the source | The source gives no day |
| Replacement | joi |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.hapi.joi.deprecated` |

## Sources

- [@hapi/joi official npm registry metadata](https://registry.npmjs.org/@hapi%2fjoi) (accessed 2026-12-19)

## Migration

**Constraints**

- Preserve validation schemas, preferences, extensions, and error handling.

**Steps**

1. **Replace @hapi/joi.** Move the dependency and imports from @hapi/joi to joi, then adapt any API differences for the installed target version.
2. **Verify validation behavior.** Exercise successful and failing validation paths and compare their values and errors.

**Verification**

- `npm run test --if-present`: Run schema validation and repository tests when defined.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.hapi.joi.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.hapi.joi.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.hapi.joi.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.hapi.joi.deprecated.html",
      "headline": "@hapi/joi is deprecated — dates, impact, migration",
      "description": "npm marks @hapi/joi as deprecated and directs users to the joi package.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@hapi/joi is deprecated",
        "identifier": "pkg:npm/%40hapi/joi"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@hapi/joi official npm registry metadata",
          "url": "https://registry.npmjs.org/@hapi%2fjoi"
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
      "@id": "https://velella.sh/offing/rules/npm.package.hapi.joi.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.hapi.joi.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40hapi/joi?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/14.4.0|14.4.1|14.5.0|15.0.0|15.0.1|15.0.2|15.0.3|15.1.0|15.1.1|16.0.0-preview|16.0.0-rc1|16.0.0-rc2|16.0.0|16.0.1|16.1.0|16.1.1|16.1.2|16.1.3|16.1.4|16.1.5|16.1.6|16.1.7|16.1.8|17.0.0|17.0.1|17.0.2|17.1.0|17.1.1. Source: @hapi/joi official npm registry metadata (https://registry.npmjs.org/@hapi%2fjoi)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40hapi/joi?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "joi"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40hapi/joi?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40hapi/joi."
          }
        }
      ]
    }
  ]
}
</script>
