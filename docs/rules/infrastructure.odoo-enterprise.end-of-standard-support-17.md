---
title: "Odoo Enterprise 17.0 standard support ended — dates, impact, migration"
description: "Odoo lists September 2026 as the end of standard support for major release 17.0. Additional-fee extended support is a separate service."
layout: doc
permalink: "/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.html"
image: "/assets/og/infrastructure.odoo-enterprise.end-of-standard-support-17.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.json"
---

# Odoo Enterprise 17.0 standard support ended

**End of support** as of 2026-09-30. Source: [Odoo standard and extended support](https://www.odoo.com/documentation/18.0/administration/supported_versions.html).

Check a version:

```bash
offing check pkg:generic/odoo-enterprise
```

Odoo lists September 2026 as the end of standard support for major release 17.0. Additional-fee extended support is a separate service.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/odoo-enterprise` |
| Affected versions | `vers:semver/>=17.0.0\|<18.0.0-0` |
| Date from the source | 2026-09-30 |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `infrastructure.odoo-enterprise.end-of-standard-support-17` |

## Sources

- [Odoo standard and extended support](https://www.odoo.com/documentation/18.0/administration/supported_versions.html) (accessed 2026-11-28)
- [Odoo standard vs. extended support](https://www.odoo.com/documentation/18.0/administration/standard_extended_support.html) (accessed 2026-12-06)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Odoo Enterprise 15.0 standard support ended](infrastructure.odoo-enterprise.end-of-standard-support-15.html)
- [Odoo Enterprise 16.0 standard support ended](infrastructure.odoo-enterprise.end-of-standard-support-16.html)
- [Odoo Enterprise versions before 15.0 are outside standard support](infrastructure.odoo-enterprise.end-of-standard-support-before-15.html)

### Same ecosystem

- [Helm 2 regular bug fixes ended](infrastructure.helm.end-of-active-support-2.html)
- [Helm 3 regular bug fixes ended](infrastructure.helm.end-of-active-support-3.html)
- [Helm 2 security support ended](infrastructure.helm.eol-2.html)
- [Helm 3 security support ends](infrastructure.helm.eol-3.html)
- [CIP Linux 4.19 SLTS projected end of life](infrastructure.linux-cip.slts-eol-4.19.html)
- [CIP Linux 4.4 SLTS projected end of life](infrastructure.linux-cip.slts-eol-4.4.html)
- [CIP Linux 5.10 SLTS projected end of life](infrastructure.linux-cip.slts-eol-5.10.html)
- [CIP Linux 6.1 SLTS projected end of life](infrastructure.linux-cip.slts-eol-6.1.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.odoo-enterprise.end-of-standard-support-17`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.html",
      "url": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.html",
      "headline": "Odoo Enterprise 17.0 standard support ended — dates, impact, migration",
      "description": "Odoo lists September 2026 as the end of standard support for major release 17.0. Additional-fee extended support is a separate service.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Odoo Enterprise 17.0 standard support ended",
        "identifier": "pkg:generic/odoo-enterprise"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Odoo standard and extended support",
          "url": "https://www.odoo.com/documentation/18.0/administration/supported_versions.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Odoo standard vs. extended support",
          "url": "https://www.odoo.com/documentation/18.0/administration/standard_extended_support.html"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-17.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/odoo-enterprise?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-30. Affected versions: vers:semver/>=17.0.0|\u003c18.0.0-0. Source: Odoo standard and extended support (https://www.odoo.com/documentation/18.0/administration/supported_versions.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/odoo-enterprise?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/odoo-enterprise."
          }
        }
      ]
    }
  ]
}
</script>
