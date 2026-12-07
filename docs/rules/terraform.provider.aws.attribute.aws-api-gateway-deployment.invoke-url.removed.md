---
title: "aws_api_gateway_deployment.invoke_url was removed in Terraform aws 6.0.0 — dates, impact, migration"
description: "HashiCorp's Terraform aws documentation records this removal starting at provider version 6.0.0. The range ends at the newest corroborating provider schema."
layout: doc
permalink: "/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html"
canonical_url: "https://velella.sh/offing/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html"
image: "/assets/og/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.json"
---

# aws_api_gateway_deployment.invoke_url was removed in Terraform aws 6.0.0

**Removed** as of 2025-06-18. Source: [AWS v6 release changelog](https://github.com/hashicorp/terraform-provider-aws/blob/887f72b40b1d74adbb77b5fc7cf70acd2058064a/CHANGELOG.md).

Check a version:

```bash
offing check pkg:generic/hashicorp/terraform-provider-aws/resource-attribute/aws_api_gateway_deployment.invoke_url
```

HashiCorp's Terraform aws documentation records this removal starting at provider version 6.0.0. The range ends at the newest corroborating provider schema.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `terraform` |
| Component | `pkg:generic/hashicorp/terraform-provider-aws/resource-attribute/aws_api_gateway_deployment.invoke_url` |
| Affected versions | `vers:semver/>=6.0.0\|<=6.75.0` |
| Date from the source | 2025-06-18 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `terraform-3` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed` |

## Sources

- [AWS v6 release changelog](https://github.com/hashicorp/terraform-provider-aws/blob/887f72b40b1d74adbb77b5fc7cf70acd2058064a/CHANGELOG.md) (accessed 2026-12-06)
- [AWS v6 upgrade guide](https://github.com/hashicorp/terraform-provider-aws/blob/887f72b40b1d74adbb77b5fc7cf70acd2058064a/website/docs/guides/version-6-upgrade.html.markdown#resource-aws_api_gateway_deployment) (accessed 2026-12-06)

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

This page is generated from [`registry/terraform.json`](https://github.com/velella-sh/offing/blob/main/registry/terraform.json), rule `terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html",
      "url": "https://velella.sh/offing/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html",
      "headline": "aws_api_gateway_deployment.invoke_url was removed in Terraform aws 6.0.0 — dates, impact, migration",
      "description": "HashiCorp's Terraform aws documentation records this removal starting at provider version 6.0.0. The range ends at the newest corroborating provider schema.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "terraform",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "aws_api_gateway_deployment.invoke_url was removed in Terraform aws 6.0.0",
        "identifier": "pkg:generic/hashicorp/terraform-provider-aws/resource-attribute/aws_api_gateway_deployment.invoke_url"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AWS v6 release changelog",
          "url": "https://github.com/hashicorp/terraform-provider-aws/blob/887f72b40b1d74adbb77b5fc7cf70acd2058064a/CHANGELOG.md"
        },
        {
          "@type": "CreativeWork",
          "name": "AWS v6 upgrade guide",
          "url": "https://github.com/hashicorp/terraform-provider-aws/blob/887f72b40b1d74adbb77b5fc7cf70acd2058064a/website/docs/guides/version-6-upgrade.html.markdown#resource-aws_api_gateway_deployment"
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
      "@id": "https://velella.sh/offing/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html#faq",
      "url": "https://velella.sh/offing/rules/terraform.provider.aws.attribute.aws-api-gateway-deployment.invoke-url.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/hashicorp/terraform-provider-aws/resource-attribute/aws_api_gateway_deployment.invoke_url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2025-06-18. Affected versions: vers:semver/>=6.0.0|\u003c=6.75.0. Source: AWS v6 release changelog (https://github.com/hashicorp/terraform-provider-aws/blob/887f72b40b1d74adbb77b5fc7cf70acd2058064a/CHANGELOG.md)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/hashicorp/terraform-provider-aws/resource-attribute/aws_api_gateway_deployment.invoke_url?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/hashicorp/terraform-provider-aws/resource-attribute/aws_api_gateway_deployment.invoke_url."
          }
        }
      ]
    }
  ]
}
</script>
