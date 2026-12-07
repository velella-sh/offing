---
title: "aws_s3_bucket_object was deprecated in Terraform aws 4.0.0 (>=4.0.0|<=6.75.0)… ffd31a9d — dates, impact, migration"
description: "HashiCorp's Terraform aws documentation records this deprecation starting at provider version 4.0.0. The range ends at the newest corroborating provider schema."
layout: doc
permalink: "/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html"
image: "/assets/og/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.json"
---

# aws_s3_bucket_object was deprecated in Terraform aws 4.0.0

**Deprecated** as of 2022-02-10. Source: [AWS S3 object documentation](https://github.com/hashicorp/terraform-provider-aws/blob/7a0664683357fe4a515dc90fa48ec7751ab69cd9/website/docs/d/s3_bucket_object.html.markdown).

Check a version:

```bash
offing check pkg:generic/hashicorp/terraform-provider-aws/data-source/aws_s3_bucket_object
```

HashiCorp's Terraform aws documentation records this deprecation starting at provider version 4.0.0. The range ends at the newest corroborating provider schema.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `terraform` |
| Component | `pkg:generic/hashicorp/terraform-provider-aws/data-source/aws_s3_bucket_object` |
| Affected versions | `vers:semver/>=4.0.0\|<=6.75.0` |
| Date from the source | 2022-02-10 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `terraform-3` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated` |

## Sources

- [AWS S3 object documentation](https://github.com/hashicorp/terraform-provider-aws/blob/7a0664683357fe4a515dc90fa48ec7751ab69cd9/website/docs/d/s3_bucket_object.html.markdown) (accessed 2026-12-06)
- [AWS v4 upgrade guide](https://github.com/hashicorp/terraform-provider-aws/blob/7a0664683357fe4a515dc90fa48ec7751ab69cd9/website/docs/guides/version-4-upgrade.html.md#data-source-aws_s3_bucket_object) (accessed 2026-12-06)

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

This page is generated from [`registry/terraform.json`](https://github.com/velella-sh/offing/blob/main/registry/terraform.json), rule `terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html",
      "url": "https://velella.sh/offing/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html",
      "headline": "aws_s3_bucket_object was deprecated in Terraform aws 4.0.0 (>=4.0.0|\u003c=6.75.0)… ffd31a9d — dates, impact, migration",
      "description": "HashiCorp's Terraform aws documentation records this deprecation starting at provider version 4.0.0. The range ends at the newest corroborating provider schema.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "terraform",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "aws_s3_bucket_object was deprecated in Terraform aws 4.0.0",
        "identifier": "pkg:generic/hashicorp/terraform-provider-aws/data-source/aws_s3_bucket_object"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AWS S3 object documentation",
          "url": "https://github.com/hashicorp/terraform-provider-aws/blob/7a0664683357fe4a515dc90fa48ec7751ab69cd9/website/docs/d/s3_bucket_object.html.markdown"
        },
        {
          "@type": "CreativeWork",
          "name": "AWS v4 upgrade guide",
          "url": "https://github.com/hashicorp/terraform-provider-aws/blob/7a0664683357fe4a515dc90fa48ec7751ab69cd9/website/docs/guides/version-4-upgrade.html.md#data-source-aws_s3_bucket_object"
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
      "@id": "https://velella.sh/offing/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/terraform.provider.aws.data-source.aws-s3-bucket-object.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/hashicorp/terraform-provider-aws/data-source/aws_s3_bucket_object?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2022-02-10. Affected versions: vers:semver/>=4.0.0|\u003c=6.75.0. Source: AWS S3 object documentation (https://github.com/hashicorp/terraform-provider-aws/blob/7a0664683357fe4a515dc90fa48ec7751ab69cd9/website/docs/d/s3_bucket_object.html.markdown)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/hashicorp/terraform-provider-aws/data-source/aws_s3_bucket_object?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/hashicorp/terraform-provider-aws/data-source/aws_s3_bucket_object."
          }
        }
      ]
    }
  ]
}
</script>
