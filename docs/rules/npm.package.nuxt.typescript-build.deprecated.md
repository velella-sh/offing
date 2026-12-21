---
title: "@nuxt/typescript-build is deprecated — dates, impact, migration"
description: "npm marks @nuxt/typescript-build as deprecated: \"Nuxt 2 has reached EOL and is no longer actively maintained. See https://nuxt.com/blog/nuxt2-eol for more details.\""
layout: doc
permalink: "/rules/npm.package.nuxt.typescript-build.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.nuxt.typescript-build.deprecated.html"
image: "/assets/og/npm.package.nuxt.typescript-build.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.nuxt.typescript-build.deprecated.json"
---

# @nuxt/typescript-build is deprecated

**Deprecated.** The source gives no day. Replacement: Nuxt 4 with its built-in TypeScript integration. Source: [@nuxt/typescript-build on npm](https://www.npmjs.com/package/@nuxt/typescript-build).

Check a version:

```bash
offing check pkg:npm/%40nuxt/typescript-build
```

npm marks @nuxt/typescript-build as deprecated: "Nuxt 2 has reached EOL and is no longer actively maintained. See https://nuxt.com/blog/nuxt2-eol for more details."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40nuxt/typescript-build` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | Nuxt 4 with its built-in TypeScript integration |
| Replacement requires | Node.js 22.0.0 or newer |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.nuxt.typescript-build.deprecated` |

## Sources

- [@nuxt/typescript-build on npm](https://www.npmjs.com/package/@nuxt/typescript-build) (accessed 2026-11-28)
- [@nuxt/typescript-build registry metadata](https://registry.npmjs.org/@nuxt%2ftypescript-build/latest) (accessed 2026-12-05)
- [Nuxt 2 end-of-life announcement](https://nuxt.com/blog/nuxt2-eol) (accessed 2026-11-28)
- [Nuxt release roadmap](https://nuxt.com/docs/4.x/community/roadmap) (accessed 2026-11-28)
- [Nuxt 4 installation prerequisites](https://nuxt.com/docs/4.x/getting-started/installation) (accessed 2026-11-28)

## Migration

**Constraints**

- Preserve TypeScript compilation, type checking, and the build-module behavior the project depends on.

**Steps**

1. **Plan the Nuxt 3 upgrade.** Follow the Nuxt 3 migration guidance for build modules and TypeScript configuration before removing the module.
2. **Drop the TypeScript build module.** Remove @nuxt/typescript-build from buildModules and the project dependencies; Nuxt 3 compiles and type-checks TypeScript without a build module.

**Verification**

- `npm run build --if-present`: Build the Nuxt 3 application with its built-in TypeScript support.
- `npm run test --if-present`: Run the application and repository tests when defined.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.nuxt.typescript-build.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.nuxt.typescript-build.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.nuxt.typescript-build.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.nuxt.typescript-build.deprecated.html",
      "headline": "@nuxt/typescript-build is deprecated — dates, impact, migration",
      "description": "npm marks @nuxt/typescript-build as deprecated: \"Nuxt 2 has reached EOL and is no longer actively maintained. See https://nuxt.com/blog/nuxt2-eol for more details.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@nuxt/typescript-build is deprecated",
        "identifier": "pkg:npm/%40nuxt/typescript-build"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@nuxt/typescript-build on npm",
          "url": "https://www.npmjs.com/package/@nuxt/typescript-build"
        },
        {
          "@type": "CreativeWork",
          "name": "@nuxt/typescript-build registry metadata",
          "url": "https://registry.npmjs.org/@nuxt%2ftypescript-build/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.nuxt.typescript-build.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.nuxt.typescript-build.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40nuxt/typescript-build?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: @nuxt/typescript-build on npm (https://www.npmjs.com/package/@nuxt/typescript-build)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40nuxt/typescript-build?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Nuxt 4 with its built-in TypeScript integration"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40nuxt/typescript-build?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40nuxt/typescript-build."
          }
        }
      ]
    }
  ]
}
</script>
