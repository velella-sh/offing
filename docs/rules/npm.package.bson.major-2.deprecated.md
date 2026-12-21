---
title: "bson majors 2–3 are deprecated — dates, impact, migration"
description: "Fixed a critical issue with BSON serialization documented in CVE-2019-2391, see https://bit.ly/2KcpXdo for more details"
layout: doc
permalink: "/rules/npm.package.bson.major-2.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.bson.major-2.deprecated.html"
image: "/assets/og/npm.package.bson.major-2.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.bson.major-2.deprecated.json"
---

# bson majors 2–3 are deprecated

**Deprecated.** The source gives no day. Source: [bson on npm](https://www.npmjs.com/package/bson).

Check a version:

```bash
offing check pkg:npm/bson
```

Fixed a critical issue with BSON serialization documented in CVE-2019-2391, see https://bit.ly/2KcpXdo for more details

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/bson` |
| Affected versions | `vers:npm/>=2.0.0\|<4.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by antigravity-agent, drafted by the `npm-deprecated-versions` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.bson.major-2.deprecated` |

## Sources

- [bson on npm](https://www.npmjs.com/package/bson) (accessed 2026-12-06)
- [bson registry metadata](https://registry.npmjs.org/bson) (accessed 2026-12-06)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [bson major 0 is deprecated](npm.package.bson.major-0.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.bson.major-2.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.bson.major-2.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.bson.major-2.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.bson.major-2.deprecated.html",
      "headline": "bson majors 2–3 are deprecated — dates, impact, migration",
      "description": "Fixed a critical issue with BSON serialization documented in CVE-2019-2391, see https://bit.ly/2KcpXdo for more details",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "bson majors 2–3 are deprecated",
        "identifier": "pkg:npm/bson"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "bson on npm",
          "url": "https://www.npmjs.com/package/bson"
        },
        {
          "@type": "CreativeWork",
          "name": "bson registry metadata",
          "url": "https://registry.npmjs.org/bson"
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
      "@id": "https://velella.sh/offing/rules/npm.package.bson.major-2.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.bson.major-2.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/bson?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/>=2.0.0|\u003c4.0.0-0. Source: bson on npm (https://www.npmjs.com/package/bson)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/bson?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/bson."
          }
        }
      ]
    }
  ]
}
</script>
