---
title: "osenv is no longer supported — dates, impact, migration"
description: "npm states that the osenv package is no longer supported."
layout: doc
permalink: "/rules/npm.package.osenv.eol.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.osenv.eol.html"
image: "/assets/og/npm.package.osenv.eol.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.osenv.eol.json"
---

# osenv is no longer supported

**End of life.** The source gives no day. Source: [osenv registry deprecation notice](https://www.npmjs.com/package/osenv).

Check a version:

```bash
offing check pkg:npm/osenv
```

npm states that the osenv package is no longer supported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/osenv` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.osenv.eol` |

## Sources

- [osenv registry deprecation notice](https://www.npmjs.com/package/osenv) (accessed 2026-12-06)
- [osenv registry metadata](https://registry.npmjs.org/osenv/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve platform-specific home, temp, editor, shell, path, and environment-variable fallback behavior actually used by the application.

**Steps**

1. **Replace operating-system environment helpers.** Replace each osenv helper with maintained runtime APIs and explicit environment-variable handling, then remove osenv.

**Verification**

- `npm run test --if-present`: Run environment resolution and cross-platform repository tests.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [osenv is deprecated](npm.package.osenv.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.osenv.eol`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.osenv.eol.html",
      "url": "https://velella.sh/offing/rules/npm.package.osenv.eol.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.osenv.eol.html",
      "headline": "osenv is no longer supported — dates, impact, migration",
      "description": "npm states that the osenv package is no longer supported.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "osenv is no longer supported",
        "identifier": "pkg:npm/osenv"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "osenv registry deprecation notice",
          "url": "https://www.npmjs.com/package/osenv"
        },
        {
          "@type": "CreativeWork",
          "name": "osenv registry metadata",
          "url": "https://registry.npmjs.org/osenv/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.osenv.eol.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.osenv.eol.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/osenv?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:npm/*. Source: osenv registry deprecation notice (https://www.npmjs.com/package/osenv)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/osenv?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/osenv."
          }
        }
      ]
    }
  ]
}
</script>
