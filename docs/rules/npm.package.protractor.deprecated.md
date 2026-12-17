---
title: "Protractor is deprecated — dates, impact, migration"
description: "The Protractor maintainers deprecated the package and announced end-of-life for Summer 2023."
layout: doc
permalink: "/rules/npm.package.protractor.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.protractor.deprecated.html"
image: "/assets/og/npm.package.protractor.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.protractor.deprecated.json"
---

# Protractor is deprecated

**Deprecated** as of 2022-08-10. Source: [protractor package deprecation notice](https://www.npmjs.com/package/protractor).

Check a version:

```bash
offing check pkg:npm/protractor
```

The Protractor maintainers deprecated the package and announced end-of-life for Summer 2023.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/protractor` |
| Affected versions | `vers:npm/*` |
| Date from the source | 2022-08-10 |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.protractor.deprecated` |

## Sources

- [protractor package deprecation notice](https://www.npmjs.com/package/protractor) (accessed 2026-12-05)
- [protractor registry metadata](https://registry.npmjs.org/protractor/latest) (accessed 2026-12-05)
- [Angular: the decision to deprecate Protractor](https://blog.angular.dev/the-state-of-end-to-end-testing-with-angular-d175f751cb9c) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve end-to-end coverage, browser matrix, selectors, waits, authentication state, screenshots, retries, and CI artifacts.

**Steps**

1. **Select a maintained end-to-end runner.** Choose a maintained runner that supports the browsers, environments, and test capabilities the suite requires.
2. **Migrate the Protractor suite.** Translate configuration, page objects, selectors, waits, assertions, and CI commands incrementally to the selected runner.

**Verification**

- `npm run test --if-present`: Run the migrated end-to-end suite and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.protractor.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.protractor.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.protractor.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.protractor.deprecated.html",
      "headline": "Protractor is deprecated — dates, impact, migration",
      "description": "The Protractor maintainers deprecated the package and announced end-of-life for Summer 2023.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Protractor is deprecated",
        "identifier": "pkg:npm/protractor"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "protractor package deprecation notice",
          "url": "https://www.npmjs.com/package/protractor"
        },
        {
          "@type": "CreativeWork",
          "name": "protractor registry metadata",
          "url": "https://registry.npmjs.org/protractor/latest"
        },
        {
          "@type": "CreativeWork",
          "name": "Angular: the decision to deprecate Protractor",
          "url": "https://blog.angular.dev/the-state-of-end-to-end-testing-with-angular-d175f751cb9c"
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
      "@id": "https://velella.sh/offing/rules/npm.package.protractor.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.protractor.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/protractor?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2022-08-10. Affected versions: vers:npm/*. Source: protractor package deprecation notice (https://www.npmjs.com/package/protractor)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/protractor?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/protractor."
          }
        }
      ]
    }
  ]
}
</script>
