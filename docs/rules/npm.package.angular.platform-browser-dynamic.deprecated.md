---
title: "@angular/platform-browser-dynamic is deprecated — dates, impact, migration"
description: "@angular/platform-browser-dynamic is deprecated. Use `@angular/platform-browser` instead."
layout: doc
permalink: "/rules/npm.package.angular.platform-browser-dynamic.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.angular.platform-browser-dynamic.deprecated.html"
image: "/assets/og/npm.package.angular.platform-browser-dynamic.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.angular.platform-browser-dynamic.deprecated.json"
---

# @angular/platform-browser-dynamic is deprecated

**Deprecated.** The source gives no day. Replacement: @angular/platform-browser. Source: [@angular/platform-browser-dynamic on npm](https://www.npmjs.com/package/@angular/platform-browser-dynamic).

Check a version:

```bash
offing check pkg:npm/%40angular/platform-browser-dynamic
```

@angular/platform-browser-dynamic is deprecated. Use `@angular/platform-browser` instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40angular/platform-browser-dynamic` |
| Affected versions | `vers:npm/10.0.13\|20.1.0-next.0\|20.1.0-next.1\|20.1.0-next.2\|20.1.0-next.3\|20.1.0-rc.0\|20.1.0\|20.1.1\|20.1.2\|20.1.3\|20.1.4\|20.1.5\|20.1.6\|20.1.7\|20.1.8\|20.2.0-next.0\|20.2.0-next.1\|20.2.0-next.2\|20.2.0-next.3\|20.2.0-next.4\|20.2.0-next.5\|20.2.0-next.6\|20.2.0-rc.0\|20.2.0-rc.1\|20.2.0\|20.2.1\|20.2.2\|20.2.3\|20.2.4\|20.3.0-rc.0\|20.3.0\|20.3.1\|20.3.2\|20.3.3\|20.3.4\|20.3.5\|20.3.6\|20.3.7\|20.3.9\|20.3.10\|20.3.11\|20.3.12\|20.3.13\|20.3.14\|20.3.15\|20.3.16\|20.3.17\|20.3.18\|20.3.19\|20.3.20\|20.3.21\|20.3.22\|20.3.23\|20.3.24\|20.3.25\|20.3.26\|20.3.27\|20.3.28\|20.3.29\|20.3.30\|20.3.31\|20.3.32\|20.3.33\|20.3.34\|20.3.35\|20.3.36\|21.0.0-next.0\|21.0.0-next.1\|21.0.0-next.2\|21.0.0-next.3\|21.0.0-next.4\|21.0.0-next.5\|21.0.0-next.6\|21.0.0-next.7\|21.0.0-next.8\|21.0.0-next.9\|21.0.0-next.10\|21.0.0-rc.0\|21.0.0-rc.1\|21.0.0-rc.2\|21.0.0-rc.3\|21.0.0\|21.0.1\|21.0.2\|21.0.3\|21.0.4\|21.0.5\|21.0.6\|21.0.7\|21.0.8\|21.0.9\|21.1.0-next.0\|21.1.0-next.1\|21.1.0-next.2\|21.1.0-next.3\|21.1.0-next.4\|21.1.0-rc.0\|21.1.0\|21.1.1\|21.1.2\|21.1.3\|21.1.4\|21.1.5\|21.1.6\|21.2.0-next.0\|21.2.0-next.1\|21.2.0-next.2\|21.2.0-next.3\|21.2.0-rc.0\|21.2.0\|21.2.1\|21.2.2\|21.2.3\|21.2.4\|21.2.5\|21.2.6\|21.2.7\|21.2.8\|21.2.9\|21.2.10\|21.2.11\|21.2.12\|21.2.13\|21.2.14\|21.2.15\|21.2.16\|21.2.17\|21.2.18\|21.2.19\|21.2.20\|21.2.21\|21.2.22\|21.2.23\|21.2.24\|21.2.25\|21.2.26\|21.2.27\|22.0.0-next.0\|22.0.0-next.1\|22.0.0-next.2\|22.0.0-next.3\|22.0.0-next.4\|22.0.0-next.5\|22.0.0-next.6\|22.0.0-next.7\|22.0.0-next.8\|22.0.0-next.9\|22.0.0-next.10\|22.0.0-next.11\|22.0.0-next.12\|22.0.0-rc.0\|22.0.0-rc.1\|22.0.0-rc.2\|22.0.0-rc.3\|22.0.0\|22.0.1\|22.0.2\|22.0.3\|22.0.4\|22.0.5\|22.0.6\|22.0.7\|22.0.8\|22.1.0-next.0\|22.1.0-next.1\|22.1.0-next.2\|22.1.0-next.3\|22.1.0-next.4\|22.1.0-next.5\|22.1.0-next.6\|22.1.0-rc.0\|22.1.0\|22.1.1\|22.1.2\|22.1.3\|22.1.4\|22.1.5\|22.1.6\|22.1.7\|22.1.8\|22.2.0-next.0\|22.2.0-next.1\|22.2.0-next.2\|22.2.0-next.3\|22.2.0-next.4\|22.2.0-next.5\|22.2.0-next.6\|22.2.0-next.7\|22.2.0-rc.0\|22.2.0\|22.2.1\|22.2.2\|22.2.3\|22.2.4\|22.2.5\|22.2.6\|22.2.7\|22.3.0-next.0\|22.3.0-next.1\|22.3.0-next.2\|22.3.0-next.3\|22.3.0-next.4\|22.3.0-rc.0\|22.3.0\|22.3.2\|22.4.0-next.0` |
| Date from the source | The source gives no day |
| Replacement | @angular/platform-browser |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.angular.platform-browser-dynamic.deprecated` |

## Sources

- [@angular/platform-browser-dynamic on npm](https://www.npmjs.com/package/@angular/platform-browser-dynamic) (accessed 2026-12-06)
- [@angular/platform-browser-dynamic registry metadata](https://registry.npmjs.org/@angular%2fplatform-browser-dynamic) (accessed 2026-12-06)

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
- [antd majors 0 are deprecated](npm.package.antd.major-0.deprecated.html)
- [@apollo/server majors 4 are deprecated](npm.package.apollo.server.major-4.deprecated.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.angular.platform-browser-dynamic.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.angular.platform-browser-dynamic.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.angular.platform-browser-dynamic.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.angular.platform-browser-dynamic.deprecated.html",
      "headline": "@angular/platform-browser-dynamic is deprecated — dates, impact, migration",
      "description": "@angular/platform-browser-dynamic is deprecated. Use `@angular/platform-browser` instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@angular/platform-browser-dynamic is deprecated",
        "identifier": "pkg:npm/%40angular/platform-browser-dynamic"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@angular/platform-browser-dynamic on npm",
          "url": "https://www.npmjs.com/package/@angular/platform-browser-dynamic"
        },
        {
          "@type": "CreativeWork",
          "name": "@angular/platform-browser-dynamic registry metadata",
          "url": "https://registry.npmjs.org/@angular%2fplatform-browser-dynamic"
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
      "@id": "https://velella.sh/offing/rules/npm.package.angular.platform-browser-dynamic.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.angular.platform-browser-dynamic.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40angular/platform-browser-dynamic?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/10.0.13|20.1.0-next.0|20.1.0-next.1|20.1.0-next.2|20.1.0-next.3|20.1.0-rc.0|20.1.0|20.1.1|20.1.2|20.1.3|20.1.4|20.1.5|20.1.6|20.1.7|20.1.8|20.2.0-next.0|20.2.0-next.1|20.2.0-next.2|20.2.0-next.3|20.2.0-next.4|20.2.0-next.5|20.2.0-next.6|20.2.0-rc.0|20.2.0-rc.1|20.2.0|20.2.1|20.2.2|20.2.3|20.2.4|20.3.0-rc.0|20.3.0|20.3.1|20.3.2|20.3.3|20.3.4|20.3.5|20.3.6|20.3.7|20.3.9|20.3.10|20.3.11|20.3.12|20.3.13|20.3.14|20.3.15|20.3.16|20.3.17|20.3.18|20.3.19|20.3.20|20.3.21|20.3.22|20.3.23|20.3.24|20.3.25|20.3.26|20.3.27|20.3.28|20.3.29|20.3.30|20.3.31|20.3.32|20.3.33|20.3.34|20.3.35|20.3.36|21.0.0-next.0|21.0.0-next.1|21.0.0-next.2|21.0.0-next.3|21.0.0-next.4|21.0.0-next.5|21.0.0-next.6|21.0.0-next.7|21.0.0-next.8|21.0.0-next.9|21.0.0-next.10|21.0.0-rc.0|21.0.0-rc.1|21.0.0-rc.2|21.0.0-rc.3|21.0.0|21.0.1|21.0.2|21.0.3|21.0.4|21.0.5|21.0.6|21.0.7|21.0.8|21.0.9|21.1.0-next.0|21.1.0-next.1|21.1.0-next.2|21.1.0-next.3|21.1.0-next.4|21.1.0-rc.0|21.1.0|21.1.1|21.1.2|21.1.3|21.1.4|21.1.5|21.1.6|21.2.0-next.0|21.2.0-next.1|21.2.0-next.2|21.2.0-next.3|21.2.0-rc.0|21.2.0|21.2.1|21.2.2|21.2.3|21.2.4|21.2.5|21.2.6|21.2.7|21.2.8|21.2.9|21.2.10|21.2.11|21.2.12|21.2.13|21.2.14|21.2.15|21.2.16|21.2.17|21.2.18|21.2.19|21.2.20|21.2.21|21.2.22|21.2.23|21.2.24|21.2.25|21.2.26|21.2.27|22.0.0-next.0|22.0.0-next.1|22.0.0-next.2|22.0.0-next.3|22.0.0-next.4|22.0.0-next.5|22.0.0-next.6|22.0.0-next.7|22.0.0-next.8|22.0.0-next.9|22.0.0-next.10|22.0.0-next.11|22.0.0-next.12|22.0.0-rc.0|22.0.0-rc.1|22.0.0-rc.2|22.0.0-rc.3|22.0.0|22.0.1|22.0.2|22.0.3|22.0.4|22.0.5|22.0.6|22.0.7|22.0.8|22.1.0-next.0|22.1.0-next.1|22.1.0-next.2|22.1.0-next.3|22.1.0-next.4|22.1.0-next.5|22.1.0-next.6|22.1.0-rc.0|22.1.0|22.1.1|22.1.2|22.1.3|22.1.4|22.1.5|22.1.6|22.1.7|22.1.8|22.2.0-next.0|22.2.0-next.1|22.2.0-next.2|22.2.0-next.3|22.2.0-next.4|22.2.0-next.5|22.2.0-next.6|22.2.0-next.7|22.2.0-rc.0|22.2.0|22.2.1|22.2.2|22.2.3|22.2.4|22.2.5|22.2.6|22.2.7|22.3.0-next.0|22.3.0-next.1|22.3.0-next.2|22.3.0-next.3|22.3.0-next.4|22.3.0-rc.0|22.3.0|22.3.2|22.4.0-next.0. Source: @angular/platform-browser-dynamic on npm (https://www.npmjs.com/package/@angular/platform-browser-dynamic)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40angular/platform-browser-dynamic?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@angular/platform-browser"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40angular/platform-browser-dynamic?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40angular/platform-browser-dynamic."
          }
        }
      ]
    }
  ]
}
</script>
