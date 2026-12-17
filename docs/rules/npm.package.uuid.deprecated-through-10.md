---
title: "uuid 10 and earlier are deprecated — dates, impact, migration"
description: "npm marks uuid releases through 10.0.0 deprecated. The notice says uuid 10 and earlier no longer receive support."
layout: doc
permalink: "/rules/npm.package.uuid.deprecated-through-10.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.uuid.deprecated-through-10.html"
image: "/assets/og/npm.package.uuid.deprecated-through-10.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/npm.package.uuid.deprecated-through-10.json"
---

# uuid 10 and earlier are deprecated

**Deprecated.** The source gives no day. Replacement: Use the latest uuid release for ESM or uuid 11 for CommonJS, as directed by the npm notice.. Source: [npm registry: uuid@10.0.0](https://registry.npmjs.org/uuid/10.0.0).

Check a version:

```bash
offing check pkg:npm/uuid
```

npm marks uuid releases through 10.0.0 deprecated. The notice says uuid 10 and earlier no longer receive support.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/uuid` |
| Affected versions | `vers:npm/<=10.0.0` |
| Date from the source | The source gives no day |
| Replacement | Use the latest uuid release for ESM or uuid 11 for CommonJS, as directed by the npm notice. |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `npm.package.uuid.deprecated-through-10` |

## Sources

- [npm registry: uuid@10.0.0](https://registry.npmjs.org/uuid/10.0.0) (accessed 2026-12-05)
- [npm registry: uuid package metadata and per-version deprecation flags](https://registry.npmjs.org/uuid) (accessed 2026-12-05)
- [uuid package support for ESM and CommonJS](https://github.com/uuidjs/uuid/blob/v14.0.3/README.md) (accessed 2026-12-05)
- [uuid 11 usage with CommonJS](https://github.com/uuidjs/uuid/blob/v11.1.0/README.md) (accessed 2026-12-05)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.uuid.deprecated-through-10`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.uuid.deprecated-through-10.html",
      "url": "https://velella.sh/offing/rules/npm.package.uuid.deprecated-through-10.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.uuid.deprecated-through-10.html",
      "headline": "uuid 10 and earlier are deprecated — dates, impact, migration",
      "description": "npm marks uuid releases through 10.0.0 deprecated. The notice says uuid 10 and earlier no longer receive support.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "uuid 10 and earlier are deprecated",
        "identifier": "pkg:npm/uuid"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "npm registry: uuid@10.0.0",
          "url": "https://registry.npmjs.org/uuid/10.0.0"
        },
        {
          "@type": "CreativeWork",
          "name": "npm registry: uuid package metadata and per-version deprecation flags",
          "url": "https://registry.npmjs.org/uuid"
        },
        {
          "@type": "CreativeWork",
          "name": "uuid package support for ESM and CommonJS",
          "url": "https://github.com/uuidjs/uuid/blob/v14.0.3/README.md"
        },
        {
          "@type": "CreativeWork",
          "name": "uuid 11 usage with CommonJS",
          "url": "https://github.com/uuidjs/uuid/blob/v11.1.0/README.md"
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
      "@id": "https://velella.sh/offing/rules/npm.package.uuid.deprecated-through-10.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.uuid.deprecated-through-10.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/\u003c=10.0.0. Source: npm registry: uuid@10.0.0 (https://registry.npmjs.org/uuid/10.0.0)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use the latest uuid release for ESM or uuid 11 for CommonJS, as directed by the npm notice."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/uuid?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/uuid."
          }
        }
      ]
    }
  ]
}
</script>
