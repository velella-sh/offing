---
title: "GitHub REST API 2022-11-28 end of support — dates, impact, migration"
description: "GitHub REST API versions gives 2028-03-10 as the end of support date for GitHub REST API 2022-11-28."
layout: doc
permalink: "/rules/infrastructure.github-rest-api.2022-11-28.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.github-rest-api.2022-11-28.html"
image: "/assets/og/infrastructure.github-rest-api.2022-11-28.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/infrastructure.github-rest-api.2022-11-28.json"
---

# GitHub REST API 2022-11-28 end of support

**Scheduled end of life** as of 2028-03-10. Replacement: GitHub REST API 2026-03-10. Source: [GitHub REST API versions](https://docs.github.com/en/rest/about-the-rest-api/api-versions).

Check a version:

```bash
offing check pkg:generic/github-rest-api
```

GitHub REST API versions gives 2028-03-10 as the end of support date for GitHub REST API 2022-11-28.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/github-rest-api` |
| Affected versions | `vers:lexicographic/2022-11-28` |
| Date from the source | 2028-03-10 |
| Replacement | GitHub REST API 2026-03-10 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-21 by ebb-gates@35, drafted by the `platform-github-rest` importer |
| Review due | 2027-12-21 (365 days after the last review) |
| Rule ID | `infrastructure.github-rest-api.2022-11-28` |

## Sources

- [GitHub REST API versions](https://docs.github.com/en/rest/about-the-rest-api/api-versions) (accessed 2026-12-21)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.github-rest-api.2022-11-28`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.github-rest-api.2022-11-28.html",
      "url": "https://velella.sh/offing/rules/infrastructure.github-rest-api.2022-11-28.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.github-rest-api.2022-11-28.html",
      "headline": "GitHub REST API 2022-11-28 end of support — dates, impact, migration",
      "description": "GitHub REST API versions gives 2028-03-10 as the end of support date for GitHub REST API 2022-11-28.",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub REST API 2022-11-28 end of support",
        "identifier": "pkg:generic/github-rest-api"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "GitHub REST API versions",
          "url": "https://docs.github.com/en/rest/about-the-rest-api/api-versions"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.github-rest-api.2022-11-28.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.github-rest-api.2022-11-28.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-rest-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2028-03-10. Affected versions: vers:lexicographic/2022-11-28. Source: GitHub REST API versions (https://docs.github.com/en/rest/about-the-rest-api/api-versions)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/github-rest-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "GitHub REST API 2026-03-10"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-rest-api?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-rest-api."
          }
        }
      ]
    }
  ]
}
</script>
