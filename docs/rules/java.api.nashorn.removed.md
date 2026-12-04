---
title: "Bundled Nashorn scripting is removed — dates, impact, migration"
description: "JDK 15 removed its bundled Nashorn JavaScript engine, including the jdk.nashorn.api.scripting package."
layout: doc
permalink: "/rules/java.api.nashorn.removed.html"
canonical_url: "https://velella.sh/offing/rules/java.api.nashorn.removed.html"
image: "/assets/og/java.api.nashorn.removed.svg"
review_date: "2026-12-04"
last_modified_at: "2026-12-04"
json_twin: "/rules/java.api.nashorn.removed.json"
---

# Bundled Nashorn scripting is removed

**Removed.** The source gives no day. Replacement: Use standalone OpenJDK Nashorn and migrate imports from jdk.nashorn to org.openjdk.nashorn.. Source: [JEP 372: Remove the Nashorn JavaScript Engine](https://openjdk.org/jeps/372).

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
| Date from the source | The source gives no day |
| Replacement | Use standalone OpenJDK Nashorn and migrate imports from jdk.nashorn to org.openjdk.nashorn. |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-04 by codex-agent |
| Review due | 2027-06-02 (180 days after the last review) |
| Rule ID | `java.api.nashorn.removed` |

## Sources

- [JEP 372: Remove the Nashorn JavaScript Engine](https://openjdk.org/jeps/372) (accessed 2026-12-04)
- [OpenJDK Nashorn project README](https://github.com/openjdk/nashorn#readme) (accessed 2026-12-04)
- [OpenJDK Nashorn changelog](https://github.com/openjdk/nashorn/blob/main/CHANGELOG.md) (accessed 2026-12-04)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Java 12 to 16 are no longer supported](java.jdk.end-of-support-12-16.html)
- [Java 18 to 20 are no longer supported](java.jdk.end-of-support-18-20.html)
- [Java 22 to 24 are no longer supported](java.jdk.end-of-support-22-24.html)
- [Java 26 is no longer supported](java.jdk.end-of-support-26.html)
- [Java 9 and 10 are no longer supported](java.jdk.end-of-support-9-10.html)
- [Eclipse Temurin / OpenJDK 27 reaches end of availability in March 2027](java.jdk.scheduled-end-of-support-27.html)
- [Apache Log4j 1.x reached end of life](java.maven.log4j.end-of-life-1x.html)
- [mysql\:mysql-connector-java has moved to com.mysql\:mysql-connector-j](java.maven.mysql.mysql-connector-java.relocated.html)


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
      "dateModified": "2026-12-04",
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
            "text": "Removed. The source gives no day. Affected versions: vers:semver/>=15.0.0. Source: JEP 372: Remove the Nashorn JavaScript Engine (https://openjdk.org/jeps/372)."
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
