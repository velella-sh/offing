---
title: "karma-phantomjs-launcher is deprecated — dates, impact, migration"
description: "npm states that PhantomJS development stopped and recommends Puppeteer or a similar maintained browser."
layout: doc
permalink: "/rules/npm.package.karma-phantomjs-launcher.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.karma-phantomjs-launcher.deprecated.html"
image: "/assets/og/npm.package.karma-phantomjs-launcher.deprecated.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/npm.package.karma-phantomjs-launcher.deprecated.json"
---

# karma-phantomjs-launcher is deprecated

**Deprecated.** The source gives no day. Replacement: A maintained Karma browser launcher such as karma-chrome-launcher. Source: [karma-phantomjs-launcher official npm registry metadata](https://registry.npmjs.org/karma-phantomjs-launcher).

Check a version:

```bash
offing check pkg:npm/karma-phantomjs-launcher
```

npm states that PhantomJS development stopped and recommends Puppeteer or a similar maintained browser.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `npm` |
| Component | `pkg:npm/karma-phantomjs-launcher` |
| Affected versions | `vers:npm/0.0.1\|0.0.2\|0.0.3\|0.1.0\|0.1.1\|0.1.2\|0.1.3\|0.1.4\|0.2.0\|0.2.1\|0.2.2\|0.2.3\|1.0.0\|1.0.1\|1.0.2\|1.0.3\|1.0.4` |
| Date from the source | The source gives no day |
| Replacement | A maintained Karma browser launcher such as karma-chrome-launcher |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-21 by ebb-gates@33, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-21 (365 days after the last review) |
| Rule ID | `npm.package.karma-phantomjs-launcher.deprecated` |

## Sources

- [karma-phantomjs-launcher official npm registry metadata](https://registry.npmjs.org/karma-phantomjs-launcher) (accessed 2026-12-21)

## Migration

**Constraints**

- Preserve browser test coverage, Karma execution mode, launch flags, and CI behavior.

**Steps**

1. **Select a maintained browser launcher.** Choose a maintained Karma launcher supported by local and CI environments and add its package.
2. **Replace PhantomJS configuration.** Replace the PhantomJS launcher and browser name in Karma configuration, then remove karma-phantomjs-launcher.

**Verification**

- `npm run test --if-present`: Run the browser test suite in its supported local or CI mode.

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

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.karma-phantomjs-launcher.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.karma-phantomjs-launcher.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.karma-phantomjs-launcher.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.karma-phantomjs-launcher.deprecated.html",
      "headline": "karma-phantomjs-launcher is deprecated — dates, impact, migration",
      "description": "npm states that PhantomJS development stopped and recommends Puppeteer or a similar maintained browser.",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "deprecated",
        "npm",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "karma-phantomjs-launcher is deprecated",
        "identifier": "pkg:npm/karma-phantomjs-launcher"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "karma-phantomjs-launcher official npm registry metadata",
          "url": "https://registry.npmjs.org/karma-phantomjs-launcher"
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
      "@id": "https://velella.sh/offing/rules/npm.package.karma-phantomjs-launcher.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.karma-phantomjs-launcher.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/karma-phantomjs-launcher?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/0.0.1|0.0.2|0.0.3|0.1.0|0.1.1|0.1.2|0.1.3|0.1.4|0.2.0|0.2.1|0.2.2|0.2.3|1.0.0|1.0.1|1.0.2|1.0.3|1.0.4. Source: karma-phantomjs-launcher official npm registry metadata (https://registry.npmjs.org/karma-phantomjs-launcher)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/karma-phantomjs-launcher?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A maintained Karma browser launcher such as karma-chrome-launcher"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/karma-phantomjs-launcher?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/karma-phantomjs-launcher."
          }
        }
      ]
    }
  ]
}
</script>
