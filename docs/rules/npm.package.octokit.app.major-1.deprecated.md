---
title: "@octokit/app majors 1–4 are deprecated — dates, impact, migration"
description: "'@octokit/app' will be repurposed in future. Use '@octokit/auth-app' instead"
layout: doc
permalink: "/rules/npm.package.octokit.app.major-1.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.octokit.app.major-1.deprecated.html"
image: "/assets/og/npm.package.octokit.app.major-1.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.octokit.app.major-1.deprecated.json"
---

# @octokit/app majors 1–4 are deprecated

**Deprecated.** The source gives no day. Replacement: @octokit/auth-app. Source: [@octokit/app on npm](https://www.npmjs.com/package/@octokit/app).

Check a version:

```bash
offing check pkg:npm/%40octokit/app
```

'@octokit/app' will be repurposed in future. Use '@octokit/auth-app' instead

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40octokit/app` |
| Affected versions | `vers:npm/>=1.0.0\|<5.0.0-0` |
| Date from the source | The source gives no day |
| Replacement | @octokit/auth-app |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.octokit.app.major-1.deprecated` |

## Sources

- [@octokit/app on npm](https://www.npmjs.com/package/@octokit/app) (accessed 2026-12-06)
- [@octokit/app registry metadata](https://registry.npmjs.org/@octokit%2fapp) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.octokit.app.major-1.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.octokit.app.major-1.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.octokit.app.major-1.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.octokit.app.major-1.deprecated.html",
      "headline": "@octokit/app majors 1–4 are deprecated — dates, impact, migration",
      "description": "'@octokit/app' will be repurposed in future. Use '@octokit/auth-app' instead",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@octokit/app majors 1–4 are deprecated",
        "identifier": "pkg:npm/%40octokit/app"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@octokit/app on npm",
          "url": "https://www.npmjs.com/package/@octokit/app"
        },
        {
          "@type": "CreativeWork",
          "name": "@octokit/app registry metadata",
          "url": "https://registry.npmjs.org/@octokit%2fapp"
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
      "@id": "https://velella.sh/offing/rules/npm.package.octokit.app.major-1.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.octokit.app.major-1.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40octokit/app?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/>=1.0.0|\u003c5.0.0-0. Source: @octokit/app on npm (https://www.npmjs.com/package/@octokit/app)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40octokit/app?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@octokit/auth-app"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40octokit/app?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40octokit/app."
          }
        }
      ]
    }
  ]
}
</script>
