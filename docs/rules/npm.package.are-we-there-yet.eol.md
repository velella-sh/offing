---
title: "are-we-there-yet is no longer supported — dates, impact, migration"
description: "npm states that the are-we-there-yet package is no longer supported."
layout: doc
permalink: "/rules/npm.package.are-we-there-yet.eol.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.are-we-there-yet.eol.html"
image: "/assets/og/npm.package.are-we-there-yet.eol.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.are-we-there-yet.eol.json"
---

# are-we-there-yet is no longer supported

**End of life.** The source gives no day. Source: [are-we-there-yet package deprecation notice](https://www.npmjs.com/package/are-we-there-yet).

Check a version:

```bash
offing check pkg:npm/are-we-there-yet
```

npm states that the are-we-there-yet package is no longer supported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/are-we-there-yet` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.are-we-there-yet.eol` |

## Sources

- [are-we-there-yet package deprecation notice](https://www.npmjs.com/package/are-we-there-yet) (accessed 2026-12-06)
- [are-we-there-yet registry metadata](https://registry.npmjs.org/are-we-there-yet/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve weighted completion, nested tracker groups, stream progress, event timing, and completion semantics.

**Steps**

1. **Replace progress tracking.** Select a maintained progress tracker or implement the required aggregation locally, migrate tracker construction and updates, then remove the package.

**Verification**

- `npm run test --if-present`: Run nested progress, completion, event, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.are-we-there-yet.eol`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.are-we-there-yet.eol.html",
      "url": "https://velella.sh/offing/rules/npm.package.are-we-there-yet.eol.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.are-we-there-yet.eol.html",
      "headline": "are-we-there-yet is no longer supported — dates, impact, migration",
      "description": "npm states that the are-we-there-yet package is no longer supported.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "are-we-there-yet is no longer supported",
        "identifier": "pkg:npm/are-we-there-yet"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "are-we-there-yet package deprecation notice",
          "url": "https://www.npmjs.com/package/are-we-there-yet"
        },
        {
          "@type": "CreativeWork",
          "name": "are-we-there-yet registry metadata",
          "url": "https://registry.npmjs.org/are-we-there-yet/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.are-we-there-yet.eol.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.are-we-there-yet.eol.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/are-we-there-yet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:npm/*. Source: are-we-there-yet package deprecation notice (https://www.npmjs.com/package/are-we-there-yet)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/are-we-there-yet?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/are-we-there-yet."
          }
        }
      ]
    }
  ]
}
</script>
