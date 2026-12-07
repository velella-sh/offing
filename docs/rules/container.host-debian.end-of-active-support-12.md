---
title: "Debian 12 full support ended — dates, impact, migration"
description: "The final day of full Bookworm support was 2026-07-11. The Debian LTS Team continues security support for a reduced set of architectures and packages through 2028-06-30."
layout: doc
permalink: "/rules/container.host-debian.end-of-active-support-12.html"
canonical_url: "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-12.html"
image: "/assets/og/container.host-debian.end-of-active-support-12.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.host-debian.end-of-active-support-12.json"
---

# Debian 12 full support ended

**End of active support** as of 2026-07-11. Replacement: Debian 13 (trixie). Source: [Debian Releases](https://www.debian.org/releases/).

Check a version:

```bash
offing check pkg:generic/debian
```

The final day of full Bookworm support was 2026-07-11. The Debian LTS Team continues security support for a reduced set of architectures and packages through 2028-06-30.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | medium |
| Ecosystem | `container` |
| Component | `pkg:generic/debian` |
| Affected versions | `vers:semver/>=12.0.0\|<13.0.0` |
| Date from the source | 2026-07-11 |
| Replacement | Debian 13 (trixie) |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.host-debian.end-of-active-support-12` |

## Sources

- [Debian Releases](https://www.debian.org/releases/) (accessed 2026-12-05)
- [Updated Debian 12: 12.15 released](https://www.debian.org/News/2026/2026071102) (accessed 2026-12-05)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Debian 13 full support ends on 2028-08-09](container.host-debian.end-of-active-support-13.html)
- [Debian 11 and older are end-of-life](container.host-debian.eol-11-and-older.html)
- [Debian 12 long-term support ends on June 30, 2028](container.host-debian.eol-12.html)
- [Debian 13 reaches end of life on 2030-06-30](container.host-debian.eol-13.html)
- [Debian 10 Extended Long Term Support ends on 2029-06-30](container.host-debian.extended-support-10.html)
- [Debian 11 Extended Long Term Support ends on 2031-06-30](container.host-debian.extended-support-11.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-debian.end-of-active-support-12`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-12.html",
      "url": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-12.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-12.html",
      "headline": "Debian 12 full support ended — dates, impact, migration",
      "description": "The final day of full Bookworm support was 2026-07-11. The Debian LTS Team continues security support for a reduced set of architectures and packages through 2028-06-30.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-active-support",
        "container",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Debian 12 full support ended",
        "identifier": "pkg:generic/debian"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Debian Releases",
          "url": "https://www.debian.org/releases/"
        },
        {
          "@type": "CreativeWork",
          "name": "Updated Debian 12: 12.15 released",
          "url": "https://www.debian.org/News/2026/2026071102"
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
      "@id": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-12.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-debian.end-of-active-support-12.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2026-07-11. Affected versions: vers:semver/>=12.0.0|\u003c13.0.0. Source: Debian Releases (https://www.debian.org/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Debian 13 (trixie)"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/debian."
          }
        }
      ]
    }
  ]
}
</script>
