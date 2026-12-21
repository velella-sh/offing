---
title: "Spring Boot 1.x is out of open-source support — dates, impact, migration"
description: "Spring Boot 1.x has reached the end of its open-source support lifecycle. Upgrade to a supported Spring Boot 4.x line; assess the 1.x-to-4.x migration in stages because it crosses multiple major…"
layout: doc
permalink: "/rules/java.maven.spring-boot.legacy-1x.end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-1x.end-of-support.html"
image: "/assets/og/java.maven.spring-boot.legacy-1x.end-of-support.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/java.maven.spring-boot.legacy-1x.end-of-support.json"
---

# Spring Boot 1.x is out of open-source support

**End of support** as of 2019-08-01. Replacement: Spring Boot 4.1.x. Source: [Spring Boot 1.x end-of-life announcement](https://spring.io/blog/2019/08/06/it-is-time-goodbye-spring-boot-1-x/).

Check a version:

```bash
offing check pkg:maven/org.springframework.boot/spring-boot
```

Spring Boot 1.x has reached the end of its open-source support lifecycle. Upgrade to a supported Spring Boot 4.x line; assess the 1.x-to-4.x migration in stages because it crosses multiple major releases. Commercial support availability is separate from community OSS support.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:maven/org.springframework.boot/spring-boot` |
| Affected versions | `vers:maven/>=1.0.0\|<2.0.0` |
| Date from the source | 2019-08-01 |
| Replacement | Spring Boot 4.1.x |
| Evidence last seen | 2026-10-25 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `java.maven.spring-boot.legacy-1x.end-of-support` |

## Sources

- [Spring Boot 1.x end-of-life announcement](https://spring.io/blog/2019/08/06/it-is-time-goodbye-spring-boot-1-x/) (accessed 2026-12-06)
- [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) (accessed 2026-12-06)
- [Spring Boot 1.x EOL announcement (2018-07-30)](https://spring.io/blog/2018/07/30/spring-boot-1-x-eol-aug-1st-2019) (accessed 2026-12-06)

## Migration

**Constraints**

- This finding describes open-source support, not whether a commercial support contract exists.
- Do not jump directly across several major versions without reviewing each intervening migration guide and compatibility requirements.

**Steps**

1. **Plan the major-version upgrade.** Inventory Spring Boot, Spring Framework, Java, build-tool, and managed dependency versions. Read each Spring Boot migration guide between the current version and the selected 4.x target.
2. **Align Spring Boot declarations.** Update the Spring Boot dependency, parent/BOM, plugin, and related build declarations consistently, then resolve and remove obsolete configuration using the migration guides.

**Verification**

- `./mvnw -B verify || ./gradlew build`: Build and run the project's tests after the staged upgrade.
- `./mvnw -B dependency:tree || ./gradlew dependencies`: Review the resolved Spring dependency graph for mixed or obsolete versions.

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.spring-boot.legacy-1x.end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-1x.end-of-support.html",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-1x.end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-1x.end-of-support.html",
      "headline": "Spring Boot 1.x is out of open-source support — dates, impact, migration",
      "description": "Spring Boot 1.x has reached the end of its open-source support lifecycle. Upgrade to a supported Spring Boot 4.x line; assess the 1.x-to-4.x migration in stages because it crosses multiple major…",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Spring Boot 1.x is out of open-source support",
        "identifier": "pkg:maven/org.springframework.boot/spring-boot"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 1.x end-of-life announcement",
          "url": "https://spring.io/blog/2019/08/06/it-is-time-goodbye-spring-boot-1-x/"
        },
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 4.1 support dates",
          "url": "https://api.spring.io/projects/spring-boot/generations/4.1.x"
        },
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 1.x EOL announcement (2018-07-30)",
          "url": "https://spring.io/blog/2018/07/30/spring-boot-1-x-eol-aug-1st-2019"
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
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-1x.end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-1x.end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.springframework.boot/spring-boot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2019-08-01. Affected versions: vers:maven/>=1.0.0|\u003c2.0.0. Source: Spring Boot 1.x end-of-life announcement (https://spring.io/blog/2019/08/06/it-is-time-goodbye-spring-boot-1-x/)."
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
