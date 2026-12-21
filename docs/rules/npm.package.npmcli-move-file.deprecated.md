---
title: "@npmcli/move-file is deprecated — dates, impact, migration"
description: "npm states that @npmcli/move-file functionality moved to @npmcli/fs."
layout: doc
permalink: "/rules/npm.package.npmcli-move-file.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.npmcli-move-file.deprecated.html"
image: "/assets/og/npm.package.npmcli-move-file.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.npmcli-move-file.deprecated.json"
---

# @npmcli/move-file is deprecated

**Deprecated.** The source gives no day. Replacement: @npmcli/fs. Source: [@npmcli/move-file official npm registry metadata](https://registry.npmjs.org/@npmcli%2fmove-file).

Check a version:

```bash
offing check pkg:npm/%40npmcli/move-file
```

npm states that @npmcli/move-file functionality moved to @npmcli/fs.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40npmcli/move-file` |
| Affected versions | `vers:npm/1.0.0\|1.0.1\|1.1.0\|1.1.1\|1.1.2\|2.0.0\|2.0.1\|3.0.0` |
| Date from the source | The source gives no day |
| Replacement | @npmcli/fs |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.npmcli-move-file.deprecated` |

## Sources

- [@npmcli/move-file official npm registry metadata](https://registry.npmjs.org/@npmcli%2fmove-file) (accessed 2026-12-19)

## Migration

**Constraints**

- Preserve overwrite, cross-device fallback, directory creation, permissions, error propagation, and platform-specific move behavior.

**Steps**

1. **Move to @npmcli/fs.** Replace the dependency and imports with the move-file functionality exposed by @npmcli/fs, adapting changed exports and options.

**Verification**

- `npm run test --if-present`: Run same-device, cross-device, overwrite, failure, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.npmcli-move-file.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.npmcli-move-file.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.npmcli-move-file.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.npmcli-move-file.deprecated.html",
      "headline": "@npmcli/move-file is deprecated — dates, impact, migration",
      "description": "npm states that @npmcli/move-file functionality moved to @npmcli/fs.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@npmcli/move-file is deprecated",
        "identifier": "pkg:npm/%40npmcli/move-file"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@npmcli/move-file official npm registry metadata",
          "url": "https://registry.npmjs.org/@npmcli%2fmove-file"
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
      "@id": "https://velella.sh/offing/rules/npm.package.npmcli-move-file.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.npmcli-move-file.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40npmcli/move-file?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/1.0.0|1.0.1|1.1.0|1.1.1|1.1.2|2.0.0|2.0.1|3.0.0. Source: @npmcli/move-file official npm registry metadata (https://registry.npmjs.org/@npmcli%2fmove-file)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40npmcli/move-file?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@npmcli/fs"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40npmcli/move-file?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40npmcli/move-file."
          }
        }
      ]
    }
  ]
}
</script>
