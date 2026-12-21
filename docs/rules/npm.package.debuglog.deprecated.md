---
title: "debuglog is deprecated — dates, impact, migration"
description: "Package no longer supported. Contact Support at https://www.npmjs.com/support for more info."
layout: doc
permalink: "/rules/npm.package.debuglog.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.debuglog.deprecated.html"
image: "/assets/og/npm.package.debuglog.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.debuglog.deprecated.json"
---

# debuglog is deprecated

**Deprecated.** The source gives no day. Source: [debuglog official npm registry metadata](https://registry.npmjs.org/debuglog).

Check a version:

```bash
offing check pkg:npm/debuglog
```

Package no longer supported. Contact Support at https://www.npmjs.com/support for more info.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/debuglog` |
| Affected versions | `vers:npm/0.0.1\|0.0.2\|0.0.3\|0.0.4\|1.0.0\|1.0.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.debuglog.deprecated` |

## Sources

- [debuglog official npm registry metadata](https://registry.npmjs.org/debuglog) (accessed 2026-12-19)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.debuglog.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.debuglog.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.debuglog.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.debuglog.deprecated.html",
      "headline": "debuglog is deprecated — dates, impact, migration",
      "description": "Package no longer supported. Contact Support at https://www.npmjs.com/support for more info.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "debuglog is deprecated",
        "identifier": "pkg:npm/debuglog"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "debuglog official npm registry metadata",
          "url": "https://registry.npmjs.org/debuglog"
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
      "@id": "https://velella.sh/offing/rules/npm.package.debuglog.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.debuglog.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/debuglog?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.1|0.0.2|0.0.3|0.0.4|1.0.0|1.0.1. Source: debuglog official npm registry metadata (https://registry.npmjs.org/debuglog)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/debuglog?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/debuglog."
          }
        }
      ]
    }
  ]
}
</script>
