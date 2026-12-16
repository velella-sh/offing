---
title: "Published ESLint 9 versions are deprecated — dates, impact, migration"
description: "npm marks the listed ESLint 9 versions as no longer supported and links to the ESLint support policy."
layout: doc
permalink: "/rules/npm.package.eslint-9.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.eslint-9.deprecated.html"
image: "/assets/og/npm.package.eslint-9.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.eslint-9.deprecated.json"
---

# Published ESLint 9 versions are deprecated

**Deprecated** as of 2026-08-06. Source: [Official npm registry deprecation flags for ESLint](https://registry.npmjs.org/eslint).

Check a version:

```bash
offing check pkg:npm/eslint
```

npm marks the listed ESLint 9 versions as no longer supported and links to the ESLint support policy.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/eslint` |
| Affected versions | `vers:npm/9.0.0\|9.1.0\|9.1.1\|9.2.0\|9.3.0\|9.4.0\|9.5.0\|9.6.0\|9.7.0\|9.8.0\|9.9.0\|9.9.1\|9.10.0\|9.11.0\|9.11.1\|9.12.0\|9.13.0\|9.14.0\|9.15.0\|9.16.0\|9.17.0\|9.18.0\|9.19.0\|9.20.0\|9.20.1\|9.21.0\|9.22.0\|9.23.0\|9.24.0\|9.25.0\|9.25.1\|9.26.0\|9.27.0\|9.28.0\|9.29.0\|9.30.0\|9.30.1\|9.31.0\|9.32.0\|9.33.0\|9.34.0\|9.35.0\|9.36.0\|9.37.0\|9.38.0\|9.39.0\|9.39.1\|9.39.2\|9.39.3\|9.39.4\|9.39.5` |
| Date from the source | 2026-08-06 |
| Replacement requires | Node.js 20.19.0 or newer |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.eslint-9.deprecated` |

## Sources

- [Official npm registry deprecation flags for ESLint](https://registry.npmjs.org/eslint) (accessed 2026-12-05)
- [ESLint v9-to-v10 migration guide](https://github.com/eslint/eslint/blob/v10.16.0/docs/src/use/migrate-to-10.0.0.md) (accessed 2026-12-05)
- [ESLint version support: v9 end of life](https://eslint.org/version-support/) (accessed 2026-12-05)
- [ESLint release procedure: npm deprecation at end of life](https://eslint.org/docs/latest/maintain/manage-releases) (accessed 2026-12-05)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [eslint majors 0–9 are deprecated](npm.package.eslint.major-0.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.eslint-9.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.eslint-9.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.eslint-9.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.eslint-9.deprecated.html",
      "headline": "Published ESLint 9 versions are deprecated — dates, impact, migration",
      "description": "npm marks the listed ESLint 9 versions as no longer supported and links to the ESLint support policy.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Published ESLint 9 versions are deprecated",
        "identifier": "pkg:npm/eslint"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Official npm registry deprecation flags for ESLint",
          "url": "https://registry.npmjs.org/eslint"
        },
        {
          "@type": "CreativeWork",
          "name": "ESLint v9-to-v10 migration guide",
          "url": "https://github.com/eslint/eslint/blob/v10.16.0/docs/src/use/migrate-to-10.0.0.md"
        },
        {
          "@type": "CreativeWork",
          "name": "ESLint version support: v9 end of life",
          "url": "https://eslint.org/version-support/"
        },
        {
          "@type": "CreativeWork",
          "name": "ESLint release procedure: npm deprecation at end of life",
          "url": "https://eslint.org/docs/latest/maintain/manage-releases"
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
      "@id": "https://velella.sh/offing/rules/npm.package.eslint-9.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.eslint-9.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/eslint?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2026-08-06. Affected versions: vers:npm/9.0.0|9.1.0|9.1.1|9.2.0|9.3.0|9.4.0|9.5.0|9.6.0|9.7.0|9.8.0|9.9.0|9.9.1|9.10.0|9.11.0|9.11.1|9.12.0|9.13.0|9.14.0|9.15.0|9.16.0|9.17.0|9.18.0|9.19.0|9.20.0|9.20.1|9.21.0|9.22.0|9.23.0|9.24.0|9.25.0|9.25.1|9.26.0|9.27.0|9.28.0|9.29.0|9.30.0|9.30.1|9.31.0|9.32.0|9.33.0|9.34.0|9.35.0|9.36.0|9.37.0|9.38.0|9.39.0|9.39.1|9.39.2|9.39.3|9.39.4|9.39.5. Source: Official npm registry deprecation flags for ESLint (https://registry.npmjs.org/eslint)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/eslint?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/eslint."
          }
        }
      ]
    }
  ]
}
</script>
