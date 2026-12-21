---
title: "Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027 — dates, impact, migration"
description: "The Eclipse Temurin support page lists Java 27 End of Availability as March 2027 (month precision; no day-of-month is published)."
layout: doc
permalink: "/rules/java.jdk.scheduled-end-of-support-27.html"
canonical_url: "https://velella.sh/offing/rules/java.jdk.scheduled-end-of-support-27.html"
image: "/assets/og/java.jdk.scheduled-end-of-support-27.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/java.jdk.scheduled-end-of-support-27.json"
---

# Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027

**Scheduled end of life** as of 2027-03-31. Replacement: Java 28 after it reaches Temurin general availability. Check project compatibility before moving to Java 25 LTS.. Source: [Eclipse Temurin support](https://adoptium.net/support/).

Check a version:

```bash
offing check pkg:generic/java
```

The Eclipse Temurin support page lists Java 27 End of Availability as March 2027 (month precision; no day-of-month is published). This rule uses Temurin availability dates only and does not mix vendor roadmaps.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `java` |
| Component | `pkg:generic/java` |
| Affected versions | `vers:semver/>=27.0.0\|<28.0.0` |
| Date from the source | 2027-03-31 |
| Replacement | Java 28 after it reaches Temurin general availability. Check project compatibility before moving to Java 25 LTS. |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `java.jdk.scheduled-end-of-support-27` |

## Sources

- [Eclipse Temurin support](https://adoptium.net/support/) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep the JDK in the build files, the version pin files, CI, and container images on one supported release; a long-term-support release avoids repeating this migration every six months.
- Check that the Gradle or Maven version in the project can run on the target JDK (the Gradle compatibility matrix lists the supported Java versions).
- A compile level (`maven.compiler.release`, `sourceCompatibility`) is not the JDK that runs the code: lower it only if the code must still run on an older runtime.

**Steps**

1. **Move the reported declaration to a supported JDK.** Update the build file or version pin to a newer Temurin JDK once generally available. Check compatibility before choosing Java 25 LTS, which is an older feature release.
2. **Align the other JDK declarations.** Update every other pom.xml, Gradle toolchain, `.java-version`, `.sdkmanrc`, `.tool-versions`, CI JDK setup, and container base image that names the old release, so the repository agrees.

**Verification**

- `./mvnw -B verify || ./gradlew build`: Build and test the project on the new JDK with the wrapper the project uses.
- `java -version`: Confirm the JDK on the path (or the one the toolchain selects) is the intended release.

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Java 12 to 16 are no longer supported](java.jdk.end-of-support-12-16.html)
- [Java 18 to 20 are no longer supported](java.jdk.end-of-support-18-20.html)
- [Java 22 to 24 are no longer supported](java.jdk.end-of-support-22-24.html)
- [Java 26 is no longer supported](java.jdk.end-of-support-26.html)
- [Java 9 and 10 are no longer supported](java.jdk.end-of-support-9-10.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jdk.scheduled-end-of-support-27`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jdk.scheduled-end-of-support-27.html",
      "url": "https://velella.sh/offing/rules/java.jdk.scheduled-end-of-support-27.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jdk.scheduled-end-of-support-27.html",
      "headline": "Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027 — dates, impact, migration",
      "description": "The Eclipse Temurin support page lists Java 27 End of Availability as March 2027 (month precision; no day-of-month is published).",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "java",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027",
        "identifier": "pkg:generic/java"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Eclipse Temurin support",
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
      "@id": "https://velella.sh/offing/rules/java.jdk.scheduled-end-of-support-27.html#faq",
      "url": "https://velella.sh/offing/rules/java.jdk.scheduled-end-of-support-27.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-03-31. Affected versions: vers:semver/>=27.0.0|\u003c28.0.0. Source: Eclipse Temurin support (https://adoptium.net/support/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Java 28 after it reaches Temurin general availability. Check project compatibility before moving to Java 25 LTS."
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
