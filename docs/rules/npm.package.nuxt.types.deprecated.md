---
title: "@nuxt/types is deprecated — dates, impact, migration"
description: "npm marks @nuxt/types as deprecated: \"Nuxt 2 has reached EOL and is no longer actively maintained. See https://nuxt.com/blog/nuxt2-eol for more details.\""
layout: doc
permalink: "/rules/npm.package.nuxt.types.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.nuxt.types.deprecated.html"
image: "/assets/og/npm.package.nuxt.types.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.nuxt.types.deprecated.json"
---

# @nuxt/types is deprecated

**Deprecated.** The source gives no day. Replacement: Nuxt 4 with its built-in TypeScript integration. Source: [@nuxt/types on npm](https://www.npmjs.com/package/@nuxt/types).

Check a version:

```bash
offing check pkg:npm/%40nuxt/types
```

npm marks @nuxt/types as deprecated: "Nuxt 2 has reached EOL and is no longer actively maintained. See https://nuxt.com/blog/nuxt2-eol for more details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40nuxt/types` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | Nuxt 4 with its built-in TypeScript integration |
| Replacement requires | Node.js 22.0.0 or newer |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.nuxt.types.deprecated` |

## Sources

- [@nuxt/types on npm](https://www.npmjs.com/package/@nuxt/types) (accessed 2026-11-28)
- [@nuxt/types registry metadata](https://registry.npmjs.org/@nuxt%2ftypes/latest) (accessed 2026-12-05)
- [Nuxt 2 end-of-life announcement](https://nuxt.com/blog/nuxt2-eol) (accessed 2026-11-28)
- [Nuxt release roadmap](https://nuxt.com/docs/4.x/community/roadmap) (accessed 2026-11-28)
- [Nuxt 4 installation prerequisites](https://nuxt.com/docs/4.x/getting-started/installation) (accessed 2026-11-28)

## Migration

**Constraints**

- Nuxt 2 is end of life; preserve routing, data fetching, build modules, and the TypeScript coverage the project relies on while moving to Nuxt 3.

**Steps**

1. **Plan the Nuxt 3 upgrade.** Follow the Nuxt 3 migration guidance for pages, plugins, modules, and the build configuration before removing the Nuxt 2 type packages.
2. **Remove the Nuxt 2 type package.** Remove @nuxt/types once the project runs on Nuxt 3, which ships its own types.

**Verification**

- `npm run build --if-present`: Build the application on Nuxt 3 with its bundled types.
- `npm run test --if-present`: Run the application and repository tests when defined.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.nuxt.types.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.nuxt.types.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.nuxt.types.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.nuxt.types.deprecated.html",
      "headline": "@nuxt/types is deprecated — dates, impact, migration",
      "description": "npm marks @nuxt/types as deprecated: \"Nuxt 2 has reached EOL and is no longer actively maintained. See https://nuxt.com/blog/nuxt2-eol for more details.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@nuxt/types is deprecated",
        "identifier": "pkg:npm/%40nuxt/types"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@nuxt/types on npm",
          "url": "https://www.npmjs.com/package/@nuxt/types"
        },
        {
          "@type": "CreativeWork",
          "name": "@nuxt/types registry metadata",
          "url": "https://registry.npmjs.org/@nuxt%2ftypes/latest"
        },
        {
          "@type": "CreativeWork",
          "name": "Nuxt 2 end-of-life announcement",
          "url": "https://nuxt.com/blog/nuxt2-eol"
        },
        {
          "@type": "CreativeWork",
          "name": "Nuxt release roadmap",
          "url": "https://nuxt.com/docs/4.x/community/roadmap"
        },
        {
          "@type": "CreativeWork",
          "name": "Nuxt 4 installation prerequisites",
          "url": "https://nuxt.com/docs/4.x/getting-started/installation"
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
      "@id": "https://velella.sh/offing/rules/npm.package.nuxt.types.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.nuxt.types.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40nuxt/types?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: @nuxt/types on npm (https://www.npmjs.com/package/@nuxt/types)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40nuxt/types?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Nuxt 4 with its built-in TypeScript integration"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40nuxt/types?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40nuxt/types."
          }
        }
      ]
    }
  ]
}
</script>
