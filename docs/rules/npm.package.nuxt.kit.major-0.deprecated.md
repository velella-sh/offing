---
title: "@nuxt/kit majors 0 are deprecated — dates, impact, migration"
description: "Using an outdated and unsupported version of Nuxt kit! Please use latest @nuxt/kit-edge or revert this migration."
layout: doc
permalink: "/rules/npm.package.nuxt.kit.major-0.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.nuxt.kit.major-0.deprecated.html"
image: "/assets/og/npm.package.nuxt.kit.major-0.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.nuxt.kit.major-0.deprecated.json"
---

# @nuxt/kit majors 0 are deprecated

**Deprecated.** The source gives no day. Replacement: latest. Source: [@nuxt/kit on npm](https://www.npmjs.com/package/@nuxt/kit).

Check a version:

```bash
offing check pkg:npm/%40nuxt/kit
```

Using an outdated and unsupported version of Nuxt kit! Please use latest @nuxt/kit-edge or revert this migration.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40nuxt/kit` |
| Affected versions | `vers:npm/!=0.7.0-edge\|!=0.8.0-edge\|!=0.8.1-edge\|<1.0.0-0` |
| Date from the source | The source gives no day |
| Replacement | latest |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.nuxt.kit.major-0.deprecated` |

## Sources

- [@nuxt/kit on npm](https://www.npmjs.com/package/@nuxt/kit) (accessed 2026-12-06)
- [@nuxt/kit registry metadata](https://registry.npmjs.org/@nuxt%2fkit) (accessed 2026-12-06)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.nuxt.kit.major-0.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.nuxt.kit.major-0.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.nuxt.kit.major-0.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.nuxt.kit.major-0.deprecated.html",
      "headline": "@nuxt/kit majors 0 are deprecated — dates, impact, migration",
      "description": "Using an outdated and unsupported version of Nuxt kit! Please use latest @nuxt/kit-edge or revert this migration.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "@nuxt/kit majors 0 are deprecated",
        "identifier": "pkg:npm/%40nuxt/kit"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@nuxt/kit on npm",
          "url": "https://www.npmjs.com/package/@nuxt/kit"
        },
        {
          "@type": "CreativeWork",
          "name": "@nuxt/kit registry metadata",
          "url": "https://registry.npmjs.org/@nuxt%2fkit"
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
      "@id": "https://velella.sh/offing/rules/npm.package.nuxt.kit.major-0.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.nuxt.kit.major-0.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40nuxt/kit?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/!=0.7.0-edge|!=0.8.0-edge|!=0.8.1-edge|\u003c1.0.0-0. Source: @nuxt/kit on npm (https://www.npmjs.com/package/@nuxt/kit)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40nuxt/kit?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "latest"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40nuxt/kit?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40nuxt/kit."
          }
        }
      ]
    }
  ]
}
</script>
