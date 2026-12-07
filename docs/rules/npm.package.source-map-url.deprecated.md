---
title: "source-map-url is deprecated — dates, impact, migration"
description: "The maintainer deprecated source-map-url and recommends convert-source-map for working with source map comments."
layout: doc
permalink: "/rules/npm.package.source-map-url.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html"
image: "/assets/og/npm.package.source-map-url.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.source-map-url.deprecated.json"
---

# source-map-url is deprecated

**Deprecated.** The source gives no day. Replacement: convert-source-map. Source: [source-map-url maintainer deprecation notice](https://github.com/lydell/source-map-url#deprecated).

Check a version:

```bash
offing check pkg:npm/source-map-url
```

The maintainer deprecated source-map-url and recommends convert-source-map for working with source map comments.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/source-map-url` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | convert-source-map |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.source-map-url.deprecated` |

## Sources

- [source-map-url maintainer deprecation notice](https://github.com/lydell/source-map-url#deprecated) (accessed 2026-12-05)
- [source-map-url registry metadata](https://registry.npmjs.org/source-map-url/latest) (accessed 2026-12-05)
- [source-map-url registry deprecation notice](https://www.npmjs.com/package/source-map-url) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve JavaScript and CSS comment forms, inline and external map URLs, insertion position, removal behavior, and malformed-input handling.

**Steps**

1. **Move to convert-source-map.** Replace source-map-url parsing and mutation calls with convert-source-map equivalents and explicit handling for any unsupported comment forms.

**Verification**

- `npm run test --if-present`: Run inline, external, JavaScript, CSS, malformed, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.source-map-url.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "headline": "source-map-url is deprecated — dates, impact, migration",
      "description": "The maintainer deprecated source-map-url and recommends convert-source-map for working with source map comments.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "source-map-url is deprecated",
        "identifier": "pkg:npm/source-map-url"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "source-map-url maintainer deprecation notice",
          "url": "https://github.com/lydell/source-map-url#deprecated"
        },
        {
          "@type": "CreativeWork",
          "name": "source-map-url registry metadata",
          "url": "https://registry.npmjs.org/source-map-url/latest"
        },
        {
          "@type": "CreativeWork",
          "name": "source-map-url registry deprecation notice",
          "url": "https://www.npmjs.com/package/source-map-url"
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
      "@id": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.source-map-url.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/source-map-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: source-map-url maintainer deprecation notice (https://github.com/lydell/source-map-url#deprecated)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/source-map-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "convert-source-map"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/source-map-url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/source-map-url."
          }
        }
      ]
    }
  ]
}
</script>
