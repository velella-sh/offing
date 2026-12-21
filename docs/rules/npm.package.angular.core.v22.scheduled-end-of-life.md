---
title: "@angular/core v22 reaches end of life on 2028-06-30 — dates, impact, migration"
description: "Angular's release schedule lists v22 with \"LTS ends 2028-06\", a month-precision date. Ebb uses the last day of that month, 2028-06-30, as the deadline."
layout: doc
permalink: "/rules/npm.package.angular.core.v22.scheduled-end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.angular.core.v22.scheduled-end-of-life.html"
image: "/assets/og/npm.package.angular.core.v22.scheduled-end-of-life.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.angular.core.v22.scheduled-end-of-life.json"
---

# @angular/core v22 reaches end of life on 2028-06-30

**Scheduled end of life** as of 2028-06-30. Source: [Angular release and support schedule](https://angular.dev/reference/releases).

Check a version:

```bash
offing check pkg:npm/%40angular/core
```

Angular's release schedule lists v22 with "LTS ends 2028-06", a month-precision date. Ebb uses the last day of that month, 2028-06-30, as the deadline. LTS receives only critical fixes and security patches until the end of that month.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40angular/core` |
| Affected versions | `vers:npm/>=22.0.0-0\|<23.0.0-0` |
| Date from the source | 2028-06-30 |
| Evidence last seen | 2026-10-24 |
| Reviewed | 2026-12-06 by arminazimi |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.angular.core.v22.scheduled-end-of-life` |

## Sources

- [Angular release and support schedule](https://angular.dev/reference/releases) (accessed 2026-12-06)
- [Angular Update Guide](https://angular.dev/update-guide) (accessed 2026-10-24)

## Migration

**Constraints**

- Update one major at a time. Each target major must be supported when you run ng update.
- Keep @angular/core, @angular/cli, and every other @angular/* package on the same major.

**Steps**

1. **Plan the update to the next Angular major.** When a newer major than v22 is published, run `ng update @angular/core@<major> @angular/cli@<major>` for it and apply its steps in the Angular Update Guide.
2. **Review changed Angular APIs.** Check each reported @angular/core import against the Angular Update Guide for removed, renamed, or changed APIs.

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
- [Angular 20 long-term support ended on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.angular.core.v22.scheduled-end-of-life`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.angular.core.v22.scheduled-end-of-life.html",
      "url": "https://velella.sh/offing/rules/npm.package.angular.core.v22.scheduled-end-of-life.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.angular.core.v22.scheduled-end-of-life.html",
      "headline": "@angular/core v22 reaches end of life on 2028-06-30 — dates, impact, migration",
      "description": "Angular's release schedule lists v22 with \"LTS ends 2028-06\", a month-precision date. Ebb uses the last day of that month, 2028-06-30, as the deadline.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "npm",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "@angular/core v22 reaches end of life on 2028-06-30",
        "identifier": "pkg:npm/%40angular/core"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Angular release and support schedule",
          "url": "https://angular.dev/reference/releases"
        },
        {
          "@type": "CreativeWork",
          "name": "Angular Update Guide",
          "url": "https://angular.dev/update-guide"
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
      "@id": "https://velella.sh/offing/rules/npm.package.angular.core.v22.scheduled-end-of-life.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.angular.core.v22.scheduled-end-of-life.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40angular/core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-06-30. Affected versions: vers:npm/>=22.0.0-0|\u003c23.0.0-0. Source: Angular release and support schedule (https://angular.dev/reference/releases)."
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
