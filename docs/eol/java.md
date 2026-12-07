---
title: "Is Java end of life? — versions, dates, sources"
description: "Some Java releases are end of life. Bundled Nashorn scripting is removed as of 2020-09-15. This page lists 7 reviewed lifecycle rules for pkg:generic/java, with the status, date, and source for each."
permalink: "/eol/java.html"
canonical_url: "https://velella.sh/offing/eol/java.html"
---

# Is Java end of life?

**Some Java releases are end of life.** Bundled Nashorn scripting is removed as of 2020-09-15. This page lists 7 reviewed lifecycle rules for `pkg:generic/java`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/java
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Bundled Nashorn scripting is removed](../rules/java.api.nashorn.removed.html) | Removed | 2020-09-15 | `vers:semver/>=15.0.0` | [JEP 372: Remove the Nashorn JavaScript Engine](https://openjdk.org/jeps/372), [OpenJDK Nashorn project README](https://github.com/openjdk/nashorn#readme), [OpenJDK Nashorn changelog](https://github.com/openjdk/nashorn/blob/main/CHANGELOG.md), [OpenJDK 15 general availability schedule](https://openjdk.org/projects/jdk/15/) |
| [Java 26 is no longer supported](../rules/java.jdk.end-of-support-26.html) | End of support | 2026-09-15 | `vers:semver/>=26.0.0\|<27.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [JDK 27 general availability](https://openjdk.org/projects/jdk/27/) |
| [Java 22 to 24 are no longer supported](../rules/java.jdk.end-of-support-22-24.html) | End of support | 2025-09-16 | `vers:semver/>=22.0.0\|<25.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [JDK 23 general availability](https://openjdk.org/projects/jdk/23/), [JDK 24 general availability](https://openjdk.org/projects/jdk/24/), [JDK 25 general availability](https://openjdk.org/projects/jdk/25/) |
| [Java 18 to 20 are no longer supported](../rules/java.jdk.end-of-support-18-20.html) | End of support | 2023-09-19 | `vers:semver/>=18.0.0\|<21.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [JDK 19 general availability](https://openjdk.org/projects/jdk/19/), [JDK 20 general availability](https://openjdk.org/projects/jdk/20/), [JDK 21 general availability](https://openjdk.org/projects/jdk/21/) |
| [Java 12 to 16 are no longer supported](../rules/java.jdk.end-of-support-12-16.html) | End of support | 2021-09-14 | `vers:semver/>=12.0.0\|<17.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [JDK 13 general availability](https://openjdk.org/projects/jdk/13/), [JDK 14 general availability](https://openjdk.org/projects/jdk/14/), [JDK 15 general availability](https://openjdk.org/projects/jdk/15/), [JDK 16 general availability](https://openjdk.org/projects/jdk/16/), [JDK 17 general availability](https://openjdk.org/projects/jdk/17/) |
| [Java 9 and 10 are no longer supported](../rules/java.jdk.end-of-support-9-10.html) | End of support | 2018-09-25 | `vers:semver/>=9.0.0\|<11.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [JDK 10 general availability](https://openjdk.org/projects/jdk/10/), [JDK 11 general availability](https://openjdk.org/projects/jdk/11/) |
| [Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027](../rules/java.jdk.scheduled-end-of-support-27.html) | Scheduled end of life | 2027-03-31 | `vers:semver/>=27.0.0\|<28.0.0` | [Eclipse Temurin support](https://adoptium.net/support/) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/java.html#faq",
  "url": "https://velella.sh/offing/eol/java.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Java end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Java releases are end of life. Bundled Nashorn scripting is removed as of 2020-09-15. This page lists 7 reviewed lifecycle rules for pkg:generic/java, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Java?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/java."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Java dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
