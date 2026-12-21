---
title: "Google Ad Manager SOAP API v202608 end of support — dates, impact, migration"
description: "Google Ad Manager SOAP API deprecation schedule gives 2028-03-01 as the end of support date for Google Ad Manager SOAP API v202608."
layout: doc
permalink: "/rules/infrastructure.google-ad-manager-soap.v202608.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.google-ad-manager-soap.v202608.html"
image: "/assets/og/infrastructure.google-ad-manager-soap.v202608.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/infrastructure.google-ad-manager-soap.v202608.json"
---

# Google Ad Manager SOAP API v202608 end of support

**Scheduled end of life** as of 2028-03-01. Replacement: Google Ad Manager API. Source: [Google Ad Manager SOAP API deprecation schedule](https://developers.google.com/ad-manager/api/soap/deprecation).

Check a version:

```bash
offing check pkg:generic/google-ad-manager-soap-api
```

Google Ad Manager SOAP API deprecation schedule gives 2028-03-01 as the end of support date for Google Ad Manager SOAP API v202608.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/google-ad-manager-soap-api` |
| Affected versions | `vers:lexicographic/v202608` |
| Date from the source | 2028-03-01 |
| Replacement | Google Ad Manager API |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-21 by ebb-gates@35, drafted by the `platform-ad-manager` importer |
| Review due | 2027-12-21 (365 days after the last review) |
| Rule ID | `infrastructure.google-ad-manager-soap.v202608` |

## Sources

- [Google Ad Manager SOAP API deprecation schedule](https://developers.google.com/ad-manager/api/soap/deprecation) (accessed 2026-12-21)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Google Ad Manager SOAP API v202602 end of support](infrastructure.google-ad-manager-soap.v202602.html)
- [Google Ad Manager SOAP API v202605 end of support](infrastructure.google-ad-manager-soap.v202605.html)

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.google-ad-manager-soap.v202608`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.google-ad-manager-soap.v202608.html",
      "url": "https://velella.sh/offing/rules/infrastructure.google-ad-manager-soap.v202608.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.google-ad-manager-soap.v202608.html",
      "headline": "Google Ad Manager SOAP API v202608 end of support — dates, impact, migration",
      "description": "Google Ad Manager SOAP API deprecation schedule gives 2028-03-01 as the end of support date for Google Ad Manager SOAP API v202608.",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Google Ad Manager SOAP API v202608 end of support",
        "identifier": "pkg:generic/google-ad-manager-soap-api"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Google Ad Manager SOAP API deprecation schedule",
          "url": "https://developers.google.com/ad-manager/api/soap/deprecation"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/infrastructure.google-ad-manager-soap.v202608.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.google-ad-manager-soap.v202608.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/google-ad-manager-soap-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-03-01. Affected versions: vers:lexicographic/v202608. Source: Google Ad Manager SOAP API deprecation schedule (https://developers.google.com/ad-manager/api/soap/deprecation)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/google-ad-manager-soap-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Google Ad Manager API"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/google-ad-manager-soap-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/google-ad-manager-soap-api."
          }
        }
      ]
    }
  ]
}
</script>
