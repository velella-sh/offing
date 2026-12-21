---
title: "Kotlin JVM standard library 2.4 end of JVM library security support — dates, impact, migration"
description: "Kotlin JVM standard library support policy gives December 3, 2027 for end of JVM library security support on release line 2.4."
layout: doc
permalink: "/rules/java.jvm.kotlin.2.4.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.kotlin.2.4.html"
image: "/assets/og/java.jvm.kotlin.2.4.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.kotlin.2.4.json"
---

# Kotlin JVM standard library 2.4 end of JVM library security support

**Scheduled end of life** as of 2027-12-03. Source: [Kotlin JVM standard library support policy](https://kotlinlang.org/docs/releases.html).

Check a version:

```bash
offing check pkg:maven/org.jetbrains.kotlin/kotlin-stdlib
```

Kotlin JVM standard library support policy gives December 3, 2027 for end of JVM library security support on release line 2.4.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `java` |
| Component | `pkg:maven/org.jetbrains.kotlin/kotlin-stdlib` |
| Affected versions | `vers:maven/>=2.4.0\|<2.5.0-alpha` |
| Date from the source | 2027-12-03 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.kotlin.2.4` |

## Sources

- [Kotlin JVM standard library support policy](https://kotlinlang.org/docs/releases.html) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Kotlin JVM standard library 2.5 end of JVM library security support](java.jvm.kotlin.2.5.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.kotlin.2.4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.kotlin.2.4.html",
      "url": "https://velella.sh/offing/rules/java.jvm.kotlin.2.4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.kotlin.2.4.html",
      "headline": "Kotlin JVM standard library 2.4 end of JVM library security support — dates, impact, migration",
      "description": "Kotlin JVM standard library support policy gives December 3, 2027 for end of JVM library security support on release line 2.4.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "java",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Kotlin JVM standard library 2.4 end of JVM library security support",
        "identifier": "pkg:maven/org.jetbrains.kotlin/kotlin-stdlib"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Kotlin JVM standard library support policy",
          "url": "https://kotlinlang.org/docs/releases.html"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.kotlin.2.4.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.kotlin.2.4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.jetbrains.kotlin/kotlin-stdlib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-12-03. Affected versions: vers:maven/>=2.4.0|\u003c2.5.0-alpha. Source: Kotlin JVM standard library support policy (https://kotlinlang.org/docs/releases.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/org.jetbrains.kotlin/kotlin-stdlib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/org.jetbrains.kotlin/kotlin-stdlib."
          }
        }
      ]
    }
  ]
}
</script>
