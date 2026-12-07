---
title: "Debian 11 and older are end-of-life — dates, impact, migration"
description: "Debian 11 reached the end of long-term support on 2026-08-31, and older releases ended earlier. These releases no longer receive security updates from the Debian project."
layout: doc
permalink: "/rules/container.host-debian.eol-11-and-older.html"
canonical_url: "https://velella.sh/offing/rules/container.host-debian.eol-11-and-older.html"
image: "/assets/og/container.host-debian.eol-11-and-older.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/container.host-debian.eol-11-and-older.json"
---

# Debian 11 and older are end-of-life

**End of life** as of 2026-08-31. Replacement: Debian 12 or 13. Source: [Debian releases](https://www.debian.org/releases/).

Check a version:

```bash
offing check pkg:generic/debian
```

Debian 11 reached the end of long-term support on 2026-08-31, and older releases ended earlier. These releases no longer receive security updates from the Debian project.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `container` |
| Component | `pkg:generic/debian` |
| Affected versions | `vers:semver/<12.0.0` |
| Date from the source | 2026-08-31 |
| Replacement | Debian 12 or 13 |
| Evidence last seen | 2026-10-30 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `endoflife-date` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `container.host-debian.eol-11-and-older` |

## Sources

- [Debian releases](https://www.debian.org/releases/) (accessed 2026-12-05)
- [Debian Long Term Support](https://wiki.debian.org/LTS) (accessed 2026-12-05)
- [Debian 13 lifecycle and release notes](https://www.debian.org/releases/trixie/) (accessed 2026-12-05)

## Migration

**Constraints**

- Follow the Debian release notes across every intermediate release; do not skip a major release.
- Confirm third-party repositories and held packages support the target release before upgrading.

**Steps**

1. **Upgrade the Debian host.** Move the host to a supported Debian release with the documented upgrade procedure, or rebuild it and redeploy the workload.

**Verification**

- `cat /etc/debian_version`: Confirm the host reports the target Debian release.
- `apt-get -s upgrade`: Check that package upgrades resolve on the target release.

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Debian 12 full support ended](container.host-debian.end-of-active-support-12.html)
- [Debian 13 full support ends on 2028-08-09](container.host-debian.end-of-active-support-13.html)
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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-debian.eol-11-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-debian.eol-11-and-older.html",
      "url": "https://velella.sh/offing/rules/container.host-debian.eol-11-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-debian.eol-11-and-older.html",
      "headline": "Debian 11 and older are end-of-life — dates, impact, migration",
      "description": "Debian 11 reached the end of long-term support on 2026-08-31, and older releases ended earlier. These releases no longer receive security updates from the Debian project.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "container",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Debian 11 and older are end-of-life",
        "identifier": "pkg:generic/debian"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Debian releases",
          "url": "https://www.debian.org/releases/"
        },
        {
          "@type": "CreativeWork",
          "name": "Debian Long Term Support",
          "url": "https://wiki.debian.org/LTS"
        },
        {
          "@type": "CreativeWork",
          "name": "Debian 13 lifecycle and release notes",
          "url": "https://www.debian.org/releases/trixie/"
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
      "@id": "https://velella.sh/offing/rules/container.host-debian.eol-11-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-debian.eol-11-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-08-31. Affected versions: vers:semver/\u003c12.0.0. Source: Debian releases (https://www.debian.org/releases/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/debian?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Debian 12 or 13"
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
