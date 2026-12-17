---
title: "sntp is deprecated — dates, impact, migration"
description: "npm states that sntp moved to @hapi/sntp and that the old distribution is no longer supported."
layout: doc
permalink: "/rules/npm.package.sntp.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.sntp.deprecated.html"
image: "/assets/og/npm.package.sntp.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.sntp.deprecated.json"
---

# sntp is deprecated

**Deprecated.** The source gives no day. Replacement: @hapi/sntp. Source: [sntp official npm registry metadata](https://registry.npmjs.org/sntp).

Check a version:

```bash
offing check pkg:npm/sntp
```

npm states that sntp moved to @hapi/sntp and that the old distribution is no longer supported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/sntp` |
| Affected versions | `vers:npm/0.0.0\|0.0.1\|0.1.0\|0.1.1\|0.1.2\|0.1.3\|0.1.4\|0.2.0\|0.2.1\|0.2.2\|0.2.3\|0.2.4\|1.0.0\|1.0.1\|1.0.2\|1.0.3\|1.0.4\|1.0.5\|1.0.6\|1.0.7\|1.0.8\|1.0.9\|2.0.0\|2.0.1\|2.0.2\|2.0.3\|2.1.0\|3.0.0\|3.0.1\|3.0.2` |
| Date from the source | The source gives no day |
| Replacement | @hapi/sntp |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.sntp.deprecated` |

## Sources

- [sntp official npm registry metadata](https://registry.npmjs.org/sntp) (accessed 2026-12-09)

## Migration

**Constraints**

- Preserve server selection, timeout behavior, clock-offset calculations, error handling, and any security-sensitive time checks.

**Steps**

1. **Replace sntp.** Move the dependency and imports from sntp to @hapi/sntp and adapt changed APIs.
2. **Verify network-time behavior.** Test successful queries, timeouts, invalid responses, and clock-offset handling with controlled fixtures.

**Verification**

- `npm run test --if-present`: Run time synchronization and repository tests when defined.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.sntp.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.sntp.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.sntp.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.sntp.deprecated.html",
      "headline": "sntp is deprecated — dates, impact, migration",
      "description": "npm states that sntp moved to @hapi/sntp and that the old distribution is no longer supported.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "sntp is deprecated",
        "identifier": "pkg:npm/sntp"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "sntp official npm registry metadata",
          "url": "https://registry.npmjs.org/sntp"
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
      "@id": "https://velella.sh/offing/rules/npm.package.sntp.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.sntp.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/sntp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.0|0.0.1|0.1.0|0.1.1|0.1.2|0.1.3|0.1.4|0.2.0|0.2.1|0.2.2|0.2.3|0.2.4|1.0.0|1.0.1|1.0.2|1.0.3|1.0.4|1.0.5|1.0.6|1.0.7|1.0.8|1.0.9|2.0.0|2.0.1|2.0.2|2.0.3|2.1.0|3.0.0|3.0.1|3.0.2. Source: sntp official npm registry metadata (https://registry.npmjs.org/sntp)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/sntp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@hapi/sntp"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/sntp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/sntp."
          }
        }
      ]
    }
  ]
}
</script>
