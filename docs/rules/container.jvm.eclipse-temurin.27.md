---
title: "eclipse-temurin official image: Eclipse Temurin 27 end of availability — dates, impact, migration"
description: "Eclipse Temurin support policy gives Mar 2027 for end of availability on release line 27. The Docker Official Images definition links these tags to that JDK release line."
layout: doc
permalink: "/rules/container.jvm.eclipse-temurin.27.html"
canonical_url: "https://velella.sh/offing/rules/container.jvm.eclipse-temurin.27.html"
image: "/assets/og/container.jvm.eclipse-temurin.27.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.jvm.eclipse-temurin.27.json"
---

# eclipse-temurin official image: Eclipse Temurin 27 end of availability

**Scheduled end of life** as of 2027-03-31. Source: [Eclipse Temurin support policy](https://adoptium.net/support/).

Check a version:

```bash
offing check pkg:docker/library/eclipse-temurin
```

Eclipse Temurin support policy gives Mar 2027 for end of availability on release line 27. The Docker Official Images definition links these tags to that JDK release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/eclipse-temurin` |
| Affected versions | `vers:semver/27-jdk\|27-jdk-alpine\|27` |
| Date from the source | 2027-03-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `container-tags` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.jvm.eclipse-temurin.27` |

## Sources

- [Eclipse Temurin support policy](https://adoptium.net/support/) (accessed 2026-12-20)
- [Docker Official Images library/eclipse-temurin](https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/eclipse-temurin) (accessed 2026-12-20)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.jvm.eclipse-temurin.27`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.jvm.eclipse-temurin.27.html",
      "url": "https://velella.sh/offing/rules/container.jvm.eclipse-temurin.27.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.jvm.eclipse-temurin.27.html",
      "headline": "eclipse-temurin official image: Eclipse Temurin 27 end of availability — dates, impact, migration",
      "description": "Eclipse Temurin support policy gives Mar 2027 for end of availability on release line 27. The Docker Official Images definition links these tags to that JDK release line.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "eclipse-temurin official image: Eclipse Temurin 27 end of availability",
        "identifier": "pkg:docker/library/eclipse-temurin"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Eclipse Temurin support policy",
          "url": "https://adoptium.net/support/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/eclipse-temurin",
          "url": "https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/eclipse-temurin"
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
      "@id": "https://velella.sh/offing/rules/container.jvm.eclipse-temurin.27.html#faq",
      "url": "https://velella.sh/offing/rules/container.jvm.eclipse-temurin.27.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/eclipse-temurin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-03-31. Affected versions: vers:semver/27-jdk|27-jdk-alpine|27. Source: Eclipse Temurin support policy (https://adoptium.net/support/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/eclipse-temurin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/eclipse-temurin."
          }
        }
      ]
    }
  ]
}
</script>
