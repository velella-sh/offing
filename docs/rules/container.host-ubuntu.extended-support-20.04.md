---
title: "Ubuntu 20.04 LTS extended support ends on 2035-05-31 — dates, impact, migration"
description: "Ubuntu 20.04 LTS receives Extended Security Maintenance through May 2030 and Legacy add-on coverage through May 2035 via Ubuntu Pro."
layout: doc
permalink: "/rules/container.host-ubuntu.extended-support-20.04.html"
canonical_url: "https://velella.sh/offing/rules/container.host-ubuntu.extended-support-20.04.html"
image: "/assets/og/container.host-ubuntu.extended-support-20.04.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/container.host-ubuntu.extended-support-20.04.json"
---

# Ubuntu 20.04 LTS extended support ends on 2035-05-31

**End of extended support** as of 2035-05-31. Replacement: An Ubuntu release in standard support, such as 24.04 LTS. Source: [Ubuntu release cycle](https://ubuntu.com/about/release-cycle).

Check a version:

```bash
offing check pkg:generic/ubuntu
```

Ubuntu 20.04 LTS receives Extended Security Maintenance through May 2030 and Legacy add-on coverage through May 2035 via Ubuntu Pro.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | medium |
| Ecosystem | `container` |
| Component | `pkg:generic/ubuntu` |
| Affected versions | `vers:semver/>=20.0.0\|<20.10.0` |
| Date from the source | 2035-05-31 |
| Replacement | An Ubuntu release in standard support, such as 24.04 LTS |
| Evidence last seen | 2026-11-27 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `container.host-ubuntu.extended-support-20.04` |

## Sources

- [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) (accessed 2026-12-06)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Ubuntu 22.04 LTS standard support ends in 2027-05](container.host-ubuntu.eol-22.04.html)
- [Ubuntu releases before 22.04 LTS are past standard support](container.host-ubuntu.eol-22.04-and-older.html)
- [Ubuntu 24.04 LTS standard support ends in 2029-05](container.host-ubuntu.eol-24.04.html)
- [Ubuntu 26.04 LTS standard support ends in 2031-05](container.host-ubuntu.eol-26.04.html)
- [Ubuntu 26.10 standard support ends in 2027-07](container.host-ubuntu.eol-26.10.html)
- [Ubuntu 22.04 LTS extended support ends on 2037-05-31](container.host-ubuntu.extended-support-22.04.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-ubuntu.extended-support-20.04`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-ubuntu.extended-support-20.04.html",
      "url": "https://velella.sh/offing/rules/container.host-ubuntu.extended-support-20.04.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-ubuntu.extended-support-20.04.html",
      "headline": "Ubuntu 20.04 LTS extended support ends on 2035-05-31 — dates, impact, migration",
      "description": "Ubuntu 20.04 LTS receives Extended Security Maintenance through May 2030 and Legacy add-on coverage through May 2035 via Ubuntu Pro.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-extended-support",
        "container",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Ubuntu 20.04 LTS extended support ends on 2035-05-31",
        "identifier": "pkg:generic/ubuntu"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Ubuntu release cycle",
          "url": "https://ubuntu.com/about/release-cycle"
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
      "@id": "https://velella.sh/offing/rules/container.host-ubuntu.extended-support-20.04.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-ubuntu.extended-support-20.04.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2035-05-31. Affected versions: vers:semver/>=20.0.0|\u003c20.10.0. Source: Ubuntu release cycle (https://ubuntu.com/about/release-cycle)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "An Ubuntu release in standard support, such as 24.04 LTS"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/ubuntu."
          }
        }
      ]
    }
  ]
}
</script>
