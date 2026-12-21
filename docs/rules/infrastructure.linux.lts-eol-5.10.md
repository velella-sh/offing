---
title: "Upstream Linux 5.10 LTS projected end of life — dates, impact, migration"
description: "Kernel.org projects end of life for its upstream Linux 5.10 LTS line in December 2026. The project may extend this schedule."
layout: doc
permalink: "/rules/infrastructure.linux.lts-eol-5.10.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.linux.lts-eol-5.10.html"
image: "/assets/og/infrastructure.linux.lts-eol-5.10.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/infrastructure.linux.lts-eol-5.10.json"
---

# Upstream Linux 5.10 LTS projected end of life

**Scheduled end of life** as of 2026-12-31. Source: [The Linux Kernel Archives: Active kernel releases](https://www.kernel.org/releases.html).

Check a version:

```bash
offing check pkg:generic/linux
```

Kernel.org projects end of life for its upstream Linux 5.10 LTS line in December 2026. The project may extend this schedule.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/linux` |
| Affected versions | `vers:semver/>=5.10.0\|<5.11.0-0` |
| Date from the source | 2026-12-31 |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `infrastructure.linux.lts-eol-5.10` |

## Sources

- [The Linux Kernel Archives: Active kernel releases](https://www.kernel.org/releases.html) (accessed 2026-12-06)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Upstream Linux 5.15 LTS projected end of life](infrastructure.linux.lts-eol-5.15.html)
- [Upstream Linux 6.1 LTS projected end of life](infrastructure.linux.lts-eol-6.1.html)
- [Upstream Linux 6.12 LTS projected end of life](infrastructure.linux.lts-eol-6.12.html)
- [Upstream Linux 6.18 LTS projected end of life](infrastructure.linux.lts-eol-6.18.html)
- [Upstream Linux 6.6 LTS projected end of life](infrastructure.linux.lts-eol-6.6.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.linux.lts-eol-5.10`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.linux.lts-eol-5.10.html",
      "url": "https://velella.sh/offing/rules/infrastructure.linux.lts-eol-5.10.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.linux.lts-eol-5.10.html",
      "headline": "Upstream Linux 5.10 LTS projected end of life — dates, impact, migration",
      "description": "Kernel.org projects end of life for its upstream Linux 5.10 LTS line in December 2026. The project may extend this schedule.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Upstream Linux 5.10 LTS projected end of life",
        "identifier": "pkg:generic/linux"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "The Linux Kernel Archives: Active kernel releases",
          "url": "https://www.kernel.org/releases.html"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.linux.lts-eol-5.10.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.linux.lts-eol-5.10.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/linux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2026-12-31. Affected versions: vers:semver/>=5.10.0|\u003c5.11.0-0. Source: The Linux Kernel Archives: Active kernel releases (https://www.kernel.org/releases.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/linux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/linux."
          }
        }
      ]
    }
  ]
}
</script>
