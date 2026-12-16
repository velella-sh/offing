---
title: "left-pad is deprecated — dates, impact, migration"
description: "The package author recommends the built-in String.prototype.padStart method."
layout: doc
permalink: "/rules/npm.package.left-pad.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.left-pad.deprecated.html"
image: "/assets/og/npm.package.left-pad.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.left-pad.deprecated.json"
---

# left-pad is deprecated

**Deprecated.** The source gives no day. Replacement: String.prototype.padStart(). Source: [left-pad registry deprecation notice](https://registry.npmjs.org/left-pad).

Check a version:

```bash
offing check pkg:npm/left-pad
```

The package author recommends the built-in String.prototype.padStart method.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/left-pad` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | String.prototype.padStart() |
| Evidence last seen | 2026-10-13 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.left-pad.deprecated` |

## Sources

- [left-pad registry deprecation notice](https://registry.npmjs.org/left-pad) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve target width, fill-string behavior, string coercion, and handling of values already wider than the requested length.

**Steps**

1. **Replace left-pad calls.** Convert each reported call to String(value).padStart(length, fill) while preserving existing coercion and defaults.
2. **Remove the dependency.** Delete left-pad from package metadata and refresh the lockfile.

**Verification**

- `npm run test --if-present`: Run padding edge cases and repository tests when defined.
- `npm run build --if-present`: Verify the project builds without left-pad.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.left-pad.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.left-pad.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.left-pad.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.left-pad.deprecated.html",
      "headline": "left-pad is deprecated — dates, impact, migration",
      "description": "The package author recommends the built-in String.prototype.padStart method.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "left-pad is deprecated",
        "identifier": "pkg:npm/left-pad"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "left-pad registry deprecation notice",
          "url": "https://registry.npmjs.org/left-pad"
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
      "@id": "https://velella.sh/offing/rules/npm.package.left-pad.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.left-pad.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/left-pad?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: left-pad registry deprecation notice (https://registry.npmjs.org/left-pad)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/left-pad?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "String.prototype.padStart()"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/left-pad?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/left-pad."
          }
        }
      ]
    }
  ]
}
</script>
