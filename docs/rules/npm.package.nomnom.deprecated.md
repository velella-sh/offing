---
title: "nomnom is deprecated — dates, impact, migration"
description: "npm states that nomnom is no longer supported."
layout: doc
permalink: "/rules/npm.package.nomnom.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.nomnom.deprecated.html"
image: "/assets/og/npm.package.nomnom.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.nomnom.deprecated.json"
---

# nomnom is deprecated

**Deprecated.** The source gives no day. Replacement: commander. Source: [nomnom official npm registry metadata](https://registry.npmjs.org/nomnom).

Check a version:

```bash
offing check pkg:npm/nomnom
```

npm states that nomnom is no longer supported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/nomnom` |
| Affected versions | `vers:npm/0.1.2\|0.1.3\|0.2.0\|0.3.0\|0.4.0\|0.4.1\|0.4.2\|0.4.3\|0.4.4\|0.4.6\|0.4.8\|0.5.0\|0.6.0\|0.6.1\|1.0.0\|1.5.0\|1.5.1\|1.5.2\|1.5.3\|1.6.0\|1.6.1\|1.6.2\|1.7.0\|1.8.0\|1.8.1` |
| Date from the source | The source gives no day |
| Replacement | commander |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.nomnom.deprecated` |

## Sources

- [nomnom official npm registry metadata](https://registry.npmjs.org/nomnom) (accessed 2026-12-09)
- [Nomnom README deprecation notice and recommendation](https://github.com/harthur/nomnom/blob/master/README.md) (accessed 2026-12-09)

## Migration

**Constraints**

- Preserve command names, option aliases, defaults, validation, help output, exit codes, and parsed argument shapes.

**Steps**

1. **Select a maintained CLI parser.** Choose a maintained parser that supports the commands and option semantics used by the project.
2. **Replace nomnom.** Translate command and option declarations to the selected parser, update imports, and remove nomnom.

**Verification**

- `npm run test --if-present`: Run CLI parsing, help, error-path, and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.nomnom.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.nomnom.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.nomnom.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.nomnom.deprecated.html",
      "headline": "nomnom is deprecated — dates, impact, migration",
      "description": "npm states that nomnom is no longer supported.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "nomnom is deprecated",
        "identifier": "pkg:npm/nomnom"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "nomnom official npm registry metadata",
          "url": "https://registry.npmjs.org/nomnom"
        },
        {
          "@type": "CreativeWork",
          "name": "Nomnom README deprecation notice and recommendation",
          "url": "https://github.com/harthur/nomnom/blob/master/README.md"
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
      "@id": "https://velella.sh/offing/rules/npm.package.nomnom.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.nomnom.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/nomnom?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.1.2|0.1.3|0.2.0|0.3.0|0.4.0|0.4.1|0.4.2|0.4.3|0.4.4|0.4.6|0.4.8|0.5.0|0.6.0|0.6.1|1.0.0|1.5.0|1.5.1|1.5.2|1.5.3|1.6.0|1.6.1|1.6.2|1.7.0|1.8.0|1.8.1. Source: nomnom official npm registry metadata (https://registry.npmjs.org/nomnom)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/nomnom?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "commander"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/nomnom?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/nomnom."
          }
        }
      ]
    }
  ]
}
</script>
