---
title: "FreeBSD RELEASE 13.1 end of life — dates, impact, migration"
description: "FreeBSD Security Information gives 2023-07-31 as the end of life date for FreeBSD RELEASE 13.1."
layout: doc
permalink: "/rules/container.host-freebsd.end-of-life-13.1.html"
canonical_url: "https://velella.sh/offing/rules/container.host-freebsd.end-of-life-13.1.html"
image: "/assets/og/container.host-freebsd.end-of-life-13.1.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/container.host-freebsd.end-of-life-13.1.json"
---

# FreeBSD RELEASE 13.1 end of life

**End of life** as of 2023-07-31. Source: [FreeBSD Security Information](https://www.freebsd.org/security/unsupported/).

Check a version:

```bash
offing check pkg:generic/freebsd
```

FreeBSD Security Information gives 2023-07-31 as the end of life date for FreeBSD RELEASE 13.1.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:generic/freebsd` |
| Affected versions | `vers:semver/13.1.0-RELEASE\|13.1.0` |
| Date from the source | 2023-07-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@27, drafted by the `os-releases` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `container.host-freebsd.end-of-life-13.1` |

## Sources

- [FreeBSD Security Information](https://www.freebsd.org/security/unsupported/) (accessed 2026-12-20)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [FreeBSD RELEASE 13.0 end of life](container.host-freebsd.end-of-life-13.0.html)
- [FreeBSD RELEASE 13.2 end of life](container.host-freebsd.end-of-life-13.2.html)
- [FreeBSD RELEASE 13.3 end of life](container.host-freebsd.end-of-life-13.3.html)
- [FreeBSD RELEASE 13.4 end of life](container.host-freebsd.end-of-life-13.4.html)
- [FreeBSD RELEASE 13.5 end of life](container.host-freebsd.end-of-life-13.5.html)
- [FreeBSD RELEASE 14.0 end of life](container.host-freebsd.end-of-life-14.0.html)
- [FreeBSD RELEASE 14.1 end of life](container.host-freebsd.end-of-life-14.1.html)
- [FreeBSD RELEASE 14.2 end of life](container.host-freebsd.end-of-life-14.2.html)
- [FreeBSD RELEASE 14.3 end of life](container.host-freebsd.end-of-life-14.3.html)
- [FreeBSD RELEASE 14.4 end of life](container.host-freebsd.end-of-life-14.4.html)
- [FreeBSD RELEASE 14.5 end of life](container.host-freebsd.end-of-life-14.5.html)
- [FreeBSD RELEASE 15.0 end of life](container.host-freebsd.end-of-life-15.0.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-freebsd.end-of-life-13.1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-freebsd.end-of-life-13.1.html",
      "url": "https://velella.sh/offing/rules/container.host-freebsd.end-of-life-13.1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-freebsd.end-of-life-13.1.html",
      "headline": "FreeBSD RELEASE 13.1 end of life — dates, impact, migration",
      "description": "FreeBSD Security Information gives 2023-07-31 as the end of life date for FreeBSD RELEASE 13.1.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "FreeBSD RELEASE 13.1 end of life",
        "identifier": "pkg:generic/freebsd"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "FreeBSD Security Information",
          "url": "https://www.freebsd.org/security/unsupported/"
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
      "@id": "https://velella.sh/offing/rules/container.host-freebsd.end-of-life-13.1.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-freebsd.end-of-life-13.1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/freebsd?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2023-07-31. Affected versions: vers:semver/13.1.0-RELEASE|13.1.0. Source: FreeBSD Security Information (https://www.freebsd.org/security/unsupported/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/freebsd?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/freebsd."
          }
        }
      ]
    }
  ]
}
</script>
