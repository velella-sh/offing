---
title: "Is Debian end of life? — versions, dates, sources"
description: "Some Debian releases are end of life. Debian image release lines 11 and older are end-of-life as of 2026-08-31."
permalink: "/eol/docker-debian.html"
canonical_url: "https://velella.sh/offing/eol/docker-debian.html"
---

# Is Debian end of life?

**Some Debian releases are end of life.** Debian image release lines 11 and older are end-of-life as of 2026-08-31. This page lists 5 reviewed lifecycle rules for `pkg:docker/library/debian`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:docker/library/debian
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Debian image release lines 11 and older are end-of-life](../rules/container.debian.eol-11-and-older.html) | End of life | 2026-08-31 | `vers:semver/<12.0.0` | [Debian LTS](https://wiki.debian.org/LTS), [Debian Releases](https://www.debian.org/releases/), [Docker Official Image tags for debian](https://github.com/docker-library/official-images/blob/master/library/debian) |
| [Debian image release line 11 Extended Long Term Support ends on 2031-06-30](../rules/container.debian.extended-support-11.html) | End of extended support | 2031-06-30 | `vers:semver/>=11.0.0\|<12.0.0` | [Debian Extended LTS](https://wiki.debian.org/LTS/Extended) |
| [Debian image release line 10 Extended Long Term Support ends on 2029-06-30](../rules/container.debian.extended-support-10.html) | End of extended support | 2029-06-30 | `vers:semver/>=10.0.0\|<11.0.0` | [Debian Extended LTS](https://wiki.debian.org/LTS/Extended), [Debian 13 lifecycle and release notes](https://www.debian.org/releases/trixie/), [Docker Official Image tags for Debian](https://github.com/docker-library/official-images/blob/master/library/debian) |
| [Debian 13 image long-term support ends on 2030-06-30](../rules/container.debian.eol-13.html) | Scheduled end of life | 2030-06-30 | `vers:semver/>=13.0.0\|<14.0.0` | [Debian 13 (trixie) release information](https://www.debian.org/releases/trixie/) |
| [Debian 12 image long-term support ends on June 30, 2028](../rules/container.debian.eol-12.html) | Scheduled end of life | 2028-06-30 | `vers:semver/>=12.0.0\|<13.0.0` | [Debian Bookworm release information](https://www.debian.org/releases/bookworm/), [Docker Official Images Debian library definition](https://github.com/docker-library/official-images/blob/c788a3606c4d0231711ae26d9e6de137e60d1002/library/debian) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/docker-debian.html#faq",
  "url": "https://velella.sh/offing/eol/docker-debian.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Debian end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Debian releases are end of life. Debian image release lines 11 and older are end-of-life as of 2026-08-31. This page lists 5 reviewed lifecycle rules for pkg:docker/library/debian, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Debian?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:docker/library/debian."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Debian dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
