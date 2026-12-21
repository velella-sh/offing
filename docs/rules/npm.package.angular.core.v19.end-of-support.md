---
title: "@angular/core v19 is no longer supported — dates, impact, migration"
description: "Angular's release schedule states that Angular versions v2 to v19 are no longer supported. v19 receives no fixes, including security fixes."
layout: doc
permalink: "/rules/npm.package.angular.core.v19.end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.angular.core.v19.end-of-support.html"
image: "/assets/og/npm.package.angular.core.v19.end-of-support.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.angular.core.v19.end-of-support.json"
---

# @angular/core v19 is no longer supported

**End of support** as of 2026-05-19. Replacement: @angular/core@22. Source: [Angular release schedule for v19](https://github.com/angular/angular/blob/8a7f955f0fd7484cfc23e6e3fe91453973908f1f/adev/src/content/reference/releases.md).

Check a version:

```bash
offing check pkg:npm/%40angular/core
```

Angular's release schedule states that Angular versions v2 to v19 are no longer supported. v19 receives no fixes, including security fixes.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40angular/core` |
| Affected versions | `vers:npm/>=19.0.0-0\|<20.0.0-0` |
| Date from the source | 2026-05-19 |
| Replacement | @angular/core@22 |
| Replacement requires | Node.js 22.22.3 or newer |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.angular.core.v19.end-of-support` |

## Sources

- [Angular release schedule for v19](https://github.com/angular/angular/blob/8a7f955f0fd7484cfc23e6e3fe91453973908f1f/adev/src/content/reference/releases.md) (accessed 2026-12-05)
- [Angular Update Guide](https://angular.dev/update-guide) (accessed 2026-12-05)
- [Angular supported Node.js versions](https://angular.dev/reference/versions) (accessed 2026-12-05)

## Migration

**Constraints**

- Update one major at a time. ng update accepts only a supported target major, and v20 is the only one-major target from v19.
- v20 is LTS until 2026-11-28. After that date the one-major step from v19 is no longer supported by the release policy, so follow the Angular Update Guide for the path.

**Steps**

1. **Update to Angular v20.** Run `ng update @angular/core@20 @angular/cli@20` before 2026-11-28, then apply the v20 steps in the Angular Update Guide.
2. **Update to Angular v21.** After the v20 build and tests pass, run `ng update @angular/core@21 @angular/cli@21` and apply the v21 steps in the Angular Update Guide.
3. **Update to Angular v22.** After the v21 build and tests pass, run `ng update @angular/core@22 @angular/cli@22` and apply the v22 steps in the Angular Update Guide.

**Verification**

- `npm ls @angular/core`: Confirm that @angular/core resolves to the target major.
- `npm run build --if-present`: Build the application on the target major.
- `npm run test --if-present`: Run the unit tests when the project defines them.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [Angular 20 long-term support ended on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.angular.core.v19.end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.angular.core.v19.end-of-support.html",
      "url": "https://velella.sh/offing/rules/npm.package.angular.core.v19.end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.angular.core.v19.end-of-support.html",
      "headline": "@angular/core v19 is no longer supported — dates, impact, migration",
      "description": "Angular's release schedule states that Angular versions v2 to v19 are no longer supported. v19 receives no fixes, including security fixes.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-support",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "@angular/core v19 is no longer supported",
        "identifier": "pkg:npm/%40angular/core"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Angular release schedule for v19",
          "url": "https://github.com/angular/angular/blob/8a7f955f0fd7484cfc23e6e3fe91453973908f1f/adev/src/content/reference/releases.md"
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
      "@id": "https://velella.sh/offing/rules/npm.package.angular.core.v19.end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.angular.core.v19.end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40angular/core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-05-19. Affected versions: vers:npm/>=19.0.0-0|\u003c20.0.0-0. Source: Angular release schedule for v19 (https://github.com/angular/angular/blob/8a7f955f0fd7484cfc23e6e3fe91453973908f1f/adev/src/content/reference/releases.md)."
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
