---
title: "AWS SDK for JavaScript v2 end of support — dates, impact, migration"
description: "AWS SDK for JavaScript v2 gives 2025-09-08 as the end of support date for AWS SDK for JavaScript v2."
layout: doc
permalink: "/rules/npm.package.aws-sdk.end-of-support-2.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.aws-sdk.end-of-support-2.html"
image: "/assets/og/npm.package.aws-sdk.end-of-support-2.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/npm.package.aws-sdk.end-of-support-2.json"
---

# AWS SDK for JavaScript v2 end of support

**End of support** as of 2025-09-08. Replacement: AWS SDK for JavaScript v3. Source: [AWS SDK for JavaScript v2](https://raw.githubusercontent.com/aws/aws-sdk-js/master/README.md).

Check a version:

```bash
offing check pkg:npm/aws-sdk
```

AWS SDK for JavaScript v2 gives 2025-09-08 as the end of support date for AWS SDK for JavaScript v2.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/aws-sdk` |
| Affected versions | `vers:npm/>=2.0.0\|<3.0.0-0` |
| Date from the source | 2025-09-08 |
| Replacement | AWS SDK for JavaScript v3 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-21 by ebb-gates@35, drafted by the `platform-aws-js` importer |
| Review due | 2027-12-21 (365 days after the last review) |
| Rule ID | `npm.package.aws-sdk.end-of-support-2` |

## Sources

- [AWS SDK for JavaScript v2](https://raw.githubusercontent.com/aws/aws-sdk-js/master/README.md) (accessed 2026-12-21)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [aws-sdk is deprecated](npm.package.aws-sdk.deprecated.html)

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.aws-sdk.end-of-support-2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.aws-sdk.end-of-support-2.html",
      "url": "https://velella.sh/offing/rules/npm.package.aws-sdk.end-of-support-2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.aws-sdk.end-of-support-2.html",
      "headline": "AWS SDK for JavaScript v2 end of support — dates, impact, migration",
      "description": "AWS SDK for JavaScript v2 gives 2025-09-08 as the end of support date for AWS SDK for JavaScript v2.",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "end-of-support",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "AWS SDK for JavaScript v2 end of support",
        "identifier": "pkg:npm/aws-sdk"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AWS SDK for JavaScript v2",
          "url": "https://raw.githubusercontent.com/aws/aws-sdk-js/master/README.md"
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
      "@id": "https://velella.sh/offing/rules/npm.package.aws-sdk.end-of-support-2.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.aws-sdk.end-of-support-2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/aws-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2025-09-08. Affected versions: vers:npm/>=2.0.0|\u003c3.0.0-0. Source: AWS SDK for JavaScript v2 (https://raw.githubusercontent.com/aws/aws-sdk-js/master/README.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/aws-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "AWS SDK for JavaScript v3"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/aws-sdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/aws-sdk."
          }
        }
      ]
    }
  ]
}
</script>
