---
title: "Gradle through 7 end of life — dates, impact, migration"
description: "Gradle lists this major and earlier releases as end of life for open-source fixes. Subscription coverage has its own policy."
layout: doc
permalink: "/rules/java.jvm.gradle.through-7.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.gradle.through-7.html"
image: "/assets/og/java.jvm.gradle.through-7.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.gradle.through-7.json"
---

# Gradle through 7 end of life

**End of life.** The source gives no day. Source: [Gradle support policy](https://gradle.org/releases/).

Check a version:

```bash
offing check pkg:github/gradle/gradle
```

Gradle lists this major and earlier releases as end of life for open-source fixes. Subscription coverage has its own policy.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:github/gradle/gradle` |
| Affected versions | `vers:semver/<8.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.gradle.through-7` |

## Sources

- [Gradle support policy](https://gradle.org/releases/) (accessed 2026-12-20)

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
- [Azure Service Bus for Java (com.microsoft.azure) end of support](java.azure-servicebus.end-of-support.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.gradle.through-7`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.gradle.through-7.html",
      "url": "https://velella.sh/offing/rules/java.jvm.gradle.through-7.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.gradle.through-7.html",
      "headline": "Gradle through 7 end of life — dates, impact, migration",
      "description": "Gradle lists this major and earlier releases as end of life for open-source fixes. Subscription coverage has its own policy.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Gradle through 7 end of life",
        "identifier": "pkg:github/gradle/gradle"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Gradle support policy",
          "url": "https://gradle.org/releases/"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.gradle.through-7.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.gradle.through-7.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/gradle/gradle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/\u003c8.0.0-0. Source: Gradle support policy (https://gradle.org/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/gradle/gradle?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/gradle/gradle."
          }
        }
      ]
    }
  ]
}
</script>
