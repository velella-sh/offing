---
title: "tslint is deprecated — dates, impact, migration"
description: "npm marks tslint as deprecated: \"TSLint has been deprecated in favor of ESLint. Please see https://github.com/palantir/tslint/issues/4534 for more information.\""
layout: doc
permalink: "/rules/npm.package.tslint.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.tslint.deprecated.html"
image: "/assets/og/npm.package.tslint.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.tslint.deprecated.json"
---

# tslint is deprecated

**Deprecated** as of 2020-01-21. Replacement: ESLint with typescript-eslint. Source: [tslint on npm](https://www.npmjs.com/package/tslint).

Check a version:

```bash
offing check pkg:npm/tslint
```

npm marks tslint as deprecated: "TSLint has been deprecated in favor of ESLint. Please see https://github.com/palantir/tslint/issues/4534 for more information."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/tslint` |
| Affected versions | `vers:npm/6.0.0\|6.1.0\|6.1.1\|6.1.2\|6.1.3` |
| Date from the source | 2020-01-21 |
| Replacement | ESLint with typescript-eslint |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.tslint.deprecated` |

## Sources

- [tslint on npm](https://www.npmjs.com/package/tslint) (accessed 2026-12-05)
- [tslint version metadata](https://registry.npmjs.org/tslint) (accessed 2026-12-05)
- [TSLint 6.0.0 release and npm deprecation notice](https://github.com/palantir/tslint/releases/tag/6.0.0) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve the enforced rule set and any custom rules; map each TSLint rule to its typescript-eslint or ESLint equivalent.

**Steps**

1. **Replace TSLint with ESLint.** Replace tslint with eslint and typescript-eslint in dependencies and scripts, and port the rules from tslint.json to the ESLint configuration.
2. **Port custom rules and disables.** Convert `tslint:disable` comments and any custom TSLint rules to their ESLint equivalents.

**Verification**

- `npm run lint --if-present`: Run the new linter on the project and compare the findings.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.tslint.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.tslint.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.tslint.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.tslint.deprecated.html",
      "headline": "tslint is deprecated — dates, impact, migration",
      "description": "npm marks tslint as deprecated: \"TSLint has been deprecated in favor of ESLint. Please see https://github.com/palantir/tslint/issues/4534 for more information.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "tslint is deprecated",
        "identifier": "pkg:npm/tslint"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "tslint on npm",
          "url": "https://www.npmjs.com/package/tslint"
        },
        {
          "@type": "CreativeWork",
          "name": "tslint version metadata",
          "url": "https://registry.npmjs.org/tslint"
        },
        {
          "@type": "CreativeWork",
          "name": "TSLint 6.0.0 release and npm deprecation notice",
          "url": "https://github.com/palantir/tslint/releases/tag/6.0.0"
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
      "@id": "https://velella.sh/offing/rules/npm.package.tslint.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.tslint.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/tslint?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2020-01-21. Affected versions: vers:npm/6.0.0|6.1.0|6.1.1|6.1.2|6.1.3. Source: tslint on npm (https://www.npmjs.com/package/tslint)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/tslint?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "ESLint with typescript-eslint"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/tslint?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/tslint."
          }
        }
      ]
    }
  ]
}
</script>
