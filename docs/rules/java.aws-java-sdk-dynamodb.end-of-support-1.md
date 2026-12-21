---
title: "AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support — dates, impact, migration"
description: "AWS SDK for Java 1.x gives 2025-12-31 as the end of support date for AWS SDK for Java 1.x (aws-java-sdk-dynamodb)."
layout: doc
permalink: "/rules/java.aws-java-sdk-dynamodb.end-of-support-1.html"
canonical_url: "https://velella.sh/offing/rules/java.aws-java-sdk-dynamodb.end-of-support-1.html"
image: "/assets/og/java.aws-java-sdk-dynamodb.end-of-support-1.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/java.aws-java-sdk-dynamodb.end-of-support-1.json"
---

# AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support

**End of support** as of 2025-12-31. Replacement: AWS SDK for Java 2.x. Source: [AWS SDK for Java 1.x](https://raw.githubusercontent.com/aws/aws-sdk-java/master/README.md).

Check a version:

```bash
offing check pkg:maven/com.amazonaws/aws-java-sdk-dynamodb
```

AWS SDK for Java 1.x gives 2025-12-31 as the end of support date for AWS SDK for Java 1.x (aws-java-sdk-dynamodb).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:maven/com.amazonaws/aws-java-sdk-dynamodb` |
| Affected versions | `vers:maven/>=1.0.0\|<2.0.0` |
| Date from the source | 2025-12-31 |
| Replacement | AWS SDK for Java 2.x |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-21 by ebb-gates@35, drafted by the `platform-aws-java` importer |
| Review due | 2027-06-19 (180 days after the last review) |
| Rule ID | `java.aws-java-sdk-dynamodb.end-of-support-1` |

## Sources

- [AWS SDK for Java 1.x](https://raw.githubusercontent.com/aws/aws-sdk-java/master/README.md) (accessed 2026-12-21)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Bundled Nashorn scripting is removed](java.api.nashorn.removed.html)
- [AWS SDK for Java 1.x (aws-java-sdk-bom) end of support](java.aws-java-sdk-bom.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-core) end of support](java.aws-java-sdk-core.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-ec2) end of support](java.aws-java-sdk-ec2.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-s3) end of support](java.aws-java-sdk-s3.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk) end of support](java.aws-java-sdk.end-of-support-1.html)
- [Azure Service Bus for Java (com.microsoft.azure) end of support](java.azure-servicebus.end-of-support.html)
- [Maven 3.9.10 is removed from ASF download servers](java.cle.maven.21649.203ac0f414b3d2f4.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.aws-java-sdk-dynamodb.end-of-support-1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.aws-java-sdk-dynamodb.end-of-support-1.html",
      "url": "https://velella.sh/offing/rules/java.aws-java-sdk-dynamodb.end-of-support-1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.aws-java-sdk-dynamodb.end-of-support-1.html",
      "headline": "AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support — dates, impact, migration",
      "description": "AWS SDK for Java 1.x gives 2025-12-31 as the end of support date for AWS SDK for Java 1.x (aws-java-sdk-dynamodb).",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support",
        "identifier": "pkg:maven/com.amazonaws/aws-java-sdk-dynamodb"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "AWS SDK for Java 1.x",
          "url": "https://raw.githubusercontent.com/aws/aws-sdk-java/master/README.md"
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
      "@id": "https://velella.sh/offing/rules/java.aws-java-sdk-dynamodb.end-of-support-1.html#faq",
      "url": "https://velella.sh/offing/rules/java.aws-java-sdk-dynamodb.end-of-support-1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/com.amazonaws/aws-java-sdk-dynamodb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2025-12-31. Affected versions: vers:maven/>=1.0.0|\u003c2.0.0. Source: AWS SDK for Java 1.x (https://raw.githubusercontent.com/aws/aws-sdk-java/master/README.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:maven/com.amazonaws/aws-java-sdk-dynamodb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "AWS SDK for Java 2.x"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/com.amazonaws/aws-java-sdk-dynamodb?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/com.amazonaws/aws-java-sdk-dynamodb."
          }
        }
      ]
    }
  ]
}
</script>
