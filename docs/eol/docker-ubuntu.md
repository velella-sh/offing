---
title: "Is Ubuntu end of life? — versions, dates, sources"
description: "Some Ubuntu releases are end of life. Ubuntu image release lines 20.04 and older are past standard support end-of-life as of 2025-05-29."
permalink: "/eol/docker-ubuntu.html"
canonical_url: "https://velella.sh/offing/eol/docker-ubuntu.html"
---

# Is Ubuntu end of life?

**Some Ubuntu releases are end of life.** Ubuntu image release lines 20.04 and older are past standard support end-of-life as of 2025-05-29. This page lists 8 reviewed lifecycle rules for `pkg:docker/library/ubuntu`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:docker/library/ubuntu
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Ubuntu image release lines 20.04 and older are past standard support end-of-life](../rules/container.ubuntu.eol-20.04-and-older.html) | End of life | 2025-05-29 | `vers:semver/<20.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle), [Docker Official Image tags for ubuntu](https://github.com/docker-library/official-images/blob/master/library/ubuntu), [Ubuntu Release Team release archive](https://ubuntu.com/project/docs/release-team/list-of-releases/), [Ubuntu 14.04 basic support ended 25 April 2019](https://lists.ubuntu.com/archives/ubuntu-announce/2019-May/000244.html), [Ubuntu 18.04 standard support ended 31 May 2023](https://lists.ubuntu.com/archives/ubuntu-security-announce/2023-June/007463.html), [Ubuntu 20.04 standard support ended 29 May 2025](https://lists.ubuntu.com/archives/ubuntu-announce/2025-May/000312.html) |
| [Ubuntu image release line 24.04 reaches extended support end-of-life on 2039-05-31](../rules/container.ubuntu.extended-support-24.04.html) | End of extended support | 2039-05-31 | `vers:semver/>=24.0.0\|<24.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) |
| [Ubuntu image release line 22.04 reaches extended support end-of-life on 2037-05-31](../rules/container.ubuntu.extended-support-22.04.html) | End of extended support | 2037-05-31 | `vers:semver/>=22.0.0\|<22.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) |
| [Ubuntu image release line 20.04 reaches extended support end-of-life on 2035-05-31](../rules/container.ubuntu.extended-support-20.04.html) | End of extended support | 2035-05-31 | `vers:semver/>=20.0.0\|<20.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) |
| [Ubuntu image release line 18.04 reaches extended support end-of-life on 2033-05-31](../rules/container.ubuntu.extended-support-18.04.html) | End of extended support | 2033-05-31 | `vers:semver/>=18.0.0\|<18.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) |
| [Ubuntu image release line 16.04 reaches extended support end-of-life on 2031-05-31](../rules/container.ubuntu.extended-support-16.04.html) | End of extended support | 2031-05-31 | `vers:semver/>=16.0.0\|<16.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle) |
| [Ubuntu image release line 14.04 reached extended support end-of-life on 2029-05-31](../rules/container.ubuntu.extended-support-14.04.html) | End of extended support | 2029-05-31 | `vers:semver/>=14.0.0\|<14.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle), [Docker Official Image tags for Ubuntu](https://github.com/docker-library/official-images/blob/master/library/ubuntu) |
| [Ubuntu image release line 22.04 reaches standard support end-of-life on 2027-06-01](../rules/container.ubuntu.eol-22.04.html) | Scheduled end of life | 2027-06-01 | `vers:semver/>=22.0.0\|<22.10.0` | [Ubuntu release cycle](https://ubuntu.com/about/release-cycle), [Docker Official Image tags for ubuntu](https://github.com/docker-library/official-images/blob/master/library/ubuntu) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/docker-ubuntu.html#faq",
  "url": "https://velella.sh/offing/eol/docker-ubuntu.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Ubuntu end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Ubuntu releases are end of life. Ubuntu image release lines 20.04 and older are past standard support end-of-life as of 2025-05-29. This page lists 8 reviewed lifecycle rules for pkg:docker/library/ubuntu, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Ubuntu?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:docker/library/ubuntu."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Ubuntu dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
