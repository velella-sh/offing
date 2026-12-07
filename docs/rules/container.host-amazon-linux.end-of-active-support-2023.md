---
title: "Amazon Linux 2023 standard support ends — dates, impact, migration"
description: "AWS ends standard support on 2027-06-30. Maintenance provides security updates and critical bug fixes."
layout: doc
permalink: "/rules/container.host-amazon-linux.end-of-active-support-2023.html"
canonical_url: "https://velella.sh/offing/rules/container.host-amazon-linux.end-of-active-support-2023.html"
image: "/assets/og/container.host-amazon-linux.end-of-active-support-2023.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/container.host-amazon-linux.end-of-active-support-2023.json"
---

# Amazon Linux 2023 standard support ends

**End of active support** as of 2027-06-30. Source: [Amazon Linux 2023 release cadence](https://docs.aws.amazon.com/linux/al2023/ug/release-cadence.html).

Check a version:

```bash
offing check pkg:generic/amzn
```

AWS ends standard support on 2027-06-30. Maintenance provides security updates and critical bug fixes.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | medium |
| Ecosystem | `container` |
| Component | `pkg:generic/amzn` |
| Affected versions | `vers:semver/>=2023.0.0\|<2024.0.0` |
| Date from the source | 2027-06-30 |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `container.host-amazon-linux.end-of-active-support-2023` |

## Sources

- [Amazon Linux 2023 release cadence](https://docs.aws.amazon.com/linux/al2023/ug/release-cadence.html) (accessed 2026-12-06)

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon Linux 2 and the 2018.03 AMI are past end of support](container.host-amazon-linux.eol-2-and-older.html)
- [Amazon Linux 2023 maintenance ends](container.host-amazon-linux.eol-2023.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.host-amazon-linux.end-of-active-support-2023`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.host-amazon-linux.end-of-active-support-2023.html",
      "url": "https://velella.sh/offing/rules/container.host-amazon-linux.end-of-active-support-2023.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.host-amazon-linux.end-of-active-support-2023.html",
      "headline": "Amazon Linux 2023 standard support ends — dates, impact, migration",
      "description": "AWS ends standard support on 2027-06-30. Maintenance provides security updates and critical bug fixes.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-active-support",
        "container",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon Linux 2023 standard support ends",
        "identifier": "pkg:generic/amzn"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon Linux 2023 release cadence",
          "url": "https://docs.aws.amazon.com/linux/al2023/ug/release-cadence.html"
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
      "@id": "https://velella.sh/offing/rules/container.host-amazon-linux.end-of-active-support-2023.html#faq",
      "url": "https://velella.sh/offing/rules/container.host-amazon-linux.end-of-active-support-2023.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/amzn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2027-06-30. Affected versions: vers:semver/>=2023.0.0|\u003c2024.0.0. Source: Amazon Linux 2023 release cadence (https://docs.aws.amazon.com/linux/al2023/ug/release-cadence.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/amzn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/amzn."
          }
        }
      ]
    }
  ]
}
</script>
