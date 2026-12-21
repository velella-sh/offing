---
title: "domexception is deprecated — dates, impact, migration"
description: "npm directs users of domexception to the platform-native DOMException implementation."
layout: doc
permalink: "/rules/npm.package.domexception.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.domexception.deprecated.html"
image: "/assets/og/npm.package.domexception.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.domexception.deprecated.json"
---

# domexception is deprecated

**Deprecated.** The source gives no day. Replacement: Native DOMException. Source: [domexception registry deprecation notice](https://www.npmjs.com/package/domexception).

Check a version:

```bash
offing check pkg:npm/domexception
```

npm directs users of domexception to the platform-native DOMException implementation.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/domexception` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | Native DOMException |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.domexception.deprecated` |

## Sources

- [domexception registry deprecation notice](https://www.npmjs.com/package/domexception) (accessed 2026-12-06)
- [domexception registry metadata](https://registry.npmjs.org/domexception/latest) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve exception names, messages, codes where consumed, instanceof checks, serialization, and minimum-runtime support.

**Steps**

1. **Use native DOMException.** Replace domexception imports and constructors with the global DOMException implementation, then remove the dependency.

**Verification**

- `npm run test --if-present`: Run exception behavior and repository tests.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.domexception.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.domexception.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.domexception.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.domexception.deprecated.html",
      "headline": "domexception is deprecated — dates, impact, migration",
      "description": "npm directs users of domexception to the platform-native DOMException implementation.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "domexception is deprecated",
        "identifier": "pkg:npm/domexception"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "domexception registry deprecation notice",
          "url": "https://www.npmjs.com/package/domexception"
        },
        {
          "@type": "CreativeWork",
          "name": "domexception registry metadata",
          "url": "https://registry.npmjs.org/domexception/latest"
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
      "@id": "https://velella.sh/offing/rules/npm.package.domexception.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.domexception.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/domexception?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: domexception registry deprecation notice (https://www.npmjs.com/package/domexception)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/domexception?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Native DOMException"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/domexception?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/domexception."
          }
        }
      ]
    }
  ]
}
</script>
