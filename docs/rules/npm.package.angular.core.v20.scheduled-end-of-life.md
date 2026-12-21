---
title: "Angular 20 long-term support ended on 2026-11-28 — dates, impact, migration"
description: "Angular lists November 28, 2026 as the end of long-term support for Angular 20. The current Angular release policy lists v20 among the unsupported releases."
layout: doc
permalink: "/rules/npm.package.angular.core.v20.scheduled-end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.angular.core.v20.scheduled-end-of-life.html"
image: "/assets/og/npm.package.angular.core.v20.scheduled-end-of-life.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/npm.package.angular.core.v20.scheduled-end-of-life.json"
---

# Angular 20 long-term support ended on 2026-11-28

**End of support** as of 2026-11-28. Replacement: @angular/core@22. Source: [Angular v21 release policy and historical Angular v20 schedule](https://v21.angular.dev/reference/releases).

Check a version:

```bash
offing check pkg:npm/%40angular/core
```

Angular lists November 28, 2026 as the end of long-term support for Angular 20. The current Angular release policy lists v20 among the unsupported releases.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | low |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40angular/core` |
| Affected versions | `vers:npm/>=20.0.0-0\|<21.0.0-0` |
| Date from the source | 2026-11-28 |
| Replacement | @angular/core@22 |
| Replacement requires | Node.js 22.22.3 or newer |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-12-09 by ebb-gates@5 |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `npm.package.angular.core.v20.scheduled-end-of-life` |

## Sources

- [Angular v21 release policy and historical Angular v20 schedule](https://v21.angular.dev/reference/releases) (accessed 2026-12-09)
- [Angular release policy and current support status](https://raw.githubusercontent.com/angular/angular/main/adev/src/content/reference/releases.md) (accessed 2026-12-09)
- [Angular Update Guide](https://angular.dev/update-guide) (accessed 2026-12-09)
- [Angular supported Node.js versions](https://angular.dev/reference/versions) (accessed 2026-12-09)

## Migration

**Constraints**

- Update one major at a time. Each target major must be supported when you run ng update.
- Keep @angular/core, @angular/cli, and every other @angular/* package on the same major.

**Steps**

1. **Update to Angular v21.** Run `ng update @angular/core@21 @angular/cli@21`, then apply the v21 steps in the Angular Update Guide, including the required TypeScript and Node.js versions.
2. **Update to Angular v22.** After the v21 build and tests pass, run `ng update @angular/core@22 @angular/cli@22` and apply the v22 steps in the Angular Update Guide.
3. **Review changed Angular APIs.** Check each reported @angular/core import against the Angular Update Guide for removed, renamed, or changed APIs.

**Verification**

- `npm ls @angular/core`: Confirm that @angular/core resolves to the target major.
- `npm run build --if-present`: Build the application on the target major.
- `npm run test --if-present`: Run the unit tests when the project defines them.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.angular.core.v20.scheduled-end-of-life`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.angular.core.v20.scheduled-end-of-life.html",
      "url": "https://velella.sh/offing/rules/npm.package.angular.core.v20.scheduled-end-of-life.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.angular.core.v20.scheduled-end-of-life.html",
      "headline": "Angular 20 long-term support ended on 2026-11-28 — dates, impact, migration",
      "description": "Angular lists November 28, 2026 as the end of long-term support for Angular 20. The current Angular release policy lists v20 among the unsupported releases.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "end-of-support",
        "npm",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Angular 20 long-term support ended on 2026-11-28",
        "identifier": "pkg:npm/%40angular/core"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Angular v21 release policy and historical Angular v20 schedule",
          "url": "https://v21.angular.dev/reference/releases"
        },
        {
          "@type": "CreativeWork",
          "name": "Angular release policy and current support status",
          "url": "https://raw.githubusercontent.com/angular/angular/main/adev/src/content/reference/releases.md"
        },
        {
          "@type": "CreativeWork",
          "name": "Angular Update Guide",
          "url": "https://angular.dev/update-guide"
        },
        {
          "@type": "CreativeWork",
          "name": "Angular supported Node.js versions",
          "url": "https://angular.dev/reference/versions"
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
      "@id": "https://velella.sh/offing/rules/npm.package.angular.core.v20.scheduled-end-of-life.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.angular.core.v20.scheduled-end-of-life.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40angular/core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-11-28. Affected versions: vers:npm/>=20.0.0-0|\u003c21.0.0-0. Source: Angular v21 release policy and historical Angular v20 schedule (https://v21.angular.dev/reference/releases)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40angular/core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "@angular/core@22"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40angular/core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40angular/core."
          }
        }
      ]
    }
  ]
}
</script>
