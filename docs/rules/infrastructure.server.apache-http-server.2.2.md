---
title: "Apache HTTP Server 2.2 end of life — dates, impact, migration"
description: "Apache HTTP Server 2.2 end of life publishes 2017-12 for the end of life of Apache HTTP Server 2.2."
layout: doc
permalink: "/rules/infrastructure.server.apache-http-server.2.2.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.server.apache-http-server.2.2.html"
image: "/assets/og/infrastructure.server.apache-http-server.2.2.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.server.apache-http-server.2.2.json"
---

# Apache HTTP Server 2.2 end of life

**End of life** as of 2017-12-31. Source: [Apache HTTP Server 2.2 end of life](https://httpd.apache.org/security/vulnerabilities_22.html).

Check a version:

```bash
offing check pkg:generic/apache-http-server
```

Apache HTTP Server 2.2 end of life publishes 2017-12 for the end of life of Apache HTTP Server 2.2.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/apache-http-server` |
| Affected versions | `vers:semver/>=2.2.0\|<2.3.0` |
| Date from the source | 2017-12-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-infrastructure` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.server.apache-http-server.2.2` |

## Sources

- [Apache HTTP Server 2.2 end of life](https://httpd.apache.org/security/vulnerabilities_22.html) (accessed 2026-12-20)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.server.apache-http-server.2.2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.apache-http-server.2.2.html",
      "url": "https://velella.sh/offing/rules/infrastructure.server.apache-http-server.2.2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.server.apache-http-server.2.2.html",
      "headline": "Apache HTTP Server 2.2 end of life — dates, impact, migration",
      "description": "Apache HTTP Server 2.2 end of life publishes 2017-12 for the end of life of Apache HTTP Server 2.2.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Apache HTTP Server 2.2 end of life",
        "identifier": "pkg:generic/apache-http-server"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache HTTP Server 2.2 end of life",
          "url": "https://httpd.apache.org/security/vulnerabilities_22.html"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.server.apache-http-server.2.2.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.server.apache-http-server.2.2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/apache-http-server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2017-12-31. Affected versions: vers:semver/>=2.2.0|\u003c2.3.0. Source: Apache HTTP Server 2.2 end of life (https://httpd.apache.org/security/vulnerabilities_22.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/apache-http-server?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/apache-http-server."
          }
        }
      ]
    }
  ]
}
</script>
