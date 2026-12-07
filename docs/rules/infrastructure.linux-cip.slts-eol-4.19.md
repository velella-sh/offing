---
title: "CIP Linux 4.19 SLTS projected end of life — dates, impact, migration"
description: "The Civil Infrastructure Platform projects end of its 4.19 SLTS line in January 2029. This schedule covers the corresponding CIP build and its real-time variant when listed by CIP."
layout: doc
permalink: "/rules/infrastructure.linux-cip.slts-eol-4.19.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.linux-cip.slts-eol-4.19.html"
image: "/assets/og/infrastructure.linux-cip.slts-eol-4.19.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/infrastructure.linux-cip.slts-eol-4.19.json"
---

# CIP Linux 4.19 SLTS projected end of life

**Scheduled end of life** as of 2029-01-31. Source: [Civil Infrastructure Platform: Kernel maintainership](https://wiki.linuxfoundation.org/civilinfrastructureplatform/start#kernel_maintainership).

Check a version:

```bash
offing check pkg:generic/linux-cip
```

The Civil Infrastructure Platform projects end of its 4.19 SLTS line in January 2029. This schedule covers the corresponding CIP build and its real-time variant when listed by CIP.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/linux-cip` |
| Affected versions | `vers:semver/>=4.19.0-0\|<4.20.0-0` |
| Date from the source | 2029-01-31 |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `infrastructure.linux-cip.slts-eol-4.19` |

## Sources

- [Civil Infrastructure Platform: Kernel maintainership](https://wiki.linuxfoundation.org/civilinfrastructureplatform/start#kernel_maintainership) (accessed 2026-11-28)
- [Civil Infrastructure Platform: CIP kernel schedule](https://gitlab.com/cip-project/cip-lifecycle/-/raw/master/cip-kernel.yml) (accessed 2026-12-06)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [CIP Linux 4.4 SLTS projected end of life](infrastructure.linux-cip.slts-eol-4.4.html)
- [CIP Linux 5.10 SLTS projected end of life](infrastructure.linux-cip.slts-eol-5.10.html)
- [CIP Linux 6.1 SLTS projected end of life](infrastructure.linux-cip.slts-eol-6.1.html)
- [CIP Linux 6.12 SLTS projected end of life](infrastructure.linux-cip.slts-eol-6.12.html)

### Same ecosystem

- [Helm 2 regular bug fixes ended](infrastructure.helm.end-of-active-support-2.html)
- [Helm 3 regular bug fixes ended](infrastructure.helm.end-of-active-support-3.html)
- [Helm 2 security support ended](infrastructure.helm.eol-2.html)
- [Helm 3 security support ends](infrastructure.helm.eol-3.html)
- [Upstream Linux 5.10 LTS projected end of life](infrastructure.linux.lts-eol-5.10.html)
- [Upstream Linux 5.15 LTS projected end of life](infrastructure.linux.lts-eol-5.15.html)
- [Upstream Linux 6.1 LTS projected end of life](infrastructure.linux.lts-eol-6.1.html)
- [Upstream Linux 6.12 LTS projected end of life](infrastructure.linux.lts-eol-6.12.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.linux-cip.slts-eol-4.19`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.linux-cip.slts-eol-4.19.html",
      "url": "https://velella.sh/offing/rules/infrastructure.linux-cip.slts-eol-4.19.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.linux-cip.slts-eol-4.19.html",
      "headline": "CIP Linux 4.19 SLTS projected end of life — dates, impact, migration",
      "description": "The Civil Infrastructure Platform projects end of its 4.19 SLTS line in January 2029. This schedule covers the corresponding CIP build and its real-time variant when listed by CIP.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "CIP Linux 4.19 SLTS projected end of life",
        "identifier": "pkg:generic/linux-cip"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Civil Infrastructure Platform: Kernel maintainership",
          "url": "https://wiki.linuxfoundation.org/civilinfrastructureplatform/start#kernel_maintainership"
        },
        {
          "@type": "CreativeWork",
          "name": "Civil Infrastructure Platform: CIP kernel schedule",
          "url": "https://gitlab.com/cip-project/cip-lifecycle/-/raw/master/cip-kernel.yml"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.linux-cip.slts-eol-4.19.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.linux-cip.slts-eol-4.19.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/linux-cip?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-01-31. Affected versions: vers:semver/>=4.19.0-0|\u003c4.20.0-0. Source: Civil Infrastructure Platform: Kernel maintainership (https://wiki.linuxfoundation.org/civilinfrastructureplatform/start#kernel_maintainership)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/linux-cip?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/linux-cip."
          }
        }
      ]
    }
  ]
}
</script>
