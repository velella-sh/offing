---
title: "Ubuntu image release line 22.04 reaches standard support end-of-life on 2027-06-01 — dates, impact, migration"
description: "Ubuntu 22.04 is scheduled to stop receiving standard security updates on 2027-06-01."
layout: doc
permalink: "/rules/container.ubuntu.eol-22.04.html"
canonical_url: "https://velella.sh/offing/rules/container.ubuntu.eol-22.04.html"
image: "/assets/og/container.ubuntu.eol-22.04.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/container.ubuntu.eol-22.04.json"
---

# Ubuntu image release line 22.04 reaches standard support end-of-life on 2027-06-01

**Scheduled end of life** as of 2027-06-01. Replacement: An ubuntu image on a later supported release line. Source: [Ubuntu release cycle](https://ubuntu.com/about/release-cycle).

Check a version:

```bash
offing check pkg:docker/library/ubuntu
```

Ubuntu 22.04 is scheduled to stop receiving standard security updates on 2027-06-01.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `container` |
| Component | `pkg:docker/library/ubuntu` |
| Affected versions | `vers:semver/>=22.0.0\|<22.10.0` |
| Date from the source | 2027-06-01 |
| Replacement | An ubuntu image on a later supported release line |
| Evidence last seen | 2026-10-26 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-11-28 (365 days after the last review) |
| Rule ID | `container.ubuntu.eol-22.04` |

## Sources

- [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) (accessed 2026-11-28)
- [Docker Official Image tags for ubuntu](https://github.com/docker-library/official-images/blob/master/library/ubuntu) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep the base image and deployment manifests that use ubuntu on one supported Ubuntu release line.
- Confirm the application and its dependencies work on the target Ubuntu release.

**Steps**

1. **Update the base image.** Change the reported FROM line or Compose image to a tag on a supported release line, and pin it to a digest if your policy requires.
2. **Align other image references.** Update other Dockerfiles, Compose files, CI service containers, and deployment manifests that use the same image so they agree.

**Verification**

- `docker build .`: Build the image on the new base.
- `docker run --rm IMAGE sh -c 'echo ok'`: Confirm the container starts on the new base.

## Detected by

The [`container`](../detectors/container.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Ubuntu image release lines 20.04 and older are past standard support end-of-life](container.ubuntu.eol-20.04-and-older.html)
- [Ubuntu image release line 14.04 reached extended support end-of-life on 2029-05-31](container.ubuntu.extended-support-14.04.html)
- [Ubuntu image release line 16.04 reaches extended support end-of-life on 2031-05-31](container.ubuntu.extended-support-16.04.html)
- [Ubuntu image release line 18.04 reaches extended support end-of-life on 2033-05-31](container.ubuntu.extended-support-18.04.html)
- [Ubuntu image release line 20.04 reaches extended support end-of-life on 2035-05-31](container.ubuntu.extended-support-20.04.html)
- [Ubuntu image release line 22.04 reaches extended support end-of-life on 2037-05-31](container.ubuntu.extended-support-22.04.html)
- [Ubuntu image release line 24.04 reaches extended support end-of-life on 2039-05-31](container.ubuntu.extended-support-24.04.html)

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

This page is generated from [`registry/container.json`](https://github.com/velella-sh/offing/blob/main/registry/container.json), rule `container.ubuntu.eol-22.04`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/container.ubuntu.eol-22.04.html",
      "url": "https://velella.sh/offing/rules/container.ubuntu.eol-22.04.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/container.ubuntu.eol-22.04.html",
      "headline": "Ubuntu image release line 22.04 reaches standard support end-of-life on 2027-06-01 — dates, impact, migration",
      "description": "Ubuntu 22.04 is scheduled to stop receiving standard security updates on 2027-06-01.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "scheduled-end-of-life",
        "container",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Ubuntu image release line 22.04 reaches standard support end-of-life on 2027-06-01",
        "identifier": "pkg:docker/library/ubuntu"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Ubuntu release cycle",
          "url": "https://ubuntu.com/about/release-cycle"
        },
        {
          "@type": "CreativeWork",
          "name": "Docker Official Image tags for ubuntu",
          "url": "https://github.com/docker-library/official-images/blob/master/library/ubuntu"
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
      "@id": "https://velella.sh/offing/rules/container.ubuntu.eol-22.04.html#faq",
      "url": "https://velella.sh/offing/rules/container.ubuntu.eol-22.04.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:docker/library/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-06-01. Affected versions: vers:semver/>=22.0.0|\u003c22.10.0. Source: Ubuntu release cycle (https://ubuntu.com/about/release-cycle)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:docker/library/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "An ubuntu image on a later supported release line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:docker/library/ubuntu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:docker/library/ubuntu."
          }
        }
      ]
    }
  ]
}
</script>
