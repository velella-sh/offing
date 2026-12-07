---
title: "azurerm_graph_account was removed in Terraform azurerm 4.0.0 — dates, impact, migration"
description: "HashiCorp's Terraform azurerm documentation records this removal starting at provider version 4.0.0. The range ends at the newest corroborating provider schema."
layout: doc
permalink: "/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.html"
canonical_url: "https://velella.sh/offing/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.html"
image: "/assets/og/terraform.provider.azurerm.resource.azurerm-graph-account.removed.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.json"
---

# azurerm_graph_account was removed in Terraform azurerm 4.0.0

**Removed** as of 2024-08-22. Source: [AzureRM v3 Graph Account documentation](https://github.com/hashicorp/terraform-provider-azurerm/blob/42a67742eb980e14eeab4ca0ed98d5c38c0fe414/website/docs/r/graph_account.html.markdown).

Check a version:

```bash
offing check pkg:generic/hashicorp/terraform-provider-azurerm/resource/azurerm_graph_account
```

HashiCorp's Terraform azurerm documentation records this removal starting at provider version 4.0.0. The range ends at the newest corroborating provider schema.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `terraform` |
| Component | `pkg:generic/hashicorp/terraform-provider-azurerm/resource/azurerm_graph_account` |
| Affected versions | `vers:semver/>=4.0.0\|<=5.16.0` |
| Date from the source | 2024-08-22 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `terraform-3` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `terraform.provider.azurerm.resource.azurerm-graph-account.removed` |

## Sources

- [AzureRM v3 Graph Account documentation](https://github.com/hashicorp/terraform-provider-azurerm/blob/42a67742eb980e14eeab4ca0ed98d5c38c0fe414/website/docs/r/graph_account.html.markdown) (accessed 2026-12-06)
- [AzureRM v4 upgrade guide](https://github.com/hashicorp/terraform-provider-azurerm/blob/83622ed3ea75ef9dbbe6faf34b33473b21f10cca/website/docs/guides/4.0-upgrade-guide.html.markdown#azurerm_graph_account) (accessed 2026-12-06)

## Detected by

The `terraform` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Terraform CLI 1.0 is no longer a supported release line](terraform.cli.end-of-support-1.0.html)
- [Terraform CLI 1.1 is no longer a supported release line](terraform.cli.end-of-support-1.1.html)
- [Terraform CLI 1.10 is no longer a supported release line](terraform.cli.end-of-support-1.10.html)
- [Terraform CLI 1.11 is no longer a supported release line](terraform.cli.end-of-support-1.11.html)
- [Terraform CLI 1.12 is no longer a supported release line](terraform.cli.end-of-support-1.12.html)
- [Terraform CLI 1.13 is no longer a supported release line](terraform.cli.end-of-support-1.13.html)
- [Terraform CLI 1.14 is no longer a supported release line](terraform.cli.end-of-support-1.14.html)
- [Terraform CLI 1.15 is no longer a supported release line](terraform.cli.end-of-support-1.15.html)


## Data

This page is generated from [`registry/terraform.json`](https://github.com/velella-sh/offing/blob/main/registry/terraform.json), rule `terraform.provider.azurerm.resource.azurerm-graph-account.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.html",
      "url": "https://velella.sh/offing/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.html",
      "headline": "azurerm_graph_account was removed in Terraform azurerm 4.0.0 — dates, impact, migration",
      "description": "HashiCorp's Terraform azurerm documentation records this removal starting at provider version 4.0.0. The range ends at the newest corroborating provider schema.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "terraform",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "azurerm_graph_account was removed in Terraform azurerm 4.0.0",
        "identifier": "pkg:generic/hashicorp/terraform-provider-azurerm/resource/azurerm_graph_account"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AzureRM v3 Graph Account documentation",
          "url": "https://github.com/hashicorp/terraform-provider-azurerm/blob/42a67742eb980e14eeab4ca0ed98d5c38c0fe414/website/docs/r/graph_account.html.markdown"
        },
        {
          "@type": "CreativeWork",
          "name": "AzureRM v4 upgrade guide",
          "url": "https://github.com/hashicorp/terraform-provider-azurerm/blob/83622ed3ea75ef9dbbe6faf34b33473b21f10cca/website/docs/guides/4.0-upgrade-guide.html.markdown#azurerm_graph_account"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/terraform.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.html#faq",
      "url": "https://velella.sh/offing/rules/terraform.provider.azurerm.resource.azurerm-graph-account.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/hashicorp/terraform-provider-azurerm/resource/azurerm_graph_account?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-08-22. Affected versions: vers:semver/>=4.0.0|\u003c=5.16.0. Source: AzureRM v3 Graph Account documentation (https://github.com/hashicorp/terraform-provider-azurerm/blob/42a67742eb980e14eeab4ca0ed98d5c38c0fe414/website/docs/r/graph_account.html.markdown)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/hashicorp/terraform-provider-azurerm/resource/azurerm_graph_account?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/hashicorp/terraform-provider-azurerm/resource/azurerm_graph_account."
          }
        }
      ]
    }
  ]
}
</script>
