---
title: "multer majors 0–1 are deprecated — dates, impact, migration"
description: "Multer 1.x is affected by CVE-2022-24434. This is fixed in v1.4.4-lts.1 which drops support for versions of Node.js before 6. Please upgrade to at least Node.js 6 and version 1.4.4-lts.1 of Multer."
layout: doc
permalink: "/rules/npm.package.multer.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.multer.major-0.deprecated.html"
image: "/assets/og/npm.package.multer.major-0.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.multer.major-0.deprecated.json"
---

# multer majors 0–1 are deprecated

**Deprecated.** The source gives no day. Source: [multer official npm registry metadata](https://registry.npmjs.org/multer).

Check a version:

```bash
offing check pkg:npm/multer
```

Multer 1.x is affected by CVE-2022-24434. This is fixed in v1.4.4-lts.1 which drops support for versions of Node.js before 6. Please upgrade to at least Node.js 6 and version 1.4.4-lts.1 of Multer. If you need support for older versions of Node.js, we are open to accepting patches that would fix the CVE on the main 1.x release line, whilst maintaining compatibility with Node.js 0.10.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/multer` |
| Affected versions | `vers:npm/0.0.1\|0.0.2\|0.0.3\|0.0.4\|0.0.5\|0.0.6\|0.0.7\|0.1.0\|0.1.1\|0.1.2\|0.1.3\|0.1.4\|0.1.6\|0.1.7\|0.1.8\|1.0.0\|1.0.1\|1.0.2\|1.0.3\|1.0.4\|1.0.5\|1.0.6\|1.1.0\|1.2.0\|1.2.1\|1.3.0\|1.3.1\|1.4.0\|1.4.1\|1.4.2\|1.4.3\|1.4.4-lts.1\|1.4.4\|1.4.5-lts.1\|1.4.5-lts.2` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.multer.major-0.deprecated` |

## Sources

- [multer official npm registry metadata](https://registry.npmjs.org/multer) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.multer.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.multer.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.multer.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.multer.major-0.deprecated.html",
      "headline": "multer majors 0–1 are deprecated — dates, impact, migration",
      "description": "Multer 1.x is affected by CVE-2022-24434. This is fixed in v1.4.4-lts.1 which drops support for versions of Node.js before 6. Please upgrade to at least Node.js 6 and version 1.4.4-lts.1 of Multer.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "multer majors 0–1 are deprecated",
        "identifier": "pkg:npm/multer"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "multer official npm registry metadata",
          "url": "https://registry.npmjs.org/multer"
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
      "@id": "https://velella.sh/offing/rules/npm.package.multer.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.multer.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/multer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.1|0.0.2|0.0.3|0.0.4|0.0.5|0.0.6|0.0.7|0.1.0|0.1.1|0.1.2|0.1.3|0.1.4|0.1.6|0.1.7|0.1.8|1.0.0|1.0.1|1.0.2|1.0.3|1.0.4|1.0.5|1.0.6|1.1.0|1.2.0|1.2.1|1.3.0|1.3.1|1.4.0|1.4.1|1.4.2|1.4.3|1.4.4-lts.1|1.4.4|1.4.5-lts.1|1.4.5-lts.2. Source: multer official npm registry metadata (https://registry.npmjs.org/multer)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/multer?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/multer."
          }
        }
      ]
    }
  ]
}
</script>
