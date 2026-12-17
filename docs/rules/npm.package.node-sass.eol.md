---
title: "Node Sass is end-of-life — dates, impact, migration"
description: "Node Sass is no longer maintained and its repository has been archived."
layout: doc
permalink: "/rules/npm.package.node-sass.eol.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.node-sass.eol.html"
image: "/assets/og/npm.package.node-sass.eol.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.node-sass.eol.json"
---

# Node Sass is end-of-life

**End of life** as of 2024-07-24. Replacement: sass. Source: [Node Sass is end-of-life](https://sass-lang.com/blog/node-sass-is-end-of-life/).

Check a version:

```bash
offing check pkg:npm/node-sass
```

Node Sass is no longer maintained and its repository has been archived.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/node-sass` |
| Affected versions | `vers:npm/*` |
| Date from the source | 2024-07-24 |
| Replacement | sass |
| Evidence last seen | 2026-10-13 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.node-sass.eol` |

## Sources

- [Node Sass is end-of-life](https://sass-lang.com/blog/node-sass-is-end-of-life/) (accessed 2026-12-06)
- [node-sass npm registry deprecation message](https://registry.npmjs.org/node-sass/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve Sass include paths, importer behavior, output style, source maps, and generated CSS expected by the build.

**Steps**

1. **Replace Node Sass.** Remove node-sass and add the maintained sass package in the same dependency section.
2. **Update compiler usages.** Migrate render and renderSync imports and options to the supported Sass interface used by the project.
3. **Compare compiled output.** Review generated CSS and source maps for behaviorally relevant differences.

**Verification**

- `npm run test --if-present`: Run stylesheet and repository tests when defined.
- `npm run build --if-present`: Compile the project and its stylesheets with Sass.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [node-sass is deprecated](npm.package.node-sass.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.node-sass.eol`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.node-sass.eol.html",
      "url": "https://velella.sh/offing/rules/npm.package.node-sass.eol.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.node-sass.eol.html",
      "headline": "Node Sass is end-of-life — dates, impact, migration",
      "description": "Node Sass is no longer maintained and its repository has been archived.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Node Sass is end-of-life",
        "identifier": "pkg:npm/node-sass"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node Sass is end-of-life",
          "url": "https://sass-lang.com/blog/node-sass-is-end-of-life/"
        },
        {
          "@type": "CreativeWork",
          "name": "node-sass npm registry deprecation message",
          "url": "https://registry.npmjs.org/node-sass/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.node-sass.eol.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.node-sass.eol.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/node-sass?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-07-24. Affected versions: vers:npm/*. Source: Node Sass is end-of-life (https://sass-lang.com/blog/node-sass-is-end-of-life/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/node-sass?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "sass"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/node-sass?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/node-sass."
          }
        }
      ]
    }
  ]
}
</script>
