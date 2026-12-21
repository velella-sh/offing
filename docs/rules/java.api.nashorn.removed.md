---
title: "Bundled Nashorn scripting is removed — dates, impact, migration"
description: "JDK 15 removed its bundled Nashorn JavaScript engine, including the jdk.nashorn.api.scripting package."
layout: doc
permalink: "/rules/java.api.nashorn.removed.html"
canonical_url: "https://velella.sh/offing/rules/java.api.nashorn.removed.html"
image: "/assets/og/java.api.nashorn.removed.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/java.api.nashorn.removed.json"
---

# Bundled Nashorn scripting is removed

**Removed** as of 2020-09-15. Replacement: Use standalone OpenJDK Nashorn and migrate imports from jdk.nashorn to org.openjdk.nashorn.. Source: [JEP 372: Remove the Nashorn JavaScript Engine](https://openjdk.org/jeps/372).

Check a version:

```bash
offing check pkg:generic/java
```

JDK 15 removed its bundled Nashorn JavaScript engine, including the jdk.nashorn.api.scripting package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:generic/java` |
| Affected versions | `vers:semver/>=15.0.0` |
| Date from the source | 2020-09-15 |
| Replacement | Use standalone OpenJDK Nashorn and migrate imports from jdk.nashorn to org.openjdk.nashorn. |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `java.api.nashorn.removed` |

## Sources

- [JEP 372: Remove the Nashorn JavaScript Engine](https://openjdk.org/jeps/372) (accessed 2026-12-05)
- [OpenJDK Nashorn project README](https://github.com/openjdk/nashorn#readme) (accessed 2026-12-05)
- [OpenJDK Nashorn changelog](https://github.com/openjdk/nashorn/blob/main/CHANGELOG.md) (accessed 2026-12-05)
- [OpenJDK 15 general availability schedule](https://openjdk.org/projects/jdk/15/) (accessed 2026-12-05)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [AWS SDK for Java 1.x (aws-java-sdk-bom) end of support](java.aws-java-sdk-bom.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-core) end of support](java.aws-java-sdk-core.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support](java.aws-java-sdk-dynamodb.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-ec2) end of support](java.aws-java-sdk-ec2.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-s3) end of support](java.aws-java-sdk-s3.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk) end of support](java.aws-java-sdk.end-of-support-1.html)
- [Azure Service Bus for Java (com.microsoft.azure) end of support](java.azure-servicebus.end-of-support.html)
- [Maven 3.9.10 is removed from ASF download servers](java.cle.maven.21649.203ac0f414b3d2f4.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.api.nashorn.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.api.nashorn.removed.html",
      "url": "https://velella.sh/offing/rules/java.api.nashorn.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.api.nashorn.removed.html",
      "headline": "Bundled Nashorn scripting is removed — dates, impact, migration",
      "description": "JDK 15 removed its bundled Nashorn JavaScript engine, including the jdk.nashorn.api.scripting package.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "removed",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Bundled Nashorn scripting is removed",
        "identifier": "pkg:generic/java"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "JEP 372: Remove the Nashorn JavaScript Engine",
          "url": "https://openjdk.org/jeps/372"
        },
        {
          "@type": "CreativeWork",
          "name": "OpenJDK Nashorn project README",
          "url": "https://github.com/openjdk/nashorn#readme"
        },
        {
          "@type": "CreativeWork",
          "name": "OpenJDK Nashorn changelog",
          "url": "https://github.com/openjdk/nashorn/blob/main/CHANGELOG.md"
        },
        {
          "@type": "CreativeWork",
          "name": "OpenJDK 15 general availability schedule",
          "url": "https://openjdk.org/projects/jdk/15/"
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
      "@id": "https://velella.sh/offing/rules/java.api.nashorn.removed.html#faq",
      "url": "https://velella.sh/offing/rules/java.api.nashorn.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2020-09-15. Affected versions: vers:semver/>=15.0.0. Source: JEP 372: Remove the Nashorn JavaScript Engine (https://openjdk.org/jeps/372)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Use standalone OpenJDK Nashorn and migrate imports from jdk.nashorn to org.openjdk.nashorn."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/java."
          }
        }
      ]
    }
  ]
}
</script>
