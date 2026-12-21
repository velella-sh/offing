---
title: "eslint-plugin-nuxt is deprecated — dates, impact, migration"
description: "npm marks eslint-plugin-nuxt as deprecated: \"eslint-plugin-nuxt was built for Nuxt 2. Use @nuxt/eslint-plugin instead: https://eslint.nuxt.com/packages/plugin\""
layout: doc
permalink: "/rules/npm.package.eslint-plugin-nuxt.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.eslint-plugin-nuxt.deprecated.html"
image: "/assets/og/npm.package.eslint-plugin-nuxt.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.eslint-plugin-nuxt.deprecated.json"
---

# eslint-plugin-nuxt is deprecated

**Deprecated.** The source gives no day. Replacement: @nuxt/eslint-plugin. Source: [eslint-plugin-nuxt official npm registry metadata](https://registry.npmjs.org/eslint-plugin-nuxt).

Check a version:

```bash
offing check pkg:npm/eslint-plugin-nuxt
```

npm marks eslint-plugin-nuxt as deprecated: "eslint-plugin-nuxt was built for Nuxt 2. Use @nuxt/eslint-plugin instead: https://eslint.nuxt.com/packages/plugin"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/eslint-plugin-nuxt` |
| Affected versions | `vers:npm/0.0.0\|0.1.0\|0.1.1\|0.1.2\|0.1.3\|0.2.0\|0.3.0\|0.4.0\|0.4.2\|0.4.3\|0.5.0\|0.5.1\|0.5.2\|1.0.0\|2.0.0\|3.0.0\|3.1.0\|3.2.0\|4.0.0` |
| Date from the source | The source gives no day |
| Replacement | @nuxt/eslint-plugin |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.eslint-plugin-nuxt.deprecated` |

## Sources

- [eslint-plugin-nuxt official npm registry metadata](https://registry.npmjs.org/eslint-plugin-nuxt) (accessed 2026-12-19)

## Migration

**Constraints**

- Keep the Nuxt-specific lint rules and options the project currently enables.

**Steps**

1. **Replace the plugin package.** Replace eslint-plugin-nuxt with @nuxt/eslint-plugin in devDependencies and in the ESLint configuration.
2. **Port the enabled rules.** Move the enabled Nuxt rules and their options into the configuration shape the new plugin expects.

**Verification**

- `npm run lint --if-present`: Run the linter with the new plugin and compare the findings.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.eslint-plugin-nuxt.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.eslint-plugin-nuxt.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.eslint-plugin-nuxt.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.eslint-plugin-nuxt.deprecated.html",
      "headline": "eslint-plugin-nuxt is deprecated — dates, impact, migration",
      "description": "npm marks eslint-plugin-nuxt as deprecated: \"eslint-plugin-nuxt was built for Nuxt 2. Use @nuxt/eslint-plugin instead: https://eslint.nuxt.com/packages/plugin\"",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "eslint-plugin-nuxt is deprecated",
        "identifier": "pkg:npm/eslint-plugin-nuxt"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "eslint-plugin-nuxt official npm registry metadata",
          "url": "https://registry.npmjs.org/eslint-plugin-nuxt"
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
      "@id": "https://velella.sh/offing/rules/npm.package.eslint-plugin-nuxt.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.eslint-plugin-nuxt.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/eslint-plugin-nuxt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.0|0.1.0|0.1.1|0.1.2|0.1.3|0.2.0|0.3.0|0.4.0|0.4.2|0.4.3|0.5.0|0.5.1|0.5.2|1.0.0|2.0.0|3.0.0|3.1.0|3.2.0|4.0.0. Source: eslint-plugin-nuxt official npm registry metadata (https://registry.npmjs.org/eslint-plugin-nuxt)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/eslint-plugin-nuxt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@nuxt/eslint-plugin"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/eslint-plugin-nuxt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/eslint-plugin-nuxt."
          }
        }
      ]
    }
  ]
}
</script>
