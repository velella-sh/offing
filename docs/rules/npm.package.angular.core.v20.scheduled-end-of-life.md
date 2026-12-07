---
title: "@angular/core v20 reaches end of life on 2026-11-28 — dates, impact, migration"
description: "Angular's release schedule lists v20 as LTS with \"LTS ends 2026-11-28\". LTS receives only critical fixes and security patches until that date."
layout: doc
permalink: "/rules/npm.package.angular.core.v20.scheduled-end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.angular.core.v20.scheduled-end-of-life.html"
image: "/assets/og/npm.package.angular.core.v20.scheduled-end-of-life.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/npm.package.angular.core.v20.scheduled-end-of-life.json"
---

# @angular/core v20 reaches end of life on 2026-11-28

**Scheduled end of life** as of 2026-11-28. Replacement: @angular/core@22. Source: [Angular release and support schedule](https://angular.dev/reference/releases).

Check a version:

```bash
offing check pkg:npm/%40angular/core
```

Angular's release schedule lists v20 as LTS with "LTS ends 2026-11-28". LTS receives only critical fixes and security patches until that date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40angular/core` |
| Affected versions | `vers:npm/>=20.0.0-0\|<21.0.0-0` |
| Date from the source | 2026-11-28 |
| Replacement | @angular/core@22 |
| Replacement requires | Node.js 22.22.3 or newer |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-11-28 (365 days after the last review) |
| Rule ID | `npm.package.angular.core.v20.scheduled-end-of-life` |

## Sources

- [Angular release and support schedule](https://angular.dev/reference/releases) (accessed 2026-11-28)
- [Angular Update Guide](https://angular.dev/update-guide) (accessed 2026-11-28)
- [Angular supported Node.js versions](https://angular.dev/reference/versions) (accessed 2026-11-28)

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

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@angular/platform-browser-dynamic is deprecated](npm.package.angular.platform-browser-dynamic.deprecated.html)
- [antd majors 0 are deprecated](npm.package.antd.major-0.deprecated.html)
- [@apollo/server majors 4 are deprecated](npm.package.apollo.server.major-4.deprecated.html)
- [are-we-there-yet is no longer supported](npm.package.are-we-there-yet.eol.html)
- [attr-accept majors 3 are deprecated](npm.package.attr-accept.major-3.deprecated.html)
- [auth0 majors 6 are deprecated](npm.package.auth0.major-6.deprecated.html)
- [aws-cdk majors 3 are deprecated](npm.package.aws-cdk.major-3.deprecated.html)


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
      "headline": "@angular/core v20 reaches end of life on 2026-11-28 — dates, impact, migration",
      "description": "Angular's release schedule lists v20 as LTS with \"LTS ends 2026-11-28\". LTS receives only critical fixes and security patches until that date.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "scheduled-end-of-life",
        "npm",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "@angular/core v20 reaches end of life on 2026-11-28",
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
            "text": "Scheduled end of life as of 2026-11-28. Affected versions: vers:npm/>=20.0.0-0|\u003c21.0.0-0. Source: Angular release and support schedule (https://angular.dev/reference/releases)."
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
