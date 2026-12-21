---
title: "Eclipse Temurin 27 end of availability — dates, impact, migration"
description: "Eclipse Temurin support policy gives Mar 2027 for end of availability on release line 27."
layout: doc
permalink: "/rules/java.jvm.temurin.27.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.temurin.27.html"
image: "/assets/og/java.jvm.temurin.27.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.temurin.27.json"
---

# Eclipse Temurin 27 end of availability

**Scheduled end of life** as of 2027-03-31. Source: [Eclipse Temurin support policy](https://adoptium.net/support/).

Check a version:

```bash
offing check pkg:generic/eclipse-temurin
```

Eclipse Temurin support policy gives Mar 2027 for end of availability on release line 27.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `java` |
| Component | `pkg:generic/eclipse-temurin` |
| Affected versions | `vers:semver/>=27.0.0\|<28.0.0-0` |
| Date from the source | 2027-03-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.temurin.27` |

## Sources

- [Eclipse Temurin support policy](https://adoptium.net/support/) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Eclipse Temurin 16 end of availability](java.jvm.temurin.16.html)
- [Eclipse Temurin 18 end of availability](java.jvm.temurin.18.html)
- [Eclipse Temurin 19 end of availability](java.jvm.temurin.19.html)
- [Eclipse Temurin 20 end of availability](java.jvm.temurin.20.html)
- [Eclipse Temurin 22 end of availability](java.jvm.temurin.22.html)
- [Eclipse Temurin 23 end of availability](java.jvm.temurin.23.html)
- [Eclipse Temurin 24 end of availability](java.jvm.temurin.24.html)
- [Eclipse Temurin 26 end of availability](java.jvm.temurin.26.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.temurin.27`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.temurin.27.html",
      "url": "https://velella.sh/offing/rules/java.jvm.temurin.27.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.temurin.27.html",
      "headline": "Eclipse Temurin 27 end of availability — dates, impact, migration",
      "description": "Eclipse Temurin support policy gives Mar 2027 for end of availability on release line 27.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "java",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Eclipse Temurin 27 end of availability",
        "identifier": "pkg:generic/eclipse-temurin"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Eclipse Temurin support policy",
          "url": "https://adoptium.net/support/"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.temurin.27.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.temurin.27.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/eclipse-temurin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-03-31. Affected versions: vers:semver/>=27.0.0|\u003c28.0.0-0. Source: Eclipse Temurin support policy (https://adoptium.net/support/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/eclipse-temurin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/eclipse-temurin."
          }
        }
      ]
    }
  ]
}
</script>
