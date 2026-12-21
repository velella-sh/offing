---
title: "amazoncorretto official image: Amazon Corretto 21 end of life — dates, impact, migration"
description: "Amazon Corretto support policy gives October 2030 for end of life on release line 21. The Docker Official Images definition links these tags to that JDK release line."
layout: doc
permalink: "/rules/container.jvm.amazoncorretto.21.html"
canonical_url: "https://velella.sh/offing/rules/container.jvm.amazoncorretto.21.html"
image: "/assets/og/container.jvm.amazoncorretto.21.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.jvm.amazoncorretto.21.json"
---

# amazoncorretto official image: Amazon Corretto 21 end of life

**Scheduled end of life** as of 2030-10-31. Source: [Amazon Corretto support policy](https://aws.amazon.com/corretto/faqs/).

Check a version:

```bash
offing check pkg:docker/library/amazoncorretto
```

Amazon Corretto support policy gives October 2030 for end of life on release line 21. The Docker Official Images definition links these tags to that JDK release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/amazoncorretto` |
| Affected versions | `vers:semver/21-al2023\|21-alpine\|21-jdk\|21` |
| Date from the source | 2030-10-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `container-tags` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.jvm.amazoncorretto.21` |

## Sources

- [Amazon Corretto support policy](https://aws.amazon.com/corretto/faqs/) (accessed 2026-12-20)
- [Docker Official Images library/amazoncorretto](https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/amazoncorretto) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [amazoncorretto official image: Amazon Corretto 11 end of life](container.jvm.amazoncorretto.11.html)
- [amazoncorretto official image: Amazon Corretto 17 end of life](container.jvm.amazoncorretto.17.html)
- [amazoncorretto official image: Amazon Corretto 25 end of life](container.jvm.amazoncorretto.25.html)
- [amazoncorretto official image: Amazon Corretto 27 end of life](container.jvm.amazoncorretto.27.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.jvm.amazoncorretto.21`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.jvm.amazoncorretto.21.html",
      "url": "https://velella.sh/offing/rules/container.jvm.amazoncorretto.21.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.jvm.amazoncorretto.21.html",
      "headline": "amazoncorretto official image: Amazon Corretto 21 end of life — dates, impact, migration",
      "description": "Amazon Corretto support policy gives October 2030 for end of life on release line 21. The Docker Official Images definition links these tags to that JDK release line.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "amazoncorretto official image: Amazon Corretto 21 end of life",
        "identifier": "pkg:docker/library/amazoncorretto"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon Corretto support policy",
          "url": "https://aws.amazon.com/corretto/faqs/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/amazoncorretto",
          "url": "https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/amazoncorretto"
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
      "@id": "https://velella.sh/offing/rules/container.jvm.amazoncorretto.21.html#faq",
      "url": "https://velella.sh/offing/rules/container.jvm.amazoncorretto.21.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/amazoncorretto?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2030-10-31. Affected versions: vers:semver/21-al2023|21-alpine|21-jdk|21. Source: Amazon Corretto support policy (https://aws.amazon.com/corretto/faqs/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/amazoncorretto?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/amazoncorretto."
          }
        }
      ]
    }
  ]
}
</script>
