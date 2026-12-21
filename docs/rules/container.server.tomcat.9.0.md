---
title: "tomcat official image: Apache Tomcat 9.0 end of support — dates, impact, migration"
description: "Apache Tomcat 9.0.x support announcement publishes 2027-03-31 for the end of support of Apache Tomcat 9.0. The Docker Official Images definition ties these tags to that release line."
layout: doc
permalink: "/rules/container.server.tomcat.9.0.html"
canonical_url: "https://velella.sh/offing/rules/container.server.tomcat.9.0.html"
image: "/assets/og/container.server.tomcat.9.0.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.server.tomcat.9.0.json"
---

# tomcat official image: Apache Tomcat 9.0 end of support

**Scheduled end of life** as of 2027-03-31. Source: [Apache Tomcat 9.0.x support announcement](https://tomcat.apache.org/tomcat-9.0.x-eos.html).

Check a version:

```bash
offing check pkg:docker/library/tomcat
```

Apache Tomcat 9.0.x support announcement publishes 2027-03-31 for the end of support of Apache Tomcat 9.0. The Docker Official Images definition ties these tags to that release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/tomcat` |
| Affected versions | `vers:semver/9.0.124-jdk11\|9.0.124-jdk11-temurin\|9.0.124-jdk11-temurin-jammy\|9.0.124-jdk11-temurin-noble\|9.0.124-jdk11-temurin-resolute\|9.0.124-jdk17\|9.0.124-jdk17-temurin\|9.0.124-jdk17-temurin-jammy\|9.0.124-jdk17-temurin-noble\|9.0.124-jdk17-temurin-resolute\|9.0.124-jdk21\|9.0.124-jdk21-temurin\|9.0.124-jdk21-temurin-jammy\|9.0.124-jdk21-temurin-noble\|9.0.124-jdk21-temurin-resolute\|9.0.124-jdk25\|9.0.124-jdk25-temurin\|9.0.124-jdk25-temurin-jammy\|9.0.124-jdk25-temurin-noble\|9.0.124-jdk25-temurin-resolute\|9.0.124-jdk8\|9.0.124-jdk8-temurin\|9.0.124-jdk8-temurin-jammy\|9.0.124-jdk8-temurin-noble\|9.0.124-jdk8-temurin-resolute\|9.0.124-jre11\|9.0.124-jre11-temurin\|9.0.124-jre11-temurin-jammy\|9.0.124-jre11-temurin-noble\|9.0.124-jre11-temurin-resolute\|9.0.124-jre17\|9.0.124-jre17-temurin\|9.0.124-jre17-temurin-jammy\|9.0.124-jre17-temurin-noble\|9.0.124-jre17-temurin-resolute\|9.0.124-jre21\|9.0.124-jre21-temurin\|9.0.124-jre21-temurin-jammy\|9.0.124-jre21-temurin-noble\|9.0.124-jre21-temurin-resolute\|9.0.124-jre25\|9.0.124-jre25-temurin\|9.0.124-jre25-temurin-jammy\|9.0.124-jre25-temurin-noble\|9.0.124-jre25-temurin-resolute\|9.0.124-jre8\|9.0.124-jre8-temurin\|9.0.124-jre8-temurin-jammy\|9.0.124-jre8-temurin-noble\|9.0.124-jre8-temurin-resolute\|9.0.124` |
| Date from the source | 2027-03-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-container` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.server.tomcat.9.0` |

## Sources

- [Apache Tomcat 9.0.x support announcement](https://tomcat.apache.org/tomcat-9.0.x-eos.html) (accessed 2026-12-20)
- [Docker Official Images library/tomcat](https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/tomcat) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.server.tomcat.9.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.server.tomcat.9.0.html",
      "url": "https://velella.sh/offing/rules/container.server.tomcat.9.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.server.tomcat.9.0.html",
      "headline": "tomcat official image: Apache Tomcat 9.0 end of support — dates, impact, migration",
      "description": "Apache Tomcat 9.0.x support announcement publishes 2027-03-31 for the end of support of Apache Tomcat 9.0. The Docker Official Images definition ties these tags to that release line.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "tomcat official image: Apache Tomcat 9.0 end of support",
        "identifier": "pkg:docker/library/tomcat"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache Tomcat 9.0.x support announcement",
          "url": "https://tomcat.apache.org/tomcat-9.0.x-eos.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/tomcat",
          "url": "https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/tomcat"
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
      "@id": "https://velella.sh/offing/rules/container.server.tomcat.9.0.html#faq",
      "url": "https://velella.sh/offing/rules/container.server.tomcat.9.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/tomcat?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-03-31. Affected versions: vers:semver/9.0.124-jdk11|9.0.124-jdk11-temurin|9.0.124-jdk11-temurin-jammy|9.0.124-jdk11-temurin-noble|9.0.124-jdk11-temurin-resolute|9.0.124-jdk17|9.0.124-jdk17-temurin|9.0.124-jdk17-temurin-jammy|9.0.124-jdk17-temurin-noble|9.0.124-jdk17-temurin-resolute|9.0.124-jdk21|9.0.124-jdk21-temurin|9.0.124-jdk21-temurin-jammy|9.0.124-jdk21-temurin-noble|9.0.124-jdk21-temurin-resolute|9.0.124-jdk25|9.0.124-jdk25-temurin|9.0.124-jdk25-temurin-jammy|9.0.124-jdk25-temurin-noble|9.0.124-jdk25-temurin-resolute|9.0.124-jdk8|9.0.124-jdk8-temurin|9.0.124-jdk8-temurin-jammy|9.0.124-jdk8-temurin-noble|9.0.124-jdk8-temurin-resolute|9.0.124-jre11|9.0.124-jre11-temurin|9.0.124-jre11-temurin-jammy|9.0.124-jre11-temurin-noble|9.0.124-jre11-temurin-resolute|9.0.124-jre17|9.0.124-jre17-temurin|9.0.124-jre17-temurin-jammy|9.0.124-jre17-temurin-noble|9.0.124-jre17-temurin-resolute|9.0.124-jre21|9.0.124-jre21-temurin|9.0.124-jre21-temurin-jammy|9.0.124-jre21-temurin-noble|9.0.124-jre21-temurin-resolute|9.0.124-jre25|9.0.124-jre25-temurin|9.0.124-jre25-temurin-jammy|9.0.124-jre25-temurin-noble|9.0.124-jre25-temurin-resolute|9.0.124-jre8|9.0.124-jre8-temurin|9.0.124-jre8-temurin-jammy|9.0.124-jre8-temurin-noble|9.0.124-jre8-temurin-resolute|9.0.124. Source: Apache Tomcat 9.0.x support announcement (https://tomcat.apache.org/tomcat-9.0.x-eos.html)."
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
