---
title: "pascal-case is deprecated — dates, impact, migration"
description: "Use `change-case`"
layout: doc
permalink: "/rules/npm.package.pascal-case.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.pascal-case.deprecated.html"
image: "/assets/og/npm.package.pascal-case.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.pascal-case.deprecated.json"
---

# pascal-case is deprecated

**Deprecated.** The source gives no day. Source: [pascal-case on npm](https://www.npmjs.com/package/pascal-case).

Check a version:

```bash
offing check pkg:npm/pascal-case
```

Use `change-case`

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/pascal-case` |
| Affected versions | `vers:npm/4.0.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.pascal-case.deprecated` |

## Sources

- [pascal-case on npm](https://www.npmjs.com/package/pascal-case) (accessed 2026-12-06)
- [pascal-case registry metadata](https://registry.npmjs.org/pascal-case) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.pascal-case.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.pascal-case.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.pascal-case.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.pascal-case.deprecated.html",
      "headline": "pascal-case is deprecated — dates, impact, migration",
      "description": "Use `change-case`",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "pascal-case is deprecated",
        "identifier": "pkg:npm/pascal-case"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "pascal-case on npm",
          "url": "https://www.npmjs.com/package/pascal-case"
        },
        {
          "@type": "CreativeWork",
          "name": "pascal-case registry metadata",
          "url": "https://registry.npmjs.org/pascal-case"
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
      "@id": "https://velella.sh/offing/rules/npm.package.pascal-case.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.pascal-case.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/pascal-case?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/4.0.0. Source: pascal-case on npm (https://www.npmjs.com/package/pascal-case)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/pascal-case?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/pascal-case."
          }
        }
      ]
    }
  ]
}
</script>
