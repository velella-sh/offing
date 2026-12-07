---
title: "Ubuntu releases before 22.04 LTS are past standard support — dates, impact, migration"
description: "These releases reached the end of standard support by 29 May 2025, when Canonical moved Ubuntu 20.04 LTS to Extended Security Maintenance. Each recorded line has its own support end date."
layout: doc
permalink: "/rules/container.host-ubuntu.eol-22.04-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.host-ubuntu.eol-22.04-and-older.html"
image: "/assets/og/container.host-ubuntu.eol-22.04-and-older.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.host-ubuntu.eol-22.04-and-older.json"
---

# Ubuntu releases before 22.04 LTS are past standard support

**End of life** as of 2025-05-29. Replacement: An Ubuntu release in standard support, such as 24.04 LTS. Source: [Ubuntu release cycle](https://ubuntu.com/about/release-cycle).

Check a version:

```bash
offing check pkg:generic/ubuntu
```

These releases reached the end of standard support by 29 May 2025, when Canonical moved Ubuntu 20.04 LTS to Extended Security Maintenance. Each recorded line has its own support end date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:generic/ubuntu` |
| Affected versions | `vers:semver/<22.0.0` |
| Date from the source | 2025-05-29 |
| Replacement | An Ubuntu release in standard support, such as 24.04 LTS |
| Evidence last seen | 2026-10-30 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `endoflife-date` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.host-ubuntu.eol-22.04-and-older` |

## Sources

- [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) (accessed 2026-11-28)
- [Ubuntu Release Team release archive](https://ubuntu.com/project/docs/release-team/list-of-releases/) (accessed 2026-12-05)
- [Ubuntu 14.04 basic support ended 25 April 2019](https://lists.ubuntu.com/archives/ubuntu-announce/2019-May/000244.html) (accessed 2026-12-05)
- [Ubuntu 18.04 standard support ended 31 May 2023](https://lists.ubuntu.com/archives/ubuntu-security-announce/2023-June/007463.html) (accessed 2026-12-05)
- [Ubuntu 20.04 standard support ended 29 May 2025](https://lists.ubuntu.com/archives/ubuntu-announce/2025-May/000312.html) (accessed 2026-12-05)

## Migration

**Constraints**

- Upgrade one release at a time, or rebuild the host on the target LTS and redeploy the workload.
- Extended Security Maintenance is a separate paid subscription; do not count it as standard support.

**Steps**

1. **Upgrade the Ubuntu host.** Move the host to a supported Ubuntu LTS, confirm pinned packages and services, then drain and return it to service.

**Verification**

- `lsb_release -a`: Confirm the host reports the target Ubuntu release.
- `apt-get -s upgrade`: Check that package upgrades resolve on the target release.

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Ubuntu 22.04 LTS standard support ends in 2027-05](container.host-ubuntu.eol-22.04.html)
- [Ubuntu 24.04 LTS standard support ends in 2029-05](container.host-ubuntu.eol-24.04.html)
- [Ubuntu 26.04 LTS standard support ends in 2031-05](container.host-ubuntu.eol-26.04.html)
- [Ubuntu 26.10 standard support ends in 2027-07](container.host-ubuntu.eol-26.10.html)
- [Ubuntu 20.04 LTS extended support ends on 2035-05-31](container.host-ubuntu.extended-support-20.04.html)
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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-ubuntu.eol-22.04-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-ubuntu.eol-22.04-and-older.html",
      "url": "https://velella.sh/offing/rules/container.host-ubuntu.eol-22.04-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-ubuntu.eol-22.04-and-older.html",
      "headline": "Ubuntu releases before 22.04 LTS are past standard support — dates, impact, migration",
      "description": "These releases reached the end of standard support by 29 May 2025, when Canonical moved Ubuntu 20.04 LTS to Extended Security Maintenance. Each recorded line has its own support end date.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Ubuntu releases before 22.04 LTS are past standard support",
        "identifier": "pkg:generic/ubuntu"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Ubuntu release cycle",
          "url": "https://ubuntu.com/about/release-cycle"
        },
        {
          "@type": "CreativeWork",
          "name": "Ubuntu Release Team release archive",
          "url": "https://ubuntu.com/project/docs/release-team/list-of-releases/"
        },
        {
          "@type": "CreativeWork",
          "name": "Ubuntu 14.04 basic support ended 25 April 2019",
          "url": "https://lists.ubuntu.com/archives/ubuntu-announce/2019-May/000244.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Ubuntu 18.04 standard support ended 31 May 2023",
          "url": "https://lists.ubuntu.com/archives/ubuntu-security-announce/2023-June/007463.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Ubuntu 20.04 standard support ended 29 May 2025",
          "url": "https://lists.ubuntu.com/archives/ubuntu-announce/2025-May/000312.html"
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
      "@id": "https://velella.sh/offing/rules/container.host-ubuntu.eol-22.04-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-ubuntu.eol-22.04-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2025-05-29. Affected versions: vers:semver/\u003c22.0.0. Source: Ubuntu release cycle (https://ubuntu.com/about/release-cycle)."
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
