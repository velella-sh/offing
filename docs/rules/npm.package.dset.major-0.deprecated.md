---
title: "dset majors 0–1 are deprecated — dates, impact, migration"
description: "Please use dset@2.1.0 or later for an important security patch"
layout: doc
permalink: "/rules/npm.package.dset.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.dset.major-0.deprecated.html"
image: "/assets/og/npm.package.dset.major-0.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.dset.major-0.deprecated.json"
---

# dset majors 0–1 are deprecated

**Deprecated.** The source gives no day. Source: [dset on npm](https://www.npmjs.com/package/dset).

Check a version:

```bash
offing check pkg:npm/dset
```

Please use dset@2.1.0 or later for an important security patch

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/dset` |
| Affected versions | `vers:npm/<2.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.dset.major-0.deprecated` |

## Sources

- [dset on npm](https://www.npmjs.com/package/dset) (accessed 2026-12-06)
- [dset registry metadata](https://registry.npmjs.org/dset) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.dset.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.dset.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.dset.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.dset.major-0.deprecated.html",
      "headline": "dset majors 0–1 are deprecated — dates, impact, migration",
      "description": "Please use dset@2.1.0 or later for an important security patch",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "dset majors 0–1 are deprecated",
        "identifier": "pkg:npm/dset"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "dset on npm",
          "url": "https://www.npmjs.com/package/dset"
        },
        {
          "@type": "CreativeWork",
          "name": "dset registry metadata",
          "url": "https://registry.npmjs.org/dset"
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
      "@id": "https://velella.sh/offing/rules/npm.package.dset.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.dset.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/dset?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/\u003c2.0.0-0. Source: dset on npm (https://www.npmjs.com/package/dset)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/dset?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/dset."
          }
        }
      ]
    }
  ]
}
</script>
