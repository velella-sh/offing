---
title: "Amazon Corretto 25 end of life — dates, impact, migration"
description: "Amazon Corretto support policy gives October 2032 for end of life on release line 25."
layout: doc
permalink: "/rules/java.jvm.corretto.25.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.corretto.25.html"
image: "/assets/og/java.jvm.corretto.25.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.corretto.25.json"
---

# Amazon Corretto 25 end of life

**Scheduled end of life** as of 2032-10-31. Source: [Amazon Corretto support policy](https://aws.amazon.com/corretto/faqs/).

Check a version:

```bash
offing check pkg:generic/amazon-corretto
```

Amazon Corretto support policy gives October 2032 for end of life on release line 25.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `java` |
| Component | `pkg:generic/amazon-corretto` |
| Affected versions | `vers:semver/>=25.0.0\|<26.0.0-0` |
| Date from the source | 2032-10-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.corretto.25` |

## Sources

- [Amazon Corretto support policy](https://aws.amazon.com/corretto/faqs/) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon Corretto 11 end of life](java.jvm.corretto.11.html)
- [Amazon Corretto 17 end of life](java.jvm.corretto.17.html)
- [Amazon Corretto 21 end of life](java.jvm.corretto.21.html)
- [Amazon Corretto 26 end of life](java.jvm.corretto.26.html)
- [Amazon Corretto 27 end of life](java.jvm.corretto.27.html)
- [Amazon Corretto 8 end of life](java.jvm.corretto.8.html)

### Same ecosystem

- [Bundled Nashorn scripting is removed](java.api.nashorn.removed.html)
- [AWS SDK for Java 1.x (aws-java-sdk-bom) end of support](java.aws-java-sdk-bom.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-core) end of support](java.aws-java-sdk-core.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support](java.aws-java-sdk-dynamodb.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-ec2) end of support](java.aws-java-sdk-ec2.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-s3) end of support](java.aws-java-sdk-s3.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk) end of support](java.aws-java-sdk.end-of-support-1.html)
- [Azure Service Bus for Java (com.microsoft.azure) end of support](java.azure-servicebus.end-of-support.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.corretto.25`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.corretto.25.html",
      "url": "https://velella.sh/offing/rules/java.jvm.corretto.25.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.corretto.25.html",
      "headline": "Amazon Corretto 25 end of life — dates, impact, migration",
      "description": "Amazon Corretto support policy gives October 2032 for end of life on release line 25.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "java",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon Corretto 25 end of life",
        "identifier": "pkg:generic/amazon-corretto"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon Corretto support policy",
          "url": "https://aws.amazon.com/corretto/faqs/"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/java.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/java.jvm.corretto.25.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.corretto.25.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/amazon-corretto?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2032-10-31. Affected versions: vers:semver/>=25.0.0|\u003c26.0.0-0. Source: Amazon Corretto support policy (https://aws.amazon.com/corretto/faqs/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/amazon-corretto?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/amazon-corretto."
          }
        }
      ]
    }
  ]
}
</script>
