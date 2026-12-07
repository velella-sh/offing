---
title: "Odoo Enterprise versions before 15.0 are outside standard support — dates, impact, migration"
description: "Odoo groups major releases older than 15.0 together and lists them as outside standard support. The support table provides a broad cutoff rather than a date per release."
layout: doc
permalink: "/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.html"
image: "/assets/og/infrastructure.odoo-enterprise.end-of-standard-support-before-15.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.json"
---

# Odoo Enterprise versions before 15.0 are outside standard support

**End of support.** The source gives no day. Source: [Odoo standard and extended support](https://www.odoo.com/documentation/18.0/administration/supported_versions.html).

Check a version:

```bash
offing check pkg:generic/odoo-enterprise
```

Odoo groups major releases older than 15.0 together and lists them as outside standard support. The support table provides a broad cutoff rather than a date per release.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/odoo-enterprise` |
| Affected versions | `vers:semver/<15.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `infrastructure.odoo-enterprise.end-of-standard-support-before-15` |

## Sources

- [Odoo standard and extended support](https://www.odoo.com/documentation/18.0/administration/supported_versions.html) (accessed 2026-11-28)
- [Odoo standard vs. extended support](https://www.odoo.com/documentation/18.0/administration/standard_extended_support.html) (accessed 2026-12-06)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Odoo Enterprise 15.0 standard support ended](infrastructure.odoo-enterprise.end-of-standard-support-15.html)
- [Odoo Enterprise 16.0 standard support ended](infrastructure.odoo-enterprise.end-of-standard-support-16.html)
- [Odoo Enterprise 17.0 standard support ended](infrastructure.odoo-enterprise.end-of-standard-support-17.html)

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.odoo-enterprise.end-of-standard-support-before-15`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.html",
      "url": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.html",
      "headline": "Odoo Enterprise versions before 15.0 are outside standard support — dates, impact, migration",
      "description": "Odoo groups major releases older than 15.0 together and lists them as outside standard support. The support table provides a broad cutoff rather than a date per release.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Odoo Enterprise versions before 15.0 are outside standard support",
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
      "@id": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.odoo-enterprise.end-of-standard-support-before-15.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/odoo-enterprise?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:semver/\u003c15.0.0-0. Source: Odoo standard and extended support (https://www.odoo.com/documentation/18.0/administration/supported_versions.html)."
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
