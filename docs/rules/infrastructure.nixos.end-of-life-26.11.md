---
title: "NixOS 26.11 end of life — dates, impact, migration"
description: "The NixOS release announcement states that channel 26.11 receives updates until 2027-06-30."
layout: doc
permalink: "/rules/infrastructure.nixos.end-of-life-26.11.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.nixos.end-of-life-26.11.html"
image: "/assets/og/infrastructure.nixos.end-of-life-26.11.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.nixos.end-of-life-26.11.json"
---

# NixOS 26.11 end of life

**Scheduled end of life** as of 2027-06-30. Source: [NixOS 26.11 release announcement](https://nixos.org/blog/announcements/2026/nixos-2611/).

Check a version:

```bash
offing check pkg:generic/nixos
```

The NixOS release announcement states that channel 26.11 receives updates until 2027-06-30.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/nixos` |
| Affected versions | `vers:intdot/>=26.11\|<26.12` |
| Date from the source | 2027-06-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.nixos.end-of-life-26.11` |

## Sources

- [NixOS 26.11 release announcement](https://nixos.org/blog/announcements/2026/nixos-2611/) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [NixOS 24.11 end of life](infrastructure.nixos.end-of-life-24.11.html)
- [NixOS 25.05 end of life](infrastructure.nixos.end-of-life-25.05.html)
- [NixOS 25.11 end of life](infrastructure.nixos.end-of-life-25.11.html)
- [NixOS 26.05 end of life](infrastructure.nixos.end-of-life-26.05.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.nixos.end-of-life-26.11`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.nixos.end-of-life-26.11.html",
      "url": "https://velella.sh/offing/rules/infrastructure.nixos.end-of-life-26.11.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.nixos.end-of-life-26.11.html",
      "headline": "NixOS 26.11 end of life — dates, impact, migration",
      "description": "The NixOS release announcement states that channel 26.11 receives updates until 2027-06-30.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "NixOS 26.11 end of life",
        "identifier": "pkg:generic/nixos"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "NixOS 26.11 release announcement",
          "url": "https://nixos.org/blog/announcements/2026/nixos-2611/"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.nixos.end-of-life-26.11.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.nixos.end-of-life-26.11.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/nixos?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-06-30. Affected versions: vers:intdot/>=26.11|\u003c26.12. Source: NixOS 26.11 release announcement (https://nixos.org/blog/announcements/2026/nixos-2611/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/nixos?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/nixos."
          }
        }
      ]
    }
  ]
}
</script>
