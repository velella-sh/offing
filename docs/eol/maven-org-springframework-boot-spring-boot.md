---
title: "Is Spring Boot end of life? — versions, dates, sources"
description: "Spring Boot has releases that are out of support. Spring Boot 3.x is out of open-source support as of 2026-06-30."
permalink: "/eol/maven-org-springframework-boot-spring-boot.html"
canonical_url: "https://velella.sh/offing/eol/maven-org-springframework-boot-spring-boot.html"
---

# Is Spring Boot end of life?

**Spring Boot has releases that are out of support.** Spring Boot 3.x is out of open-source support as of 2026-06-30. This page lists 19 reviewed lifecycle rules for `pkg:maven/org.springframework.boot/spring-boot`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:maven/org.springframework.boot/spring-boot
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Spring Boot 3.x is out of open-source support](../rules/java.maven.spring-boot.legacy-3x.end-of-support.html) | End of support | 2026-06-30 | `vers:maven/>=3.0.0\|<4.0.0` | [Spring Boot 3.3.13 — end of open-source support](https://spring.io/blog/2025/06/19/spring-boot-3-3-13-available-now/), [Spring Boot 3.4.13 — end of open-source support](https://spring.io/blog/2025/12/18/spring-boot-3-4-13-available-now/), [Spring Boot 3.5.16 — last OSS release of the 3.5.x generation](https://spring.io/blog/2026/06/25/spring-boot-3-5-16-available-now/), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x), [Spring Boot 3.5 support dates](https://api.spring.io/projects/spring-boot/generations/3.5.x) |
| [Spring Boot 3.1 open-source support ended on 2024-06-30](../rules/java.maven.spring-boot.end-of-support-3.1.html) | End of support | 2024-06-30 | `vers:maven/>=3.1.0\|<3.2.0` | [Spring Boot 3.1 support dates](https://api.spring.io/projects/spring-boot/generations/3.1.x), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.x is out of open-source support](../rules/java.maven.spring-boot.legacy-2x.end-of-support.html) | End of support | 2023-06-30 | `vers:maven/>=2.0.0\|<3.0.0` | [Spring Boot 2.7.18 and the end of open-source support for 2.x](https://spring.io/blog/2023/11/23/spring-boot-2-7-18-available-now/), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x), [Spring enterprise and open-source support policy](https://enterprise.spring.io/lts-releases/) |
| [Spring Boot 1.x is out of open-source support](../rules/java.maven.spring-boot.legacy-1x.end-of-support.html) | End of support | 2019-08-01 | `vers:maven/>=1.0.0\|<2.0.0` | [Spring Boot 1.x end-of-life announcement](https://spring.io/blog/2019/08/06/it-is-time-goodbye-spring-boot-1-x/), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x), [Spring Boot 1.x EOL announcement (2018-07-30)](https://spring.io/blog/2018/07/30/spring-boot-1-x-eol-aug-1st-2019) |
| [Spring Boot 3.5 commercial support ends on 2032-06-30](../rules/java.maven.spring-boot.extended-support-3.5.html) | End of extended support | 2032-06-30 | `vers:maven/>=3.5.0\|<3.6.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.7 commercial support ends on 2029-06-30](../rules/java.maven.spring-boot.extended-support-2.7.html) | End of extended support | 2029-06-30 | `vers:maven/>=2.7.0\|<2.8.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 3.4 commercial support ends on 2026-12-31](../rules/java.maven.spring-boot.extended-support-3.4.html) | End of extended support | 2026-12-31 | `vers:maven/>=3.4.0\|<3.5.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 3.3 commercial support ends on 2026-06-30](../rules/java.maven.spring-boot.extended-support-3.3.html) | End of extended support | 2026-06-30 | `vers:maven/>=3.3.0\|<3.4.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 3.2 commercial support ends on 2025-12-31](../rules/java.maven.spring-boot.extended-support-3.2.html) | End of extended support | 2025-12-31 | `vers:maven/>=3.2.0\|<3.3.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 3.1 commercial support ends on 2025-06-30](../rules/java.maven.spring-boot.extended-support-3.1.html) | End of extended support | 2025-06-30 | `vers:maven/>=3.1.0\|<3.2.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 3.0 commercial support ends on 2024-12-31](../rules/java.maven.spring-boot.extended-support-3.0.html) | End of extended support | 2024-12-31 | `vers:maven/>=3.0.0\|<3.1.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.6 commercial support ends on 2024-02-29](../rules/java.maven.spring-boot.extended-support-2.6.html) | End of extended support | 2024-02-29 | `vers:maven/>=2.6.0\|<2.7.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.5 commercial support ends on 2023-08-31](../rules/java.maven.spring-boot.extended-support-2.5.html) | End of extended support | 2023-08-31 | `vers:maven/>=2.5.0\|<2.6.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.4 commercial support ends on 2023-02-28](../rules/java.maven.spring-boot.extended-support-2.4.html) | End of extended support | 2023-02-28 | `vers:maven/>=2.4.0\|<2.5.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.3 commercial support ends on 2022-08-31](../rules/java.maven.spring-boot.extended-support-2.3.html) | End of extended support | 2022-08-31 | `vers:maven/>=2.3.0\|<2.4.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.2 commercial support ends on 2022-01-31](../rules/java.maven.spring-boot.extended-support-2.2.html) | End of extended support | 2022-01-31 | `vers:maven/>=2.2.0\|<2.3.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.1 commercial support ends on 2021-01-31](../rules/java.maven.spring-boot.extended-support-2.1.html) | End of extended support | 2021-01-31 | `vers:maven/>=2.1.0\|<2.2.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 1.5 commercial support ends on 2020-11-30](../rules/java.maven.spring-boot.extended-support-1.5.html) | End of extended support | 2020-11-30 | `vers:maven/>=1.5.0\|<1.6.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |
| [Spring Boot 2.0 commercial support ends on 2020-06-30](../rules/java.maven.spring-boot.extended-support-2.0.html) | End of extended support | 2020-06-30 | `vers:maven/>=2.0.0\|<2.1.0` | [Spring Boot support policy](https://spring.io/projects/spring-boot#support), [Spring Boot 4.1 support dates](https://api.spring.io/projects/spring-boot/generations/4.1.x) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/maven-org-springframework-boot-spring-boot.html#faq",
  "url": "https://velella.sh/offing/eol/maven-org-springframework-boot-spring-boot.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Spring Boot end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Spring Boot has releases that are out of support. Spring Boot 3.x is out of open-source support as of 2026-06-30. This page lists 19 reviewed lifecycle rules for pkg:maven/org.springframework.boot/spring-boot, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Spring Boot?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:maven/org.springframework.boot/spring-boot."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Spring Boot dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
