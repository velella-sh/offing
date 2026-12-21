---
title: "protobufjs < 7 no longer receives security support — dates, impact, migration"
description: "The protobufjs security policy marks < 7 as unsupported."
layout: doc
permalink: "/rules/npm.package.protobufjs.security-before-7.0.0.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.protobufjs.security-before-7.0.0.html"
image: "/assets/og/npm.package.protobufjs.security-before-7.0.0.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/npm.package.protobufjs.security-before-7.0.0.json"
---

# protobufjs &lt; 7 no longer receives security support

**End of support.** The source gives no day. Source: [protobufjs security policy](https://raw.githubusercontent.com/protobufjs/protobuf.js/798b4c942cca81a7ae0a2694f28ecd2985d386c9/SECURITY.md).

Check a version:

```bash
offing check pkg:npm/protobufjs
```

The protobufjs security policy marks &lt; 7 as unsupported.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/protobufjs` |
| Affected versions | `vers:npm/<7.0.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@33, drafted by the `security-md-lines` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `npm.package.protobufjs.security-before-7.0.0` |

## Sources

- [protobufjs security policy](https://raw.githubusercontent.com/protobufjs/protobuf.js/798b4c942cca81a7ae0a2694f28ecd2985d386c9/SECURITY.md) (accessed 2026-12-20)

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.protobufjs.security-before-7.0.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.protobufjs.security-before-7.0.0.html",
      "url": "https://velella.sh/offing/rules/npm.package.protobufjs.security-before-7.0.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.protobufjs.security-before-7.0.0.html",
      "headline": "protobufjs \u003c 7 no longer receives security support — dates, impact, migration",
      "description": "The protobufjs security policy marks \u003c 7 as unsupported.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "protobufjs \u003c 7 no longer receives security support",
        "identifier": "pkg:npm/protobufjs"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "protobufjs security policy",
          "url": "https://raw.githubusercontent.com/protobufjs/protobuf.js/798b4c942cca81a7ae0a2694f28ecd2985d386c9/SECURITY.md"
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
      "@id": "https://velella.sh/offing/rules/npm.package.protobufjs.security-before-7.0.0.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.protobufjs.security-before-7.0.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/protobufjs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:npm/\u003c7.0.0. Source: protobufjs security policy (https://raw.githubusercontent.com/protobufjs/protobuf.js/798b4c942cca81a7ae0a2694f28ecd2985d386c9/SECURITY.md)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/protobufjs?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/protobufjs."
          }
        }
      ]
    }
  ]
}
</script>
