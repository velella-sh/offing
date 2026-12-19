---
title: "Helm 3 security support ends — dates, impact, migration"
description: "The Helm project will end security fixes for Helm 3 on 2027-02-10."
layout: doc
permalink: "/rules/infrastructure.helm.eol-3.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.helm.eol-3.html"
image: "/assets/og/infrastructure.helm.eol-3.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/infrastructure.helm.eol-3.json"
---

# Helm 3 security support ends

**Scheduled end of life** as of 2027-02-10. Replacement: Follow the Helm upgrade documentation to move to a maintained release.. Source: [Helm 3 End of Life](https://docs.helm.sh/blog/helm-v3-end-of-life/).

Check a version:

```bash
offing check pkg:github/helm/helm
```

The Helm project will end security fixes for Helm 3 on 2027-02-10.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:github/helm/helm` |
| Affected versions | `vers:semver/>=3.0.0\|<4.0.0-0` |
| Date from the source | 2027-02-10 |
| Replacement | Follow the Helm upgrade documentation to move to a maintained release. |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `infrastructure.helm.eol-3` |

## Sources

- [Helm 3 End of Life](https://docs.helm.sh/blog/helm-v3-end-of-life/) (accessed 2026-12-06)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Helm 2 regular bug fixes ended](infrastructure.helm.end-of-active-support-2.html)
- [Helm 3 regular bug fixes ended](infrastructure.helm.end-of-active-support-3.html)
- [Helm 2 security support ended](infrastructure.helm.eol-2.html)

### Same ecosystem

- [CIP Linux 4.19 SLTS projected end of life](infrastructure.linux-cip.slts-eol-4.19.html)
- [CIP Linux 4.4 SLTS projected end of life](infrastructure.linux-cip.slts-eol-4.4.html)
- [CIP Linux 5.10 SLTS projected end of life](infrastructure.linux-cip.slts-eol-5.10.html)
- [CIP Linux 6.1 SLTS projected end of life](infrastructure.linux-cip.slts-eol-6.1.html)
- [CIP Linux 6.12 SLTS projected end of life](infrastructure.linux-cip.slts-eol-6.12.html)
- [Upstream Linux 5.10 LTS projected end of life](infrastructure.linux.lts-eol-5.10.html)
- [Upstream Linux 5.15 LTS projected end of life](infrastructure.linux.lts-eol-5.15.html)
- [Upstream Linux 6.1 LTS projected end of life](infrastructure.linux.lts-eol-6.1.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.helm.eol-3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.helm.eol-3.html",
      "url": "https://velella.sh/offing/rules/infrastructure.helm.eol-3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.helm.eol-3.html",
      "headline": "Helm 3 security support ends — dates, impact, migration",
      "description": "The Helm project will end security fixes for Helm 3 on 2027-02-10.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Helm 3 security support ends",
        "identifier": "pkg:github/helm/helm"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Helm 3 End of Life",
          "url": "https://docs.helm.sh/blog/helm-v3-end-of-life/"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.helm.eol-3.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.helm.eol-3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/helm/helm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-02-10. Affected versions: vers:semver/>=3.0.0|\u003c4.0.0-0. Source: Helm 3 End of Life (https://docs.helm.sh/blog/helm-v3-end-of-life/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/helm/helm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Follow the Helm upgrade documentation to move to a maintained release."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/helm/helm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/helm/helm."
          }
        }
      ]
    }
  ]
}
</script>
