---
title: "recharts majors 0–2 are deprecated — dates, impact, migration"
description: "1.x and 2.x branches are no longer active. Bump to Recharts v3 to receive latest features and bugfixes. See https://github.com/recharts/recharts/wiki/3.0-migration-guide"
layout: doc
permalink: "/rules/npm.package.recharts.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.recharts.major-0.deprecated.html"
image: "/assets/og/npm.package.recharts.major-0.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.recharts.major-0.deprecated.json"
---

# recharts majors 0–2 are deprecated

**Deprecated.** The source gives no day. Source: [recharts on npm](https://www.npmjs.com/package/recharts).

Check a version:

```bash
offing check pkg:npm/recharts
```

1.x and 2.x branches are no longer active. Bump to Recharts v3 to receive latest features and bugfixes. See https://github.com/recharts/recharts/wiki/3.0-migration-guide

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/recharts` |
| Affected versions | `vers:npm/<3.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.recharts.major-0.deprecated` |

## Sources

- [recharts on npm](https://www.npmjs.com/package/recharts) (accessed 2026-12-06)
- [recharts registry metadata](https://registry.npmjs.org/recharts) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.recharts.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.recharts.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.recharts.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.recharts.major-0.deprecated.html",
      "headline": "recharts majors 0–2 are deprecated — dates, impact, migration",
      "description": "1.x and 2.x branches are no longer active. Bump to Recharts v3 to receive latest features and bugfixes. See https://github.com/recharts/recharts/wiki/3.0-migration-guide",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "recharts majors 0–2 are deprecated",
        "identifier": "pkg:npm/recharts"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "recharts on npm",
          "url": "https://www.npmjs.com/package/recharts"
        },
        {
          "@type": "CreativeWork",
          "name": "recharts registry metadata",
          "url": "https://registry.npmjs.org/recharts"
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
      "@id": "https://velella.sh/offing/rules/npm.package.recharts.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.recharts.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/recharts?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/\u003c3.0.0-0. Source: recharts on npm (https://www.npmjs.com/package/recharts)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/recharts?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/recharts."
          }
        }
      ]
    }
  ]
}
</script>
