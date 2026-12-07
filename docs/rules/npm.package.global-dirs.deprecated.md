---
title: "global-dirs is deprecated — dates, impact, migration"
description: "Renamed to global-directory"
layout: doc
permalink: "/rules/npm.package.global-dirs.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.global-dirs.deprecated.html"
image: "/assets/og/npm.package.global-dirs.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.global-dirs.deprecated.json"
---

# global-dirs is deprecated

**Deprecated.** The source gives no day. Replacement: global-directory. Source: [global-dirs on npm](https://www.npmjs.com/package/global-dirs).

Check a version:

```bash
offing check pkg:npm/global-dirs
```

Renamed to global-directory

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/global-dirs` |
| Affected versions | `vers:npm/4.0.0` |
| Date from the source | The source gives no day |
| Replacement | global-directory |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.global-dirs.deprecated` |

## Sources

- [global-dirs on npm](https://www.npmjs.com/package/global-dirs) (accessed 2026-12-06)
- [global-dirs registry metadata](https://registry.npmjs.org/global-dirs) (accessed 2026-12-06)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [@angular/core v20 reaches end of life on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)
- [@angular/platform-browser-dynamic is deprecated](npm.package.angular.platform-browser-dynamic.deprecated.html)
- [antd majors 0 are deprecated](npm.package.antd.major-0.deprecated.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.global-dirs.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.global-dirs.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.global-dirs.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.global-dirs.deprecated.html",
      "headline": "global-dirs is deprecated — dates, impact, migration",
      "description": "Renamed to global-directory",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "global-dirs is deprecated",
        "identifier": "pkg:npm/global-dirs"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "global-dirs on npm",
          "url": "https://www.npmjs.com/package/global-dirs"
        },
        {
          "@type": "CreativeWork",
          "name": "global-dirs registry metadata",
          "url": "https://registry.npmjs.org/global-dirs"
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
      "@id": "https://velella.sh/offing/rules/npm.package.global-dirs.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.global-dirs.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/global-dirs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/4.0.0. Source: global-dirs on npm (https://www.npmjs.com/package/global-dirs)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/global-dirs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "global-directory"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/global-dirs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/global-dirs."
          }
        }
      ]
    }
  ]
}
</script>
