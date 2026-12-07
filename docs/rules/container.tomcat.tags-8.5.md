---
title: "tomcat official image release line 8.5 has ended — dates, impact, migration"
description: "The vendor marks the product release used by these tags as end-of-life on 2024-03-31. Docker Official Images declares the affected tags at the recorded commit."
layout: doc
permalink: "/rules/container.tomcat.tags-8.5.html"
canonical_url: "https://velella.sh/offing/rules/container.tomcat.tags-8.5.html"
image: "/assets/og/container.tomcat.tags-8.5.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.tomcat.tags-8.5.json"
---

# tomcat official image release line 8.5 has ended

**End of life** as of 2024-03-31. Source: [Apache Tomcat 8.5.x end of life](https://tomcat.apache.org/tomcat-85-eol.html).

Check a version:

```bash
offing check pkg:docker/library/tomcat
```

The vendor marks the product release used by these tags as end-of-life on 2024-03-31. Docker Official Images declares the affected tags at the recorded commit.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:docker/library/tomcat` |
| Affected versions | `vers:semver/8.5-jdk11\|8.5-jdk11-corretto\|8.5-jdk11-corretto-al2\|8.5-jdk11-temurin\|8.5-jdk11-temurin-focal\|8.5-jdk11-temurin-jammy\|8.5-jdk17\|8.5-jdk17-corretto\|8.5-jdk17-corretto-al2\|8.5-jdk17-temurin\|8.5-jdk17-temurin-focal\|8.5-jdk17-temurin-jammy\|8.5-jdk21\|8.5-jdk21-corretto\|8.5-jdk21-corretto-al2\|8.5-jdk21-temurin\|8.5-jdk21-temurin-jammy\|8.5-jdk8\|8.5-jdk8-corretto\|8.5-jdk8-corretto-al2\|8.5-jdk8-temurin\|8.5-jdk8-temurin-focal\|8.5-jdk8-temurin-jammy\|8.5-jre11\|8.5-jre11-temurin\|8.5-jre11-temurin-focal\|8.5-jre11-temurin-jammy\|8.5-jre17\|8.5-jre17-temurin\|8.5-jre17-temurin-focal\|8.5-jre17-temurin-jammy\|8.5-jre21\|8.5-jre21-temurin\|8.5-jre21-temurin-jammy\|8.5-jre8\|8.5-jre8-temurin\|8.5-jre8-temurin-focal\|8.5-jre8-temurin-jammy\|8.5\|8.5.100-jdk11\|8.5.100-jdk11-corretto\|8.5.100-jdk11-corretto-al2\|8.5.100-jdk11-temurin\|8.5.100-jdk11-temurin-focal\|8.5.100-jdk11-temurin-jammy\|8.5.100-jdk17\|8.5.100-jdk17-corretto\|8.5.100-jdk17-corretto-al2\|8.5.100-jdk17-temurin\|8.5.100-jdk17-temurin-focal\|8.5.100-jdk17-temurin-jammy\|8.5.100-jdk21\|8.5.100-jdk21-corretto\|8.5.100-jdk21-corretto-al2\|8.5.100-jdk21-temurin\|8.5.100-jdk21-temurin-jammy\|8.5.100-jdk8\|8.5.100-jdk8-corretto\|8.5.100-jdk8-corretto-al2\|8.5.100-jdk8-temurin\|8.5.100-jdk8-temurin-focal\|8.5.100-jdk8-temurin-jammy\|8.5.100-jre11\|8.5.100-jre11-temurin\|8.5.100-jre11-temurin-focal\|8.5.100-jre11-temurin-jammy\|8.5.100-jre17\|8.5.100-jre17-temurin\|8.5.100-jre17-temurin-focal\|8.5.100-jre17-temurin-jammy\|8.5.100-jre21\|8.5.100-jre21-temurin\|8.5.100-jre21-temurin-jammy\|8.5.100-jre8\|8.5.100-jre8-temurin\|8.5.100-jre8-temurin-focal\|8.5.100-jre8-temurin-jammy\|8.5.100` |
| Date from the source | 2024-03-31 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.tomcat.tags-8.5` |

## Sources

- [Apache Tomcat 8.5.x end of life](https://tomcat.apache.org/tomcat-85-eol.html) (accessed 2026-12-05)
- [Docker Official Images library/tomcat](https://github.com/docker-library/official-images/blob/538db143c18ccf293eeb7186eedd0a090b76ad94/library/tomcat) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [tomcat official image release line 10.0 has ended](container.tomcat.tags-10.0.html)

### Same ecosystem

- [Alpine Linux image release lines 3.20 and older are end-of-life](container.alpine.eol-3.20-and-older.html)
- [Alpine Linux image release line 3.21 is end-of-life](container.alpine.eol-3.21.html)
- [Caddy image release lines 1 and older are end-of-life](container.caddy.eol-1-and-older.html)
- [ClickHouse image release lines 26.2 and older are end-of-life](container.clickhouse.eol-26.2-and-older.html)
- [Couchbase Server image release lines 7.2 and older are end-of-life](container.couchbase.eol-7.2-and-older.html)
- [Apache CouchDB image release lines 3.3 and older are end-of-life](container.couchdb.eol-3.3-and-older.html)
- [Debian image release lines 11 and older are end-of-life](container.debian.eol-11-and-older.html)
- [Debian 12 image long-term support ends on June 30, 2028](container.debian.eol-12.html)


## Data

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.tomcat.tags-8.5`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.tomcat.tags-8.5.html",
      "url": "https://velella.sh/offing/rules/container.tomcat.tags-8.5.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.tomcat.tags-8.5.html",
      "headline": "tomcat official image release line 8.5 has ended — dates, impact, migration",
      "description": "The vendor marks the product release used by these tags as end-of-life on 2024-03-31. Docker Official Images declares the affected tags at the recorded commit.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "tomcat official image release line 8.5 has ended",
        "identifier": "pkg:docker/library/tomcat"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache Tomcat 8.5.x end of life",
          "url": "https://tomcat.apache.org/tomcat-85-eol.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/tomcat",
          "url": "https://github.com/docker-library/official-images/blob/538db143c18ccf293eeb7186eedd0a090b76ad94/library/tomcat"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/container.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/container.tomcat.tags-8.5.html#faq",
      "url": "https://velella.sh/offing/rules/container.tomcat.tags-8.5.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/tomcat?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2024-03-31. Affected versions: vers:semver/8.5-jdk11|8.5-jdk11-corretto|8.5-jdk11-corretto-al2|8.5-jdk11-temurin|8.5-jdk11-temurin-focal|8.5-jdk11-temurin-jammy|8.5-jdk17|8.5-jdk17-corretto|8.5-jdk17-corretto-al2|8.5-jdk17-temurin|8.5-jdk17-temurin-focal|8.5-jdk17-temurin-jammy|8.5-jdk21|8.5-jdk21-corretto|8.5-jdk21-corretto-al2|8.5-jdk21-temurin|8.5-jdk21-temurin-jammy|8.5-jdk8|8.5-jdk8-corretto|8.5-jdk8-corretto-al2|8.5-jdk8-temurin|8.5-jdk8-temurin-focal|8.5-jdk8-temurin-jammy|8.5-jre11|8.5-jre11-temurin|8.5-jre11-temurin-focal|8.5-jre11-temurin-jammy|8.5-jre17|8.5-jre17-temurin|8.5-jre17-temurin-focal|8.5-jre17-temurin-jammy|8.5-jre21|8.5-jre21-temurin|8.5-jre21-temurin-jammy|8.5-jre8|8.5-jre8-temurin|8.5-jre8-temurin-focal|8.5-jre8-temurin-jammy|8.5|8.5.100-jdk11|8.5.100-jdk11-corretto|8.5.100-jdk11-corretto-al2|8.5.100-jdk11-temurin|8.5.100-jdk11-temurin-focal|8.5.100-jdk11-temurin-jammy|8.5.100-jdk17|8.5.100-jdk17-corretto|8.5.100-jdk17-corretto-al2|8.5.100-jdk17-temurin|8.5.100-jdk17-temurin-focal|8.5.100-jdk17-temurin-jammy|8.5.100-jdk21|8.5.100-jdk21-corretto|8.5.100-jdk21-corretto-al2|8.5.100-jdk21-temurin|8.5.100-jdk21-temurin-jammy|8.5.100-jdk8|8.5.100-jdk8-corretto|8.5.100-jdk8-corretto-al2|8.5.100-jdk8-temurin|8.5.100-jdk8-temurin-focal|8.5.100-jdk8-temurin-jammy|8.5.100-jre11|8.5.100-jre11-temurin|8.5.100-jre11-temurin-focal|8.5.100-jre11-temurin-jammy|8.5.100-jre17|8.5.100-jre17-temurin|8.5.100-jre17-temurin-focal|8.5.100-jre17-temurin-jammy|8.5.100-jre21|8.5.100-jre21-temurin|8.5.100-jre21-temurin-jammy|8.5.100-jre8|8.5.100-jre8-temurin|8.5.100-jre8-temurin-focal|8.5.100-jre8-temurin-jammy|8.5.100. Source: Apache Tomcat 8.5.x end of life (https://tomcat.apache.org/tomcat-85-eol.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/tomcat?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/tomcat."
          }
        }
      ]
    }
  ]
}
</script>
