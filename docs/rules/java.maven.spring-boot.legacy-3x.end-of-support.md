---
title: "Spring Boot 3.x is out of open-source support — dates, impact, migration"
description: "Spring Boot 3.x has reached the end of its open-source support lifecycle. The 3.3.x and 3.4.x lines were explicitly marked as the end of OSS support, and 3.5.16 was announced as the last OSS release…"
layout: doc
permalink: "/rules/java.maven.spring-boot.legacy-3x.end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-3x.end-of-support.html"
image: "/assets/og/java.maven.spring-boot.legacy-3x.end-of-support.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/java.maven.spring-boot.legacy-3x.end-of-support.json"
---

# Spring Boot 3.x is out of open-source support

**End of support** as of 2026-06-30. Replacement: Spring Boot 4.1.x. Source: [Spring Boot 3.3.13 — end of open-source support](https://spring.io/blog/2025/06/19/spring-boot-3-3-13-available-now/).

Check a version:

```bash
offing check pkg:maven/org.springframework.boot/spring-boot
```

Spring Boot 3.x has reached the end of its open-source support lifecycle. The 3.3.x and 3.4.x lines were explicitly marked as the end of OSS support, and 3.5.16 was announced as the last OSS release of the 3.5.x generation. Commercial support may be available separately. Upgrade to a supported 4.x line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:maven/org.springframework.boot/spring-boot` |
| Affected versions | `vers:maven/>=3.0.0\|<4.0.0` |
| Date from the source | 2026-06-30 |
| Replacement | Spring Boot 4.1.x |
| Evidence last seen | 2026-10-25 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `java.maven.spring-boot.legacy-3x.end-of-support` |

## Sources

- [Spring Boot 3.3.13 — end of open-source support](https://spring.io/blog/2025/06/19/spring-boot-3-3-13-available-now/) (accessed 2026-12-04)
- [Spring Boot 3.4.13 — end of open-source support](https://spring.io/blog/2025/12/18/spring-boot-3-4-13-available-now/) (accessed 2026-12-04)
- [Spring Boot 3.5.16 — last OSS release of the 3.5.x generation](https://spring.io/blog/2026/06/25/spring-boot-3-5-16-available-now/) (accessed 2026-12-06)
- [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) (accessed 2026-12-06)
- [Spring Boot 3.5 support dates](https://api.spring.io/projects/spring-boot/generations/3.5.x) (accessed 2026-12-06)

## Migration

**Constraints**

- Spring Boot 4 requires Java 17 or later; verify the selected build tool and all third-party starters support the target line.
- Read the Spring Boot 4 migration guide for removed APIs and dependency changes rather than treating this as a version-only bump.

**Steps**

1. **Update Spring Boot to a supported 4.x line.** Update the parent/BOM, direct Spring Boot dependencies, and Spring Boot build plugin to the same supported 4.x release.
2. **Apply the 4.x migration guide.** Resolve migration changes for Spring Framework, Jakarta APIs, auto-configuration, and third-party starters; remove obsolete settings and keep dependency management aligned.

**Verification**

- `./mvnw -B verify || ./gradlew build`: Build and test the application against the selected Spring Boot 4.x release.
- `./mvnw -B dependency:tree || ./gradlew dependencies`: Confirm Spring Boot and Spring Framework dependencies resolve to a compatible 4.x stack.

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Spring Boot 3.1 open-source support ended on 2024-06-30](java.maven.spring-boot.end-of-support-3.1.html)
- [Spring Boot 1.5 commercial support ends on 2020-11-30](java.maven.spring-boot.extended-support-1.5.html)
- [Spring Boot 2.0 commercial support ends on 2020-06-30](java.maven.spring-boot.extended-support-2.0.html)
- [Spring Boot 2.1 commercial support ends on 2021-01-31](java.maven.spring-boot.extended-support-2.1.html)
- [Spring Boot 2.2 commercial support ends on 2022-01-31](java.maven.spring-boot.extended-support-2.2.html)
- [Spring Boot 2.3 commercial support ends on 2022-08-31](java.maven.spring-boot.extended-support-2.3.html)
- [Spring Boot 2.4 commercial support ends on 2023-02-28](java.maven.spring-boot.extended-support-2.4.html)
- [Spring Boot 2.5 commercial support ends on 2023-08-31](java.maven.spring-boot.extended-support-2.5.html)
- [Spring Boot 2.6 commercial support ends on 2024-02-29](java.maven.spring-boot.extended-support-2.6.html)
- [Spring Boot 2.7 commercial support ends on 2029-06-30](java.maven.spring-boot.extended-support-2.7.html)
- [Spring Boot 3.0 commercial support ends on 2024-12-31](java.maven.spring-boot.extended-support-3.0.html)
- [Spring Boot 3.1 commercial support ends on 2025-06-30](java.maven.spring-boot.extended-support-3.1.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.spring-boot.legacy-3x.end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-3x.end-of-support.html",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-3x.end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-3x.end-of-support.html",
      "headline": "Spring Boot 3.x is out of open-source support — dates, impact, migration",
      "description": "Spring Boot 3.x has reached the end of its open-source support lifecycle. The 3.3.x and 3.4.x lines were explicitly marked as the end of OSS support, and 3.5.16 was announced as the last OSS release…",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Spring Boot 3.x is out of open-source support",
        "identifier": "pkg:maven/org.springframework.boot/spring-boot"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 3.3.13 — end of open-source support",
          "url": "https://spring.io/blog/2025/06/19/spring-boot-3-3-13-available-now/"
        },
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 3.4.13 — end of open-source support",
          "url": "https://spring.io/blog/2025/12/18/spring-boot-3-4-13-available-now/"
        },
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 3.5.16 — last OSS release of the 3.5.x generation",
          "url": "https://spring.io/blog/2026/06/25/spring-boot-3-5-16-available-now/"
        },
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 4.1 support dates",
          "url": "https://api.spring.io/projects/spring-boot/generations/4.1.x"
        },
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 3.5 support dates",
          "url": "https://api.spring.io/projects/spring-boot/generations/3.5.x"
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
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-3x.end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-3x.end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.springframework.boot/spring-boot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-06-30. Affected versions: vers:maven/>=3.0.0|\u003c4.0.0. Source: Spring Boot 3.3.13 — end of open-source support (https://spring.io/blog/2025/06/19/spring-boot-3-3-13-available-now/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:maven/org.springframework.boot/spring-boot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Spring Boot 4.1.x"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/org.springframework.boot/spring-boot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/org.springframework.boot/spring-boot."
          }
        }
      ]
    }
  ]
}
</script>
