---
title: "azul-zulu official image: Azul Zulu (Azul Core) 21 end of commercial support — dates, impact, migration"
description: "Azul Zulu (Azul Core) support policy gives Sept 2031 for end of commercial support on release line 21. The Docker Official Images definition links these tags to that JDK release line."
layout: doc
permalink: "/rules/container.jvm.azul-zulu.21.html"
canonical_url: "https://velella.sh/offing/rules/container.jvm.azul-zulu.21.html"
image: "/assets/og/container.jvm.azul-zulu.21.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.jvm.azul-zulu.21.json"
---

# azul-zulu official image: Azul Zulu (Azul Core) 21 end of commercial support

**Scheduled end of life** as of 2031-09-30. Source: [Azul Zulu (Azul Core) support policy](https://www.azul.com/products/azul-support-roadmap/).

Check a version:

```bash
offing check pkg:docker/library/azul-zulu
```

Azul Zulu (Azul Core) support policy gives Sept 2031 for end of commercial support on release line 21. The Docker Official Images definition links these tags to that JDK release line.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/azul-zulu` |
| Affected versions | `vers:semver/21-jdk-almalinux\|21-jdk-alpine` |
| Date from the source | 2031-09-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `container-tags` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.jvm.azul-zulu.21` |

## Sources

- [Azul Zulu (Azul Core) support policy](https://www.azul.com/products/azul-support-roadmap/) (accessed 2026-12-20)
- [Docker Official Images library/azul-zulu](https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/azul-zulu) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [azul-zulu official image: Azul Zulu (Azul Core) 11 end of commercial support](container.jvm.azul-zulu.11.html)
- [azul-zulu official image: Azul Zulu (Azul Core) 17 end of commercial support](container.jvm.azul-zulu.17.html)
- [azul-zulu official image: Azul Zulu (Azul Core) 25 end of commercial support](container.jvm.azul-zulu.25.html)
- [azul-zulu official image: Azul Zulu (Azul Core) 27 end of commercial support](container.jvm.azul-zulu.27.html)
- [azul-zulu official image: Azul Zulu (Azul Core) 8 end of commercial support](container.jvm.azul-zulu.8.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.jvm.azul-zulu.21`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.jvm.azul-zulu.21.html",
      "url": "https://velella.sh/offing/rules/container.jvm.azul-zulu.21.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.jvm.azul-zulu.21.html",
      "headline": "azul-zulu official image: Azul Zulu (Azul Core) 21 end of commercial support — dates, impact, migration",
      "description": "Azul Zulu (Azul Core) support policy gives Sept 2031 for end of commercial support on release line 21. The Docker Official Images definition links these tags to that JDK release line.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "azul-zulu official image: Azul Zulu (Azul Core) 21 end of commercial support",
        "identifier": "pkg:docker/library/azul-zulu"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Azul Zulu (Azul Core) support policy",
          "url": "https://www.azul.com/products/azul-support-roadmap/"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Images library/azul-zulu",
          "url": "https://raw.githubusercontent.com/docker-library/official-images/4487920cec492d70ce10bf7e1a5cf8a6fd463014/library/azul-zulu"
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
      "@id": "https://velella.sh/offing/rules/container.jvm.azul-zulu.21.html#faq",
      "url": "https://velella.sh/offing/rules/container.jvm.azul-zulu.21.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/azul-zulu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2031-09-30. Affected versions: vers:semver/21-jdk-almalinux|21-jdk-alpine. Source: Azul Zulu (Azul Core) support policy (https://www.azul.com/products/azul-support-roadmap/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/azul-zulu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/azul-zulu."
          }
        }
      ]
    }
  ]
}
</script>
