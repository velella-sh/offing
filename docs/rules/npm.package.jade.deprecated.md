---
title: "jade is deprecated — dates, impact, migration"
description: "npm states that Jade was renamed to Pug and directs users to the pug package."
layout: doc
permalink: "/rules/npm.package.jade.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.jade.deprecated.html"
image: "/assets/og/npm.package.jade.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.jade.deprecated.json"
---

# jade is deprecated

**Deprecated.** The source gives no day. Replacement: pug. Source: [jade official npm registry metadata](https://registry.npmjs.org/jade).

Check a version:

```bash
offing check pkg:npm/jade
```

npm states that Jade was renamed to Pug and directs users to the pug package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/jade` |
| Affected versions | `vers:npm/0.0.1\|0.0.2\|0.1.0\|0.2.0\|0.2.1\|0.2.2\|0.2.3\|0.2.4\|0.3.0\|0.4.0\|0.4.1\|0.5.0\|0.5.1\|0.5.2\|0.5.3\|0.5.4\|0.5.5\|0.5.6\|0.5.7\|0.6.0\|0.6.1\|0.6.3\|0.7.0\|0.7.1\|0.8.0\|0.8.1\|0.8.2\|0.8.3\|0.8.4\|0.8.5\|0.8.6\|0.8.7\|0.8.8\|0.8.9\|0.9.0\|0.9.1\|0.9.2\|0.9.3\|0.10.0\|0.10.1\|0.10.2\|0.10.3\|0.10.4\|0.10.5\|0.10.6\|0.10.7\|0.11.0\|0.11.1\|0.12.0\|0.12.1\|0.12.2\|0.12.3\|0.12.4\|0.13.0\|0.14.0\|0.14.1\|0.14.2\|0.15.0\|0.15.1\|0.15.2\|0.15.3\|0.15.4\|0.16.0\|0.16.1\|0.16.2\|0.16.3\|0.16.4\|0.17.0\|0.18.0\|0.19.0\|0.20.0\|0.20.1\|0.20.2\|0.20.3\|0.21.0\|0.22.0\|0.22.1\|0.23.0\|0.24.0\|0.25.0\|0.26.0\|0.26.1\|0.26.2\|0.26.3\|0.27.0\|0.27.1\|0.27.2\|0.27.3\|0.27.4\|0.27.5\|0.27.6\|0.27.7\|0.28.0\|0.28.1\|0.28.2\|0.29.0\|0.30.0\|0.31.0\|0.31.1\|0.31.2\|0.32.0\|0.33.0\|0.34.0\|0.34.1\|0.35.0\|1.0.0\|1.0.1\|1.0.2\|1.1.0\|1.1.1\|1.1.2\|1.1.3\|1.1.4\|1.1.5\|1.2.0\|1.3.0\|1.3.1\|1.4.0\|1.4.1\|1.4.2\|1.5.0\|1.6.0\|1.7.0\|1.8.0\|1.8.1\|1.8.2\|1.9.0\|1.9.1\|1.9.2\|1.10.0\|1.11.0` |
| Date from the source | The source gives no day |
| Replacement | pug |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-09 by ebb-gates@6, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.jade.deprecated` |

## Sources

- [jade official npm registry metadata](https://registry.npmjs.org/jade) (accessed 2026-12-09)

## Migration

**Constraints**

- Preserve template rendering, locals, includes, inheritance, whitespace, and generated HTML.

**Steps**

1. **Replace Jade with Pug.** Replace the jade dependency, imports, file extensions, and build integrations with pug equivalents.
2. **Compare rendered output.** Render representative templates and review generated HTML and escaping behavior for differences.

**Verification**

- `npm run test --if-present`: Run template rendering and repository tests when defined.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.jade.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.jade.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.jade.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.jade.deprecated.html",
      "headline": "jade is deprecated — dates, impact, migration",
      "description": "npm states that Jade was renamed to Pug and directs users to the pug package.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "jade is deprecated",
        "identifier": "pkg:npm/jade"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "jade official npm registry metadata",
          "url": "https://registry.npmjs.org/jade"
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
      "@id": "https://velella.sh/offing/rules/npm.package.jade.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.jade.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/jade?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.1|0.0.2|0.1.0|0.2.0|0.2.1|0.2.2|0.2.3|0.2.4|0.3.0|0.4.0|0.4.1|0.5.0|0.5.1|0.5.2|0.5.3|0.5.4|0.5.5|0.5.6|0.5.7|0.6.0|0.6.1|0.6.3|0.7.0|0.7.1|0.8.0|0.8.1|0.8.2|0.8.3|0.8.4|0.8.5|0.8.6|0.8.7|0.8.8|0.8.9|0.9.0|0.9.1|0.9.2|0.9.3|0.10.0|0.10.1|0.10.2|0.10.3|0.10.4|0.10.5|0.10.6|0.10.7|0.11.0|0.11.1|0.12.0|0.12.1|0.12.2|0.12.3|0.12.4|0.13.0|0.14.0|0.14.1|0.14.2|0.15.0|0.15.1|0.15.2|0.15.3|0.15.4|0.16.0|0.16.1|0.16.2|0.16.3|0.16.4|0.17.0|0.18.0|0.19.0|0.20.0|0.20.1|0.20.2|0.20.3|0.21.0|0.22.0|0.22.1|0.23.0|0.24.0|0.25.0|0.26.0|0.26.1|0.26.2|0.26.3|0.27.0|0.27.1|0.27.2|0.27.3|0.27.4|0.27.5|0.27.6|0.27.7|0.28.0|0.28.1|0.28.2|0.29.0|0.30.0|0.31.0|0.31.1|0.31.2|0.32.0|0.33.0|0.34.0|0.34.1|0.35.0|1.0.0|1.0.1|1.0.2|1.1.0|1.1.1|1.1.2|1.1.3|1.1.4|1.1.5|1.2.0|1.3.0|1.3.1|1.4.0|1.4.1|1.4.2|1.5.0|1.6.0|1.7.0|1.8.0|1.8.1|1.8.2|1.9.0|1.9.1|1.9.2|1.10.0|1.11.0. Source: jade official npm registry metadata (https://registry.npmjs.org/jade)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/jade?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "pug"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/jade?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/jade."
          }
        }
      ]
    }
  ]
}
</script>
