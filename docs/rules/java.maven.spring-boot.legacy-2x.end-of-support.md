---
title: "Spring Boot 2.x is out of open-source support — dates, impact, migration"
description: "Spring Boot 2.x no longer receives regular open-source releases. Spring Boot 2.7 had an extended commercial support period, which is distinct from community OSS support."
layout: doc
permalink: "/rules/java.maven.spring-boot.legacy-2x.end-of-support.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-2x.end-of-support.html"
image: "/assets/og/java.maven.spring-boot.legacy-2x.end-of-support.svg"
review_date: "2026-12-04"
last_modified_at: "2026-12-04"
json_twin: "/rules/java.maven.spring-boot.legacy-2x.end-of-support.json"
---

# Spring Boot 2.x is out of open-source support

**End of support.** The source gives no day. Replacement: Spring Boot 4.1.x. Source: [Spring Boot 2.7.18 and the end of open-source support for 2.x](https://spring.io/blog/2023/11/23/spring-boot-2-7-18-available-now/).

Check a version:

```bash
offing check pkg:maven/org.springframework.boot/spring-boot
```

Spring Boot 2.x no longer receives regular open-source releases. Spring Boot 2.7 had an extended commercial support period, which is distinct from community OSS support. Upgrade to a supported Spring Boot 4.x line and follow the 2.x-to-3.x and 3.x-to-4.x migration guidance.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:maven/org.springframework.boot/spring-boot` |
| Affected versions | `vers:maven/>=2.0.0\|<3.0.0` |
| Date from the source | The source gives no day |
| Replacement | Spring Boot 4.1.x |
| Evidence last seen | 2026-10-25 |
| Reviewed | 2026-12-04 by codex-agent |
| Review due | 2027-06-02 (180 days after the last review) |
| Rule ID | `java.maven.spring-boot.legacy-2x.end-of-support` |

## Sources

- [Spring Boot 2.7.18 and the end of open-source support for 2.x](https://spring.io/blog/2023/11/23/spring-boot-2-7-18-available-now/) (accessed 2026-12-04)
- [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) (accessed 2026-12-04)

## Migration

**Constraints**

- Spring Boot 2.7's extended commercial support does not mean the 2.x line remains in community open-source support.
- Spring Boot 3 requires Java 17 or later and includes the Jakarta EE namespace migration; complete the 2.x-to-3.x changes before moving to 4.x.

**Steps**

1. **Upgrade through Spring Boot 3.x in stages.** Follow the official Spring Boot 3 migration guide, move to Java 17 or later, and migrate Java EE javax APIs to their Jakarta equivalents where required.
2. **Move to a supported 4.x release.** Follow the Spring Boot 4 migration guide, align Spring Framework and managed dependencies, and remove configuration deprecated by the intermediate releases.

**Verification**

- `./mvnw -B verify || ./gradlew build`: Build and run the project's tests after the upgrade.
- `./mvnw -B dependency:tree || ./gradlew dependencies`: Check that the resolved dependency graph uses a consistent supported Spring Boot line.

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
- [Java 12 to 16 are no longer supported](java.jdk.end-of-support-12-16.html)
- [Java 18 to 20 are no longer supported](java.jdk.end-of-support-18-20.html)
- [Java 22 to 24 are no longer supported](java.jdk.end-of-support-22-24.html)
- [Java 26 is no longer supported](java.jdk.end-of-support-26.html)
- [Java 9 and 10 are no longer supported](java.jdk.end-of-support-9-10.html)
- [Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027](java.jdk.scheduled-end-of-support-27.html)
- [Apache Log4j 1.x reached end of life](java.maven.log4j.end-of-life-1x.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.spring-boot.legacy-2x.end-of-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-2x.end-of-support.html",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-2x.end-of-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-2x.end-of-support.html",
      "headline": "Spring Boot 2.x is out of open-source support — dates, impact, migration",
      "description": "Spring Boot 2.x no longer receives regular open-source releases. Spring Boot 2.7 had an extended commercial support period, which is distinct from community OSS support.",
      "inLanguage": "en",
      "dateModified": "2026-12-04",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Spring Boot 2.x is out of open-source support",
        "identifier": "pkg:maven/org.springframework.boot/spring-boot"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Spring Boot 2.7.18 and the end of open-source support for 2.x",
          "url": "https://spring.io/blog/2023/11/23/spring-boot-2-7-18-available-now/"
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
      "@id": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-2x.end-of-support.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.spring-boot.legacy-2x.end-of-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.springframework.boot/spring-boot?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:maven/>=2.0.0|\u003c3.0.0. Source: Spring Boot 2.7.18 and the end of open-source support for 2.x (https://spring.io/blog/2023/11/23/spring-boot-2-7-18-available-now/)."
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
