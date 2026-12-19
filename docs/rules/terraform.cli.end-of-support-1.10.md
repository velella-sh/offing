---
title: "Terraform CLI 1.10 is no longer a supported release line — dates, impact, migration"
description: "HashiCorp supports the two most recent Terraform release lines. Terraform 1.10 (first released 2024-11-26) stopped being one of them when Terraform 1.12 was released on 2025-05-14."
layout: doc
permalink: "/rules/terraform.cli.end-of-support-1.10.html"
canonical_url: "https://velella.sh/offing/rules/terraform.cli.end-of-support-1.10.html"
image: "/assets/og/terraform.cli.end-of-support-1.10.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/terraform.cli.end-of-support-1.10.json"
---

# Terraform CLI 1.10 is no longer a supported release line

**End of support** as of 2025-05-14. Replacement: Terraform 1.15 or later. Source: [endoflife.date: Terraform](https://endoflife.date/terraform).

Check a version:

```bash
offing check pkg:github/hashicorp/terraform
```

HashiCorp supports the two most recent Terraform release lines. Terraform 1.10 (first released 2024-11-26) stopped being one of them when Terraform 1.12 was released on 2025-05-14. endoflife.date records 2025-05-14 as the end-of-life date for the 1.10 line. The HashiCorp support policy page could not be read when this rule was reviewed, so the support window is taken from the endoflife.date record and the dates of the hashicorp/terraform GitHub releases.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | medium |
| Ecosystem | `terraform` |
| Component | `pkg:github/hashicorp/terraform` |
| Affected versions | `vers:semver/>=1.10.0\|<1.11.0` |
| Date from the source | 2025-05-14 |
| Replacement | Terraform 1.15 or later |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-02-26 (90 days after the last review) |
| Rule ID | `terraform.cli.end-of-support-1.10` |

## Sources

- [endoflife.date: Terraform](https://endoflife.date/terraform) (accessed 2026-11-28)
- [hashicorp/terraform release v1.12.0](https://github.com/hashicorp/terraform/releases/tag/v1.12.0) (accessed 2026-11-28)
- [HashiCorp Terraform support policy](https://support.hashicorp.com/hc/en-us/articles/360021185113) (accessed 2026-11-28)
- [HashiCorp Terraform current stable downloads](https://developer.hashicorp.com/terraform/install) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep required_version in *.tf, the pin in .terraform-version or .tool-versions, and the Terraform version installed in CI and by every teammate on one supported release line.
- Terraform state written by a newer release may not be readable by an older one, so move every place that runs plan or apply together instead of one environment at a time.
- Do not run terraform init -upgrade as part of this change unless provider upgrades are intended: it can change provider versions and rewrite .terraform.lock.hcl.

**Steps**

1. **Raise the Terraform CLI pin.** Change the reported .terraform-version or terraform entry in .tool-versions to the release in the replacement.
2. **Raise required_version.** Raise the lower bound of required_version in the terraform block of each *.tf file so it admits only supported releases, and read the upgrade notes of every line you cross.
3. **Align CI and documentation.** Update CI workflows, Docker images, and setup documentation that install Terraform (for example hashicorp/setup-terraform) so they match the new pin.

**Verification**

- `terraform version`: Confirm the active Terraform CLI is the intended release.
- `terraform init -backend=false && terraform validate`: Initialize without touching remote state and check that the configuration is valid on the new release.
- `terraform plan`: Review the plan and confirm the upgrade introduces no unexpected changes.

## Detected by

The `terraform` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Terraform CLI 1.0 is no longer a supported release line](terraform.cli.end-of-support-1.0.html)
- [Terraform CLI 1.1 is no longer a supported release line](terraform.cli.end-of-support-1.1.html)
- [Terraform CLI 1.11 is no longer a supported release line](terraform.cli.end-of-support-1.11.html)
- [Terraform CLI 1.12 is no longer a supported release line](terraform.cli.end-of-support-1.12.html)
- [Terraform CLI 1.13 is no longer a supported release line](terraform.cli.end-of-support-1.13.html)
- [Terraform CLI 1.14 is no longer a supported release line](terraform.cli.end-of-support-1.14.html)
- [Terraform CLI 1.15 is no longer a supported release line](terraform.cli.end-of-support-1.15.html)
- [Terraform CLI 1.2 is no longer a supported release line](terraform.cli.end-of-support-1.2.html)
- [Terraform CLI 1.3 is no longer a supported release line](terraform.cli.end-of-support-1.3.html)
- [Terraform CLI 1.4 is no longer a supported release line](terraform.cli.end-of-support-1.4.html)
- [Terraform CLI 1.5 is no longer a supported release line](terraform.cli.end-of-support-1.5.html)
- [Terraform CLI 1.6 is no longer a supported release line](terraform.cli.end-of-support-1.6.html)

### Same ecosystem

- [Terraform CLI 1.7 is no longer a supported release line](terraform.cli.end-of-support-1.7.html)
- [Terraform CLI 1.8 is no longer a supported release line](terraform.cli.end-of-support-1.8.html)
- [Terraform CLI 1.9 is no longer a supported release line](terraform.cli.end-of-support-1.9.html)
- [The list() and map() functions were removed in Terraform 0.15](terraform.function.list-map.html)
- [aws_api_gateway_deployment.invoke_url was removed in Terraform aws 6.0.0](terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html)
- [aws_s3_bucket_object was deprecated in Terraform aws 4.0.0](terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html)
- [aws_s3_bucket_object was deprecated in Terraform aws 4.0.0](terraform.provider.aws.resource.aws-s3-bucket-object.deprecated.html)
- [azurerm_graph_account was removed in Terraform azurerm 4.0.0](terraform.provider.azurerm.resource.azurerm-graph-account.removed.html)


## Data

This page is generated from [`registry/terraform.json`](https://github.com/velella-sh/offing/blob/main/registry/terraform.json), rule `terraform.cli.end-of-support-1.10`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/terraform.cli.end-of-support-1.10.html",
      "url": "https://velella.sh/offing/rules/terraform.cli.end-of-support-1.10.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/terraform.cli.end-of-support-1.10.html",
      "headline": "Terraform CLI 1.10 is no longer a supported release line — dates, impact, migration",
      "description": "HashiCorp supports the two most recent Terraform release lines. Terraform 1.10 (first released 2024-11-26) stopped being one of them when Terraform 1.12 was released on 2025-05-14.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-support",
        "terraform",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Terraform CLI 1.10 is no longer a supported release line",
        "identifier": "pkg:github/hashicorp/terraform"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "endoflife.date: Terraform",
          "url": "https://endoflife.date/terraform"
        },
        {
          "@type": "CreativeWork",
          "name": "hashicorp/terraform release v1.12.0",
          "url": "https://github.com/hashicorp/terraform/releases/tag/v1.12.0"
        },
        {
          "@type": "CreativeWork",
          "name": "HashiCorp Terraform support policy",
          "url": "https://support.hashicorp.com/hc/en-us/articles/360021185113"
        },
        {
          "@type": "CreativeWork",
          "name": "HashiCorp Terraform current stable downloads",
          "url": "https://developer.hashicorp.com/terraform/install"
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
      "@id": "https://velella.sh/offing/rules/terraform.cli.end-of-support-1.10.html#faq",
      "url": "https://velella.sh/offing/rules/terraform.cli.end-of-support-1.10.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/hashicorp/terraform?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2025-05-14. Affected versions: vers:semver/>=1.10.0|\u003c1.11.0. Source: endoflife.date: Terraform (https://endoflife.date/terraform)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/hashicorp/terraform?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Terraform 1.15 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/hashicorp/terraform?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/hashicorp/terraform."
          }
        }
      ]
    }
  ]
}
</script>
