---
title: "whatwg-encoding is deprecated — dates, impact, migration"
description: "Use @exodus/bytes instead for a more spec-conformant and faster implementation"
layout: doc
permalink: "/rules/npm.package.whatwg-encoding.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.whatwg-encoding.deprecated.html"
image: "/assets/og/npm.package.whatwg-encoding.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.whatwg-encoding.deprecated.json"
---

# whatwg-encoding is deprecated

**Deprecated.** The source gives no day. Replacement: @exodus/bytes. Source: [whatwg-encoding official npm registry metadata](https://registry.npmjs.org/whatwg-encoding).

Check a version:

```bash
offing check pkg:npm/whatwg-encoding
```

Use @exodus/bytes instead for a more spec-conformant and faster implementation

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/whatwg-encoding` |
| Affected versions | `vers:npm/1.0.0\|1.0.1\|1.0.2\|1.0.3\|1.0.4\|1.0.5\|2.0.0\|3.0.0\|3.1.0\|3.1.1` |
| Date from the source | The source gives no day |
| Replacement | @exodus/bytes |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.whatwg-encoding.deprecated` |

## Sources

- [whatwg-encoding official npm registry metadata](https://registry.npmjs.org/whatwg-encoding) (accessed 2026-12-09)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.whatwg-encoding.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.whatwg-encoding.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.whatwg-encoding.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.whatwg-encoding.deprecated.html",
      "headline": "whatwg-encoding is deprecated — dates, impact, migration",
      "description": "Use @exodus/bytes instead for a more spec-conformant and faster implementation",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "whatwg-encoding is deprecated",
        "identifier": "pkg:npm/whatwg-encoding"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "whatwg-encoding official npm registry metadata",
          "url": "https://registry.npmjs.org/whatwg-encoding"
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
      "@id": "https://velella.sh/offing/rules/npm.package.whatwg-encoding.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.whatwg-encoding.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/whatwg-encoding?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/1.0.0|1.0.1|1.0.2|1.0.3|1.0.4|1.0.5|2.0.0|3.0.0|3.1.0|3.1.1. Source: whatwg-encoding official npm registry metadata (https://registry.npmjs.org/whatwg-encoding)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/whatwg-encoding?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@exodus/bytes"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/whatwg-encoding?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/whatwg-encoding."
          }
        }
      ]
    }
  ]
}
</script>
