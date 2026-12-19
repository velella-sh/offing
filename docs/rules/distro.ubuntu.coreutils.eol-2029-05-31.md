---
title: "coreutils packages for Ubuntu 24.04 end of life on 2029-05-31 — dates, impact, migration"
description: "distro-info-data Ubuntu releases gives 2029-05-31 as the end of life date for Ubuntu 24.04. This rule covers 11 coreutils package versions recorded for that release."
layout: doc
permalink: "/rules/distro.ubuntu.coreutils.eol-2029-05-31.html"
canonical_url: "https://velella.sh/offing/rules/distro.ubuntu.coreutils.eol-2029-05-31.html"
image: "/assets/og/distro.ubuntu.coreutils.eol-2029-05-31.svg"
review_date: "2026-12-16"
last_modified_at: "2026-12-16"
json_twin: "/rules/distro.ubuntu.coreutils.eol-2029-05-31.json"
---

# coreutils packages for Ubuntu 24.04 end of life on 2029-05-31

**Scheduled end of life** as of 2029-05-31. Source: [distro-info-data Ubuntu releases](https://salsa.debian.org/debian/distro-info-data/-/raw/main/ubuntu.csv).

Check a version:

```bash
offing check pkg:deb/ubuntu/coreutils
```

distro-info-data Ubuntu releases gives 2029-05-31 as the end of life date for Ubuntu 24.04. This rule covers 11 coreutils package versions recorded for that release.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `distro` |
| Component | `pkg:deb/ubuntu/coreutils` |
| Affected versions | `vers:deb/9.1-1ubuntu2\|9.4-2ubuntu1\|9.4-2ubuntu2\|9.4-2ubuntu3\|9.4-2ubuntu4\|9.4-3ubuntu3\|9.4-3ubuntu5\|9.4-3ubuntu6\|9.4-3ubuntu6.1\|9.4-3ubuntu6.2\|9.4-3ubuntu6.3` |
| Date from the source | 2029-05-31 |
| Evidence last seen | 2026-12-14 |
| Reviewed | 2026-12-16 by ebb-gates@20, drafted by the `distro-packages` importer |
| Review due | 2027-12-16 (365 days after the last review) |
| Rule ID | `distro.ubuntu.coreutils.eol-2029-05-31` |

## Sources

- [distro-info-data Ubuntu releases](https://salsa.debian.org/debian/distro-info-data/-/raw/main/ubuntu.csv) (accessed 2026-12-16)
- [Ubuntu coreutils package records](https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=coreutils&exact_match=true&ws.size=300&distro_series=https%3A%2F%2Fapi.launchpad.net%2F1.0%2Fubuntu%2Fjammy) (accessed 2026-12-16)
- [Ubuntu coreutils package records](https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=coreutils&exact_match=true&ws.size=300&distro_series=https%3A%2F%2Fapi.launchpad.net%2F1.0%2Fubuntu%2Fnoble) (accessed 2026-12-16)
- [Ubuntu coreutils package records](https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=coreutils&exact_match=true&ws.size=300&distro_series=https%3A%2F%2Fapi.launchpad.net%2F1.0%2Fubuntu%2Fresolute) (accessed 2026-12-16)

## Detected by

No built-in detector reads `distro` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/distro.json).

## Related

### Other versions of this product

- [coreutils packages for Ubuntu 22.04 end of life on 2027-06-01](distro.ubuntu.coreutils.eol-2027-06-01.html)
- [coreutils packages for Ubuntu 26.04 end of life on 2031-05-29](distro.ubuntu.coreutils.eol-2031-05-29.html)

### Same ecosystem

- [apt packages for Alpine Linux 3.21 community end of life on 2025-05-01](distro.alpine.apt.eol-2025-05-01.html)
- [apt packages for Alpine Linux 3.22 community end of life on 2025-11-01](distro.alpine.apt.eol-2025-11-01.html)
- [apt packages for Alpine Linux 3.23 community end of life on 2026-05-01](distro.alpine.apt.eol-2026-05-01.html)
- [apt packages for Alpine Linux 3.25 community end of life on 2027-05-01](distro.alpine.apt.eol-2027-05-01.html)
- [bash packages for Alpine Linux 3.22 main end of life on 2027-05-01](distro.alpine.bash.eol-2027-05-01.html)
- [bash packages for Alpine Linux 3.23 main end of life on 2027-11-01](distro.alpine.bash.eol-2027-11-01.html)
- [bash packages for Alpine Linux 3.24 main end of life on 2028-06-01](distro.alpine.bash.eol-2028-06-01.html)
- [bash packages for Alpine Linux 3.25 main end of life on 2028-11-01](distro.alpine.bash.eol-2028-11-01.html)


## Data

This page is generated from [`registry/distro.json`](https://github.com/velella-sh/offing/blob/main/registry/distro.json), rule `distro.ubuntu.coreutils.eol-2029-05-31`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/distro.ubuntu.coreutils.eol-2029-05-31.html",
      "url": "https://velella.sh/offing/rules/distro.ubuntu.coreutils.eol-2029-05-31.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/distro.ubuntu.coreutils.eol-2029-05-31.html",
      "headline": "coreutils packages for Ubuntu 24.04 end of life on 2029-05-31 — dates, impact, migration",
      "description": "distro-info-data Ubuntu releases gives 2029-05-31 as the end of life date for Ubuntu 24.04. This rule covers 11 coreutils package versions recorded for that release.",
      "inLanguage": "en",
      "dateModified": "2026-12-16",
      "keywords": [
        "scheduled-end-of-life",
        "distro",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "coreutils packages for Ubuntu 24.04 end of life on 2029-05-31",
        "identifier": "pkg:deb/ubuntu/coreutils"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "distro-info-data Ubuntu releases",
          "url": "https://salsa.debian.org/debian/distro-info-data/-/raw/main/ubuntu.csv"
        },
        {
          "@type": "CreativeWork",
          "name": "Ubuntu coreutils package records",
          "url": "https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=coreutils&exact_match=true&ws.size=300&distro_series=https%3A%2F%2Fapi.launchpad.net%2F1.0%2Fubuntu%2Fjammy"
        },
        {
          "@type": "CreativeWork",
          "name": "Ubuntu coreutils package records",
          "url": "https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=coreutils&exact_match=true&ws.size=300&distro_series=https%3A%2F%2Fapi.launchpad.net%2F1.0%2Fubuntu%2Fnoble"
        },
        {
          "@type": "CreativeWork",
          "name": "Ubuntu coreutils package records",
          "url": "https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=coreutils&exact_match=true&ws.size=300&distro_series=https%3A%2F%2Fapi.launchpad.net%2F1.0%2Fubuntu%2Fresolute"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/distro.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/distro.ubuntu.coreutils.eol-2029-05-31.html#faq",
      "url": "https://velella.sh/offing/rules/distro.ubuntu.coreutils.eol-2029-05-31.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:deb/ubuntu/coreutils?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-05-31. Affected versions: vers:deb/9.1-1ubuntu2|9.4-2ubuntu1|9.4-2ubuntu2|9.4-2ubuntu3|9.4-2ubuntu4|9.4-3ubuntu3|9.4-3ubuntu5|9.4-3ubuntu6|9.4-3ubuntu6.1|9.4-3ubuntu6.2|9.4-3ubuntu6.3. Source: distro-info-data Ubuntu releases (https://salsa.debian.org/debian/distro-info-data/-/raw/main/ubuntu.csv)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:deb/ubuntu/coreutils?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:deb/ubuntu/coreutils."
          }
        }
      ]
    }
  ]
}
</script>
