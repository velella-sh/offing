---
title: "flags majors 0 are deprecated — dates, impact, migration"
description: "The package formerly known as flags has been renamed to flg. Migrate from flags to flg at your convenience to ensure you receive upcoming releases and avoid this deprecation notice."
layout: doc
permalink: "/rules/npm.package.flags.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.flags.major-0.deprecated.html"
image: "/assets/og/npm.package.flags.major-0.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.flags.major-0.deprecated.json"
---

# flags majors 0 are deprecated

**Deprecated.** The source gives no day. Replacement: flg. Source: [flags on npm](https://www.npmjs.com/package/flags).

Check a version:

```bash
offing check pkg:npm/flags
```

The package formerly known as flags has been renamed to flg. Migrate from flags to flg at your convenience to ensure you receive upcoming releases and avoid this deprecation notice. See https://github.com/dpup/node-flags#package-name-update

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/flags` |
| Affected versions | `vers:npm/<1.0.0-0` |
| Date from the source | The source gives no day |
| Replacement | flg |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.flags.major-0.deprecated` |

## Sources

- [flags on npm](https://www.npmjs.com/package/flags) (accessed 2026-12-06)
- [flags registry metadata](https://registry.npmjs.org/flags) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.flags.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.flags.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.flags.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.flags.major-0.deprecated.html",
      "headline": "flags majors 0 are deprecated — dates, impact, migration",
      "description": "The package formerly known as flags has been renamed to flg. Migrate from flags to flg at your convenience to ensure you receive upcoming releases and avoid this deprecation notice.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "flags majors 0 are deprecated",
        "identifier": "pkg:npm/flags"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "flags on npm",
          "url": "https://www.npmjs.com/package/flags"
        },
        {
          "@type": "CreativeWork",
          "name": "flags registry metadata",
          "url": "https://registry.npmjs.org/flags"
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
      "@id": "https://velella.sh/offing/rules/npm.package.flags.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.flags.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/flags?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/\u003c1.0.0-0. Source: flags on npm (https://www.npmjs.com/package/flags)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/flags?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "flg"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/flags?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/flags."
          }
        }
      ]
    }
  ]
}
</script>
