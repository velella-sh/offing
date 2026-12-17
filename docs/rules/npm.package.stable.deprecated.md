---
title: "stable is deprecated — dates, impact, migration"
description: "npm states that modern JavaScript engines already provide stable Array.prototype.sort behavior, so the stable package is deprecated."
layout: doc
permalink: "/rules/npm.package.stable.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.stable.deprecated.html"
image: "/assets/og/npm.package.stable.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.stable.deprecated.json"
---

# stable is deprecated

**Deprecated.** The source gives no day. Replacement: Array.prototype.sort. Source: [stable registry deprecation notice](https://www.npmjs.com/package/stable).

Check a version:

```bash
offing check pkg:npm/stable
```

npm states that modern JavaScript engines already provide stable Array.prototype.sort behavior, so the stable package is deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/stable` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | Array.prototype.sort |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.stable.deprecated` |

## Sources

- [stable registry deprecation notice](https://www.npmjs.com/package/stable) (accessed 2026-12-06)
- [stable registry metadata](https://registry.npmjs.org/stable/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve comparator behavior, input mutation, output ordering, and support for the project's minimum JavaScript runtime.

**Steps**

1. **Use native stable sorting.** Replace stable package calls with Array.prototype.sort using the same comparator, then remove the dependency.

**Verification**

- `npm run test --if-present`: Run ordering and repository tests on every supported runtime.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@alwaysmeticulous/cli majors 1 are deprecated](npm.package.alwaysmeticulous.cli.major-1.deprecated.html)
- [@alwaysmeticulous/common majors 1 are deprecated](npm.package.alwaysmeticulous.common.major-1.deprecated.html)
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [Angular 20 long-term support ended on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.stable.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.stable.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.stable.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.stable.deprecated.html",
      "headline": "stable is deprecated — dates, impact, migration",
      "description": "npm states that modern JavaScript engines already provide stable Array.prototype.sort behavior, so the stable package is deprecated.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "stable is deprecated",
        "identifier": "pkg:npm/stable"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "stable registry deprecation notice",
          "url": "https://www.npmjs.com/package/stable"
        },
        {
          "@type": "CreativeWork",
          "name": "stable registry metadata",
          "url": "https://registry.npmjs.org/stable/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.stable.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.stable.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/stable?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: stable registry deprecation notice (https://www.npmjs.com/package/stable)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/stable?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Array.prototype.sort"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/stable?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/stable."
          }
        }
      ]
    }
  ]
}
</script>
