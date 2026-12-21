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

- [@angular/animations 20 upstream LTS ended](npm.framework.angular.angular.animations.20.support.html)
- [@angular/common 20 upstream LTS ended](npm.framework.angular.angular.common.20.support.html)
- [@angular/compiler-cli 20 upstream LTS ended](npm.framework.angular.angular.compiler-cli.20.support.html)
- [@angular/compiler 20 upstream LTS ended](npm.framework.angular.angular.compiler.20.support.html)
- [@angular/elements 20 upstream LTS ended](npm.framework.angular.angular.elements.20.support.html)
- [@angular/forms 20 upstream LTS ended](npm.framework.angular.angular.forms.20.support.html)
- [@angular/language-service 20 upstream LTS ended](npm.framework.angular.angular.language-service.20.support.html)
- [@angular/localize 20 upstream LTS ended](npm.framework.angular.angular.localize.20.support.html)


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
