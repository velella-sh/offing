---
title: "Spring Boot 2.5 commercial support ends on 2023-08-31 — dates, impact, migration"
description: "Commercial enterprise support for Spring Boot 2.5 ends on 2023-08-31."
layout: doc
permalink: "/rules/java.maven.spring-boot.extended-support-2.5.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.spring-boot.extended-support-2.5.html"
image: "/assets/og/java.maven.spring-boot.extended-support-2.5.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/java.maven.spring-boot.extended-support-2.5.json"
---

# Spring Boot 2.5 commercial support ends on 2023-08-31

**End of extended support** as of 2023-08-31. Replacement: Spring Boot 4.1.x. Source: [Spring Boot support policy](https://spring.io/projects/spring-boot#support).

Check a version:

```bash
offing check pkg:maven/org.springframework.boot/spring-boot
```

Commercial enterprise support for Spring Boot 2.5 ends on 2023-08-31.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | medium |
| Ecosystem | `java` |
| Component | `pkg:maven/org.springframework.boot/spring-boot` |
| Affected versions | `vers:maven/>=2.5.0\|<2.6.0` |
| Date from the source | 2023-08-31 |
| Replacement | Spring Boot 4.1.x |
| Evidence last seen | 2026-11-27 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `java.maven.spring-boot.extended-support-2.5` |

## Sources

- [Spring Boot support policy](https://spring.io/projects/spring-boot#support) (accessed 2026-11-27)
- [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) (accessed 2026-12-06)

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
- [Spring Boot 2.6 commercial support ends on 2024-02-29](java.maven.spring-boot.extended-support-2.6.html)
- [Spring Boot 2.7 commercial support ends on 2029-06-30](java.maven.spring-boot.extended-support-2.7.html)
- [Spring Boot 3.0 commercial support ends on 2024-12-31](java.maven.spring-boot.extended-support-3.0.html)
- [Spring Boot 3.1 commercial support ends on 2025-06-30](java.maven.spring-boot.extended-support-3.1.html)
- [Spring Boot 3.2 commercial support ends on 2025-12-31](java.maven.spring-boot.extended-support-3.2.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.spring-boot.extended-support-2.5`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.extended-support-2.5.html",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.extended-support-2.5.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.spring-boot.extended-support-2.5.html",
      "headline": "Spring Boot 2.5 commercial support ends on 2023-08-31 — dates, impact, migration",
      "description": "Commercial enterprise support for Spring Boot 2.5 ends on 2023-08-31.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-extended-support",
        "java",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Spring Boot 2.5 commercial support ends on 2023-08-31",
        "identifier": "pkg:maven/org.springframework.boot/spring-boot"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Spring Boot support policy",
          "url": "https://spring.io/projects/spring-boot#support"
        },
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 4.1 support dates",
          "url": "https://api.spring.io/projects/spring-boot/generations/4.1.x"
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
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.extended-support-2.5.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.extended-support-2.5.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.springframework.boot/spring-boot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2023-08-31. Affected versions: vers:maven/>=2.5.0|\u003c2.6.0. Source: Spring Boot support policy (https://spring.io/projects/spring-boot#support)."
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
