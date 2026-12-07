---
title: "Red Hat Enterprise Linux 7 Extended Life Cycle Support ends on 2029-05-31 — dates, impact, migration"
description: "RHEL 7 Extended Life Cycle Support (ELS) add-on provides security maintenance through 2029-05-31."
layout: doc
permalink: "/rules/container.host-rhel.extended-support-7.html"
canonical_url: "https://velella.sh/offing/rules/container.host-rhel.extended-support-7.html"
image: "/assets/og/container.host-rhel.extended-support-7.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/container.host-rhel.extended-support-7.json"
---

# Red Hat Enterprise Linux 7 Extended Life Cycle Support ends on 2029-05-31

**End of extended support** as of 2029-05-31. Replacement: RHEL 8, 9, or 10. Source: [Red Hat product life cycles](https://access.redhat.com/support/policy/updates/errata).

Check a version:

```bash
offing check pkg:generic/rhel
```

RHEL 7 Extended Life Cycle Support (ELS) add-on provides security maintenance through 2029-05-31.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | medium |
| Ecosystem | `container` |
| Component | `pkg:generic/rhel` |
| Affected versions | `vers:semver/>=7.0.0\|<8.0.0` |
| Date from the source | 2029-05-31 |
| Replacement | RHEL 8, 9, or 10 |
| Evidence last seen | 2026-11-27 |
| Reviewed | 2026-12-06 by codex-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `container.host-rhel.extended-support-7` |

## Sources

- [Red Hat product life cycles](https://access.redhat.com/support/policy/updates/errata) (accessed 2026-12-06)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Red Hat Enterprise Linux 7 and older are past maintenance support](container.host-rhel.eol-7-and-older.html)
- [RHEL 8.3 is no longer supported](container.host-rhel.eol-8.3.html)
- [RHEL 8.5 is no longer supported](container.host-rhel.eol-8.5.html)
- [RHEL 8.7 is no longer supported](container.host-rhel.eol-8.7.html)
- [RHEL 8.9 is no longer supported](container.host-rhel.eol-8.9.html)
- [RHEL 9.1 is no longer supported](container.host-rhel.eol-9.1.html)
- [RHEL 9.3 is no longer supported](container.host-rhel.eol-9.3.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-rhel.extended-support-7`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-rhel.extended-support-7.html",
      "url": "https://velella.sh/offing/rules/container.host-rhel.extended-support-7.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-rhel.extended-support-7.html",
      "headline": "Red Hat Enterprise Linux 7 Extended Life Cycle Support ends on 2029-05-31 — dates, impact, migration",
      "description": "RHEL 7 Extended Life Cycle Support (ELS) add-on provides security maintenance through 2029-05-31.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-extended-support",
        "container",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Red Hat Enterprise Linux 7 Extended Life Cycle Support ends on 2029-05-31",
        "identifier": "pkg:generic/rhel"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Red Hat product life cycles",
          "url": "https://access.redhat.com/support/policy/updates/errata"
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
      "@id": "https://velella.sh/offing/rules/container.host-rhel.extended-support-7.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-rhel.extended-support-7.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/rhel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2029-05-31. Affected versions: vers:semver/>=7.0.0|\u003c8.0.0. Source: Red Hat product life cycles (https://access.redhat.com/support/policy/updates/errata)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/rhel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "RHEL 8, 9, or 10"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/rhel?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/rhel."
          }
        }
      ]
    }
  ]
}
</script>
