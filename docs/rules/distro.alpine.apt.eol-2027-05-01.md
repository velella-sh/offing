---
title: "apt packages for Alpine Linux 3.25 community end of life on 2027-05-01 — dates, impact, migration"
description: "Alpine Linux release branches gives 2027-05-01 as the end of life date for Alpine Linux 3.25 community. This rule covers 1 apt package version recorded for that release."
layout: doc
permalink: "/rules/distro.alpine.apt.eol-2027-05-01.html"
canonical_url: "https://velella.sh/offing/rules/distro.alpine.apt.eol-2027-05-01.html"
image: "/assets/og/distro.alpine.apt.eol-2027-05-01.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/distro.alpine.apt.eol-2027-05-01.json"
---

# apt packages for Alpine Linux 3.25 community end of life on 2027-05-01

**Scheduled end of life** as of 2027-05-01. Source: [Alpine Linux release branches](https://alpinelinux.org/releases.json).

Check a version:

```bash
offing check pkg:apk/alpine/apt
```

Alpine Linux release branches gives 2027-05-01 as the end of life date for Alpine Linux 3.25 community. This rule covers 1 apt package version recorded for that release.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `distro` |
| Component | `pkg:apk/alpine/apt` |
| Affected versions | `vers:apk/3.2.1-r0` |
| Date from the source | 2027-05-01 |
| Evidence last seen | 2026-12-14 |
| Reviewed | 2026-12-14 by ebb-gates@18, drafted by the `distro-packages` importer |
| Review due | 2027-12-14 (365 days after the last review) |
| Rule ID | `distro.alpine.apt.eol-2027-05-01` |

## Sources

- [Alpine Linux release branches](https://alpinelinux.org/releases.json) (accessed 2026-12-14)
- [Alpine Linux apt package records](https://raw.githubusercontent.com/alpinelinux/aports/3.25-stable/community/apt/APKBUILD) (accessed 2026-12-14)
- [Alpine Linux apt package records](https://raw.githubusercontent.com/alpinelinux/aports/3.24-stable/community/apt/APKBUILD) (accessed 2026-12-14)
- [Alpine Linux apt package records](https://raw.githubusercontent.com/alpinelinux/aports/3.23-stable/community/apt/APKBUILD) (accessed 2026-12-14)
- [Alpine Linux apt package records](https://raw.githubusercontent.com/alpinelinux/aports/3.22-stable/community/apt/APKBUILD) (accessed 2026-12-14)
- [Alpine Linux apt package records](https://raw.githubusercontent.com/alpinelinux/aports/3.21-stable/community/apt/APKBUILD) (accessed 2026-12-14)

## Detected by

No built-in detector reads `distro` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/distro.json).

## Related

### Other versions of this product

- [apt packages for Alpine Linux 3.21 community end of life on 2025-05-01](distro.alpine.apt.eol-2025-05-01.html)
- [apt packages for Alpine Linux 3.22 community end of life on 2025-11-01](distro.alpine.apt.eol-2025-11-01.html)
- [apt packages for Alpine Linux 3.23 community end of life on 2026-05-01](distro.alpine.apt.eol-2026-05-01.html)

### Same ecosystem

- [bash packages for Alpine Linux 3.22 main end of life on 2027-05-01](distro.alpine.bash.eol-2027-05-01.html)
- [bash packages for Alpine Linux 3.23 main end of life on 2027-11-01](distro.alpine.bash.eol-2027-11-01.html)
- [bash packages for Alpine Linux 3.24 main end of life on 2028-06-01](distro.alpine.bash.eol-2028-06-01.html)
- [bash packages for Alpine Linux 3.25 main end of life on 2028-11-01](distro.alpine.bash.eol-2028-11-01.html)
- [coreutils packages for Alpine Linux 3.21 main end of life on 2026-11-01](distro.alpine.coreutils.eol-2026-11-01.html)
- [coreutils packages for Alpine Linux 3.22 main end of life on 2027-05-01](distro.alpine.coreutils.eol-2027-05-01.html)
- [coreutils packages for Alpine Linux 3.23 main end of life on 2027-11-01](distro.alpine.coreutils.eol-2027-11-01.html)
- [coreutils packages for Alpine Linux 3.24 main end of life on 2028-06-01](distro.alpine.coreutils.eol-2028-06-01.html)


## Data

This page is generated from [`registry/distro.json`](https://github.com/velella-sh/offing/blob/main/registry/distro.json), rule `distro.alpine.apt.eol-2027-05-01`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/distro.alpine.apt.eol-2027-05-01.html",
      "url": "https://velella.sh/offing/rules/distro.alpine.apt.eol-2027-05-01.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/distro.alpine.apt.eol-2027-05-01.html",
      "headline": "apt packages for Alpine Linux 3.25 community end of life on 2027-05-01 — dates, impact, migration",
      "description": "Alpine Linux release branches gives 2027-05-01 as the end of life date for Alpine Linux 3.25 community. This rule covers 1 apt package version recorded for that release.",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "scheduled-end-of-life",
        "distro",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "apt packages for Alpine Linux 3.25 community end of life on 2027-05-01",
        "identifier": "pkg:apk/alpine/apt"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Alpine Linux release branches",
          "url": "https://alpinelinux.org/releases.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Alpine Linux apt package records",
          "url": "https://raw.githubusercontent.com/alpinelinux/aports/3.25-stable/community/apt/APKBUILD"
        },
        {
          "@type": "CreativeWork",
          "name": "Alpine Linux apt package records",
          "url": "https://raw.githubusercontent.com/alpinelinux/aports/3.24-stable/community/apt/APKBUILD"
        },
        {
          "@type": "CreativeWork",
          "name": "Alpine Linux apt package records",
          "url": "https://raw.githubusercontent.com/alpinelinux/aports/3.23-stable/community/apt/APKBUILD"
        },
        {
          "@type": "CreativeWork",
          "name": "Alpine Linux apt package records",
          "url": "https://raw.githubusercontent.com/alpinelinux/aports/3.22-stable/community/apt/APKBUILD"
        },
        {
          "@type": "CreativeWork",
          "name": "Alpine Linux apt package records",
          "url": "https://raw.githubusercontent.com/alpinelinux/aports/3.21-stable/community/apt/APKBUILD"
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
      "@id": "https://velella.sh/offing/rules/distro.alpine.apt.eol-2027-05-01.html#faq",
      "url": "https://velella.sh/offing/rules/distro.alpine.apt.eol-2027-05-01.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:apk/alpine/apt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-05-01. Affected versions: vers:apk/3.2.1-r0. Source: Alpine Linux release branches (https://alpinelinux.org/releases.json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:apk/alpine/apt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:apk/alpine/apt."
          }
        }
      ]
    }
  ]
}
</script>
