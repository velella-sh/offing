---
title: "aws-sdk is deprecated — dates, impact, migration"
description: "The AWS SDK for JavaScript (v2) has reached end-of-support, and no longer receives updates. Please migrate your code to use AWS SDK for JavaScript (v3). More info https://a.co/cUPnyil"
layout: doc
permalink: "/rules/npm.package.aws-sdk.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.aws-sdk.deprecated.html"
image: "/assets/og/npm.package.aws-sdk.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.aws-sdk.deprecated.json"
---

# aws-sdk is deprecated

**Deprecated.** The source gives no day. Source: [aws-sdk on npm](https://www.npmjs.com/package/aws-sdk).

Check a version:

```bash
offing check pkg:npm/aws-sdk
```

The AWS SDK for JavaScript (v2) has reached end-of-support, and no longer receives updates. Please migrate your code to use AWS SDK for JavaScript (v3). More info https://a.co/cUPnyil

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/aws-sdk` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.aws-sdk.deprecated` |

## Sources

- [aws-sdk on npm](https://www.npmjs.com/package/aws-sdk) (accessed 2026-12-06)
- [aws-sdk registry metadata](https://registry.npmjs.org/aws-sdk) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.aws-sdk.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.aws-sdk.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.aws-sdk.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.aws-sdk.deprecated.html",
      "headline": "aws-sdk is deprecated — dates, impact, migration",
      "description": "The AWS SDK for JavaScript (v2) has reached end-of-support, and no longer receives updates. Please migrate your code to use AWS SDK for JavaScript (v3). More info https://a.co/cUPnyil",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "aws-sdk is deprecated",
        "identifier": "pkg:npm/aws-sdk"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "aws-sdk on npm",
          "url": "https://www.npmjs.com/package/aws-sdk"
        },
        {
          "@type": "CreativeWork",
          "name": "aws-sdk registry metadata",
          "url": "https://registry.npmjs.org/aws-sdk"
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
      "@id": "https://velella.sh/offing/rules/npm.package.aws-sdk.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.aws-sdk.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/aws-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: aws-sdk on npm (https://www.npmjs.com/package/aws-sdk)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/aws-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/aws-sdk."
          }
        }
      ]
    }
  ]
}
</script>
