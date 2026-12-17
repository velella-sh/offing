---
title: "core-js majors 0–2 are deprecated — dates, impact, migration"
description: "core-js@<3.23.3 is no longer maintained and not recommended for usage due to the number of issues."
layout: doc
permalink: "/rules/npm.package.core-js.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.core-js.major-0.deprecated.html"
image: "/assets/og/npm.package.core-js.major-0.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.core-js.major-0.deprecated.json"
---

# core-js majors 0–2 are deprecated

**Deprecated.** The source gives no day. Source: [core-js official npm registry metadata](https://registry.npmjs.org/core-js).

Check a version:

```bash
offing check pkg:npm/core-js
```

core-js@&lt;3.23.3 is no longer maintained and not recommended for usage due to the number of issues. Because of the V8 engine whims, feature detection in old core-js versions could cause a slowdown up to 100x even if nothing is polyfilled. Some versions have web compatibility issues. Please, upgrade your dependencies to the actual version of core-js.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/core-js` |
| Affected versions | `vers:npm/0.0.3\|0.0.4\|0.0.5\|0.0.7\|0.0.8\|0.0.9\|0.1.1\|0.1.2\|0.1.3\|0.1.4\|0.1.5\|0.2.0\|0.2.1\|0.2.2\|0.2.3\|0.2.4\|0.2.5\|0.3.0\|0.3.1\|0.3.2\|0.3.3\|0.4.0\|0.4.1\|0.4.2\|0.4.3\|0.4.4\|0.4.5\|0.4.6\|0.4.7\|0.4.8\|0.4.9\|0.4.10\|0.5.0\|0.5.1\|0.5.2\|0.5.3\|0.5.4\|0.6.0\|0.6.1\|0.7.0\|0.7.1\|0.7.2\|0.8.0\|0.8.1\|0.8.2\|0.8.3\|0.8.4\|0.9.0\|0.9.1\|0.9.2\|0.9.3\|0.9.4\|0.9.5\|0.9.6\|0.9.7\|0.9.8\|0.9.9\|0.9.10\|0.9.11\|0.9.12\|0.9.13\|0.9.14\|0.9.15\|0.9.16\|0.9.17\|0.9.18\|1.0.0\|1.0.1\|1.1.0\|1.1.1\|1.1.2\|1.1.3\|1.1.4\|1.2.0\|1.2.1\|1.2.2\|1.2.3\|1.2.4\|1.2.5\|1.2.6\|1.2.7\|2.0.0-alpha\|2.0.0-beta\|2.0.0-beta.2\|2.0.0\|2.0.1\|2.0.2\|2.0.3\|2.1.0\|2.1.1\|2.1.2\|2.1.3\|2.1.4\|2.1.5\|2.2.0\|2.2.1\|2.2.2\|2.3.0\|2.4.0\|2.4.1\|2.5.0\|2.5.1\|2.5.2\|2.5.3\|2.5.4\|2.5.5\|2.5.6\|2.5.7\|2.6.0\|2.6.1\|2.6.2\|2.6.3\|2.6.4\|2.6.5\|2.6.6\|2.6.7\|2.6.8\|2.6.9\|2.6.10\|2.6.11\|2.6.12` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.core-js.major-0.deprecated` |

## Sources

- [core-js official npm registry metadata](https://registry.npmjs.org/core-js) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.core-js.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.core-js.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.core-js.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.core-js.major-0.deprecated.html",
      "headline": "core-js majors 0–2 are deprecated — dates, impact, migration",
      "description": "core-js@\u003c3.23.3 is no longer maintained and not recommended for usage due to the number of issues.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "core-js majors 0–2 are deprecated",
        "identifier": "pkg:npm/core-js"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "core-js official npm registry metadata",
          "url": "https://registry.npmjs.org/core-js"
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
      "@id": "https://velella.sh/offing/rules/npm.package.core-js.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.core-js.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/core-js?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.3|0.0.4|0.0.5|0.0.7|0.0.8|0.0.9|0.1.1|0.1.2|0.1.3|0.1.4|0.1.5|0.2.0|0.2.1|0.2.2|0.2.3|0.2.4|0.2.5|0.3.0|0.3.1|0.3.2|0.3.3|0.4.0|0.4.1|0.4.2|0.4.3|0.4.4|0.4.5|0.4.6|0.4.7|0.4.8|0.4.9|0.4.10|0.5.0|0.5.1|0.5.2|0.5.3|0.5.4|0.6.0|0.6.1|0.7.0|0.7.1|0.7.2|0.8.0|0.8.1|0.8.2|0.8.3|0.8.4|0.9.0|0.9.1|0.9.2|0.9.3|0.9.4|0.9.5|0.9.6|0.9.7|0.9.8|0.9.9|0.9.10|0.9.11|0.9.12|0.9.13|0.9.14|0.9.15|0.9.16|0.9.17|0.9.18|1.0.0|1.0.1|1.1.0|1.1.1|1.1.2|1.1.3|1.1.4|1.2.0|1.2.1|1.2.2|1.2.3|1.2.4|1.2.5|1.2.6|1.2.7|2.0.0-alpha|2.0.0-beta|2.0.0-beta.2|2.0.0|2.0.1|2.0.2|2.0.3|2.1.0|2.1.1|2.1.2|2.1.3|2.1.4|2.1.5|2.2.0|2.2.1|2.2.2|2.3.0|2.4.0|2.4.1|2.5.0|2.5.1|2.5.2|2.5.3|2.5.4|2.5.5|2.5.6|2.5.7|2.6.0|2.6.1|2.6.2|2.6.3|2.6.4|2.6.5|2.6.6|2.6.7|2.6.8|2.6.9|2.6.10|2.6.11|2.6.12. Source: core-js official npm registry metadata (https://registry.npmjs.org/core-js)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/core-js?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/core-js."
          }
        }
      ]
    }
  ]
}
</script>
