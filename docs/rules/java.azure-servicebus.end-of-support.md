---
title: "Azure Service Bus for Java (com.microsoft.azure) end of support — dates, impact, migration"
description: "Microsoft Service Bus library retirement gives 2026-09-30 as the end of support date for Azure Service Bus for Java (com.microsoft.azure)."
layout: doc
permalink: "/rules/java.azure-servicebus.end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/java.azure-servicebus.end-of-support.html"
image: "/assets/og/java.azure-servicebus.end-of-support.svg"
review_date: "2026-12-21"
last_modified_at: "2026-12-21"
json_twin: "/rules/java.azure-servicebus.end-of-support.json"
---

# Azure Service Bus for Java (com.microsoft.azure) end of support

**End of support** as of 2026-09-30. Replacement: com.azure\:azure-messaging-servicebus. Source: [Microsoft Service Bus library retirement](https://learn.microsoft.com/en-us/azure/service-bus-messaging/service-bus-amqp-dotnet).

Check a version:

```bash
offing check pkg:maven/com.microsoft.azure/azure-servicebus
```

Microsoft Service Bus library retirement gives 2026-09-30 as the end of support date for Azure Service Bus for Java (com.microsoft.azure).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:maven/com.microsoft.azure/azure-servicebus` |
| Affected versions | `vers:maven/*` |
| Date from the source | 2026-09-30 |
| Replacement | com.azure\:azure-messaging-servicebus |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-21 by ebb-gates@35, drafted by the `platform-azure-servicebus` importer |
| Review due | 2027-06-19 (180 days after the last review) |
| Rule ID | `java.azure-servicebus.end-of-support` |

## Sources

- [Microsoft Service Bus library retirement](https://learn.microsoft.com/en-us/azure/service-bus-messaging/service-bus-amqp-dotnet) (accessed 2026-12-21)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Bundled Nashorn scripting is removed](java.api.nashorn.removed.html)
- [AWS SDK for Java 1.x (aws-java-sdk-bom) end of support](java.aws-java-sdk-bom.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-core) end of support](java.aws-java-sdk-core.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support](java.aws-java-sdk-dynamodb.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-ec2) end of support](java.aws-java-sdk-ec2.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-s3) end of support](java.aws-java-sdk-s3.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk) end of support](java.aws-java-sdk.end-of-support-1.html)
- [Maven 3.9.10 is removed from ASF download servers](java.cle.maven.21649.203ac0f414b3d2f4.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.azure-servicebus.end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.azure-servicebus.end-of-support.html",
      "url": "https://velella.sh/offing/rules/java.azure-servicebus.end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.azure-servicebus.end-of-support.html",
      "headline": "Azure Service Bus for Java (com.microsoft.azure) end of support — dates, impact, migration",
      "description": "Microsoft Service Bus library retirement gives 2026-09-30 as the end of support date for Azure Service Bus for Java (com.microsoft.azure).",
      "inLanguage": "en",
      "dateModified": "2026-12-21",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azure Service Bus for Java (com.microsoft.azure) end of support",
        "identifier": "pkg:maven/com.microsoft.azure/azure-servicebus"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft Service Bus library retirement",
          "url": "https://learn.microsoft.com/en-us/azure/service-bus-messaging/service-bus-amqp-dotnet"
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
      "@id": "https://velella.sh/offing/rules/java.azure-servicebus.end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/java.azure-servicebus.end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/com.microsoft.azure/azure-servicebus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-30. Affected versions: vers:maven/*. Source: Microsoft Service Bus library retirement (https://learn.microsoft.com/en-us/azure/service-bus-messaging/service-bus-amqp-dotnet)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:maven/com.microsoft.azure/azure-servicebus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "com.azure:azure-messaging-servicebus"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/com.microsoft.azure/azure-servicebus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/com.microsoft.azure/azure-servicebus."
          }
        }
      ]
    }
  ]
}
</script>
