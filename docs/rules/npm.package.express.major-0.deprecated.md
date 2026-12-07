---
title: "express majors 0–3 are deprecated — dates, impact, migration"
description: "No longer maintained. Please upgrade to a stable version."
layout: doc
permalink: "/rules/npm.package.express.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.express.major-0.deprecated.html"
image: "/assets/og/npm.package.express.major-0.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.express.major-0.deprecated.json"
---

# express majors 0–3 are deprecated

**Deprecated.** The source gives no day. Source: [express on npm](https://www.npmjs.com/package/express).

Check a version:

```bash
offing check pkg:npm/express
```

No longer maintained. Please upgrade to a stable version.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/express` |
| Affected versions | `vers:npm/!=1.0.0-rc4\|<4.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.express.major-0.deprecated` |

## Sources

- [express on npm](https://www.npmjs.com/package/express) (accessed 2026-12-06)
- [express registry metadata](https://registry.npmjs.org/express) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.express.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.express.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.express.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.express.major-0.deprecated.html",
      "headline": "express majors 0–3 are deprecated — dates, impact, migration",
      "description": "No longer maintained. Please upgrade to a stable version.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "express majors 0–3 are deprecated",
        "identifier": "pkg:npm/express"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "express on npm",
          "url": "https://www.npmjs.com/package/express"
        },
        {
          "@type": "CreativeWork",
          "name": "express registry metadata",
          "url": "https://registry.npmjs.org/express"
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
      "@id": "https://velella.sh/offing/rules/npm.package.express.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.express.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/express?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/!=1.0.0-rc4|\u003c4.0.0-0. Source: express on npm (https://www.npmjs.com/package/express)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/express?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/express."
          }
        }
      ]
    }
  ]
}
</script>
