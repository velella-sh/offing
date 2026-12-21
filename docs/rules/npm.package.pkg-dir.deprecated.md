---
title: "pkg-dir is deprecated — dates, impact, migration"
description: "Renamed to `package-directory`."
layout: doc
permalink: "/rules/npm.package.pkg-dir.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.pkg-dir.deprecated.html"
image: "/assets/og/npm.package.pkg-dir.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.pkg-dir.deprecated.json"
---

# pkg-dir is deprecated

**Deprecated.** The source gives no day. Replacement: package-directory. Source: [pkg-dir official npm registry metadata](https://registry.npmjs.org/pkg-dir).

Check a version:

```bash
offing check pkg:npm/pkg-dir
```

Renamed to `package-directory`.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/pkg-dir` |
| Affected versions | `vers:npm/9.0.0` |
| Date from the source | The source gives no day |
| Replacement | package-directory |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.pkg-dir.deprecated` |

## Sources

- [pkg-dir official npm registry metadata](https://registry.npmjs.org/pkg-dir) (accessed 2026-12-19)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.pkg-dir.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.pkg-dir.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.pkg-dir.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.pkg-dir.deprecated.html",
      "headline": "pkg-dir is deprecated — dates, impact, migration",
      "description": "Renamed to `package-directory`.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "pkg-dir is deprecated",
        "identifier": "pkg:npm/pkg-dir"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "pkg-dir official npm registry metadata",
          "url": "https://registry.npmjs.org/pkg-dir"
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
      "@id": "https://velella.sh/offing/rules/npm.package.pkg-dir.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.pkg-dir.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/pkg-dir?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/9.0.0. Source: pkg-dir official npm registry metadata (https://registry.npmjs.org/pkg-dir)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/pkg-dir?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "package-directory"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/pkg-dir?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/pkg-dir."
          }
        }
      ]
    }
  ]
}
</script>
