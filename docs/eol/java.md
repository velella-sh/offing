---
title: "Is Java end of life? — versions, dates, sources"
description: "Some Java releases are end of life. Bundled Nashorn scripting is removed. The source gives no day."
permalink: "/eol/java.html"
canonical_url: "https://velella.sh/offing/eol/java.html"
---

# Is Java end of life?

**Some Java releases are end of life.** Bundled Nashorn scripting is removed. The source gives no day. This page lists 7 reviewed lifecycle rules for `pkg:generic/java`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/java
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Bundled Nashorn scripting is removed](../rules/java.api.nashorn.removed.html) | Removed | The source gives no day | `vers:semver/>=15.0.0` | [JEP 372: Remove the Nashorn JavaScript Engine](https://openjdk.org/jeps/372), [OpenJDK Nashorn project README](https://github.com/openjdk/nashorn#readme), [OpenJDK Nashorn changelog](https://github.com/openjdk/nashorn/blob/main/CHANGELOG.md) |
| [Java 12 to 16 are no longer supported](../rules/java.jdk.end-of-support-12-16.html) | End of support | The source gives no day | `vers:semver/>=12.0.0\|<17.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [Eclipse Temurin support](https://adoptium.net/support/) |
| [Java 18 to 20 are no longer supported](../rules/java.jdk.end-of-support-18-20.html) | End of support | The source gives no day | `vers:semver/>=18.0.0\|<21.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [Eclipse Temurin support](https://adoptium.net/support/) |
| [Java 22 to 24 are no longer supported](../rules/java.jdk.end-of-support-22-24.html) | End of support | The source gives no day | `vers:semver/>=22.0.0\|<25.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [Eclipse Temurin support](https://adoptium.net/support/) |
| [Java 26 is no longer supported](../rules/java.jdk.end-of-support-26.html) | End of support | The source gives no day | `vers:semver/>=26.0.0\|<27.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html), [Eclipse Temurin support](https://adoptium.net/support/) |
| [Java 9 and 10 are no longer supported](../rules/java.jdk.end-of-support-9-10.html) | End of support | The source gives no day | `vers:semver/>=9.0.0\|<11.0.0` | [Oracle Java SE Support Roadmap](https://www.oracle.com/java/technologies/java-se-support-roadmap.html) |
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
        "text": "Some Java releases are end of life. Bundled Nashorn scripting is removed. The source gives no day. This page lists 7 reviewed lifecycle rules for pkg:generic/java, with the status, date, and source for each."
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
