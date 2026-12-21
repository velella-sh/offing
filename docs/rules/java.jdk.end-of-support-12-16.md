---
title: "Java 12 to 16 are no longer supported — dates, impact, migration"
description: "The Oracle Java SE Support Roadmap lists Java 12 to 16 as non-LTS releases whose Premier Support ended between September 2019 and September 2021."
layout: doc
permalink: "/rules/java.jdk.end-of-support-12-16.html"
canonical_url: "https://velella.sh/offing/rules/java.jdk.end-of-support-12-16.html"
image: "/assets/og/java.jdk.end-of-support-12-16.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/java.jdk.end-of-support-12-16.json"
---

# Java 12 to 16 are no longer supported

**End of support** as of 2021-09-14. Replacement: Java 25 (LTS) or later. Source: [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html).

Check a version:

```bash
offing check pkg:generic/java
```

The Oracle Java SE Support Roadmap lists Java 12 to 16 as non-LTS releases whose Premier Support ended between September 2019 and September 2021. It says a previous non-LTS release is superseded once a new feature release is made available.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:generic/java` |
| Affected versions | `vers:semver/>=12.0.0\|<17.0.0` |
| Date from the source | 2021-09-14 |
| Replacement | Java 25 (LTS) or later |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `java.jdk.end-of-support-12-16` |

## Sources

- [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html) (accessed 2026-12-05)
- [JDK 13 general availability](https://openjdk.org/projects/jdk/13/) (accessed 2026-12-05)
- [JDK 14 general availability](https://openjdk.org/projects/jdk/14/) (accessed 2026-12-05)
- [JDK 15 general availability](https://openjdk.org/projects/jdk/15/) (accessed 2026-12-05)
- [JDK 16 general availability](https://openjdk.org/projects/jdk/16/) (accessed 2026-12-05)
- [JDK 17 general availability](https://openjdk.org/projects/jdk/17/) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the JDK in the build files, the version pin files, CI, and container images on one supported release; a long-term-support release avoids repeating this migration every six months.
- Check that the Gradle or Maven version in the project can run on the target JDK (the Gradle compatibility matrix lists the supported Java versions).
- A compile level (`maven.compiler.release`, `sourceCompatibility`) is not the JDK that runs the code: lower it only if the code must still run on an older runtime.

**Steps**

1. **Move the reported declaration to a supported JDK.** Change the reported version to a long-term-support release (see the replacement) in the build file or the version pin file.
2. **Align the other JDK declarations.** Update every other pom.xml, Gradle toolchain, `.java-version`, `.sdkmanrc`, `.tool-versions`, CI JDK setup, and container base image that names the old release, so the repository agrees.

**Verification**

- `./mvnw -B verify || ./gradlew build`: Build and test the project on the new JDK with the wrapper the project uses.
- `java -version`: Confirm the JDK on the path (or the one the toolchain selects) is the intended release.

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Java 18 to 20 are no longer supported](java.jdk.end-of-support-18-20.html)
- [Java 22 to 24 are no longer supported](java.jdk.end-of-support-22-24.html)
- [Java 26 is no longer supported](java.jdk.end-of-support-26.html)
- [Java 9 and 10 are no longer supported](java.jdk.end-of-support-9-10.html)
- [Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027](java.jdk.scheduled-end-of-support-27.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jdk.end-of-support-12-16`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jdk.end-of-support-12-16.html",
      "url": "https://velella.sh/offing/rules/java.jdk.end-of-support-12-16.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jdk.end-of-support-12-16.html",
      "headline": "Java 12 to 16 are no longer supported — dates, impact, migration",
      "description": "The Oracle Java SE Support Roadmap lists Java 12 to 16 as non-LTS releases whose Premier Support ended between September 2019 and September 2021.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Java 12 to 16 are no longer supported",
        "identifier": "pkg:generic/java"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Oracle Java SE Support Roadmap",
          "url": "https://www.oracle.com/java/technologies/java-se-support-roadmap.html"
        },
        {
          "@type": "CreativeWork",
          "name": "JDK 13 general availability",
          "url": "https://openjdk.org/projects/jdk/13/"
        },
        {
          "@type": "CreativeWork",
          "name": "JDK 14 general availability",
          "url": "https://openjdk.org/projects/jdk/14/"
        },
        {
          "@type": "CreativeWork",
          "name": "JDK 15 general availability",
          "url": "https://openjdk.org/projects/jdk/15/"
        },
        {
          "@type": "CreativeWork",
          "name": "JDK 16 general availability",
          "url": "https://openjdk.org/projects/jdk/16/"
        },
        {
          "@type": "CreativeWork",
          "name": "JDK 17 general availability",
          "url": "https://openjdk.org/projects/jdk/17/"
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
      "@id": "https://velella.sh/offing/rules/java.jdk.end-of-support-12-16.html#faq",
      "url": "https://velella.sh/offing/rules/java.jdk.end-of-support-12-16.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2021-09-14. Affected versions: vers:semver/>=12.0.0|\u003c17.0.0. Source: Oracle Java SE Support Roadmap (https://www.oracle.com/java/technologies/java-se-support-roadmap.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Java 25 (LTS) or later"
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
