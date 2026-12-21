---
title: "bootstrap major 0 is deprecated — dates, impact, migration"
description: "This version of Bootstrap is no longer supported. Please upgrade to the latest version."
layout: doc
permalink: "/rules/npm.package.bootstrap.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.bootstrap.major-0.deprecated.html"
image: "/assets/og/npm.package.bootstrap.major-0.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.bootstrap.major-0.deprecated.json"
---

# bootstrap major 0 is deprecated

**Deprecated.** The source gives no day. Source: [bootstrap official npm registry metadata](https://registry.npmjs.org/bootstrap).

Check a version:

```bash
offing check pkg:npm/bootstrap
```

This version of Bootstrap is no longer supported. Please upgrade to the latest version.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/bootstrap` |
| Affected versions | `vers:npm/0.0.1\|0.0.2` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.bootstrap.major-0.deprecated` |

## Sources

- [bootstrap official npm registry metadata](https://registry.npmjs.org/bootstrap) (accessed 2026-12-19)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [bootstrap majors 3–4 are deprecated](npm.package.bootstrap.major-3.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.bootstrap.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.bootstrap.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.bootstrap.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.bootstrap.major-0.deprecated.html",
      "headline": "bootstrap major 0 is deprecated — dates, impact, migration",
      "description": "This version of Bootstrap is no longer supported. Please upgrade to the latest version.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "bootstrap major 0 is deprecated",
        "identifier": "pkg:npm/bootstrap"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "bootstrap official npm registry metadata",
          "url": "https://registry.npmjs.org/bootstrap"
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
      "@id": "https://velella.sh/offing/rules/npm.package.bootstrap.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.bootstrap.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/bootstrap?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.1|0.0.2. Source: bootstrap official npm registry metadata (https://registry.npmjs.org/bootstrap)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/bootstrap?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/bootstrap."
          }
        }
      ]
    }
  ]
}
</script>
