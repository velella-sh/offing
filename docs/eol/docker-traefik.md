---
title: "Is Traefik end of life? — versions, dates, sources"
description: "Some Traefik releases are end of life. Traefik image release lines 3.6 and older are end-of-life as of 2026-09-07."
permalink: "/eol/docker-traefik.html"
canonical_url: "https://velella.sh/offing/eol/docker-traefik.html"
---

# Is Traefik end of life?

**Some Traefik releases are end of life.** Traefik image release lines 3.6 and older are end-of-life as of 2026-09-07. This page lists 1 reviewed lifecycle rule for `pkg:docker/library/traefik`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:docker/library/traefik
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Traefik image release lines 3.6 and older are end-of-life](../rules/container.traefik.eol-3.6-and-older.html) | End of life | 2026-09-07 | `vers:semver/<3.7.0` | [Traefik Proxy release policy and maintenance status](https://doc.traefik.io/traefik/deprecation/releases/), [Docker Official Image tags for traefik](https://github.com/docker-library/official-images/blob/master/library/traefik) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/docker-traefik.html#faq",
  "url": "https://velella.sh/offing/eol/docker-traefik.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Traefik end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Traefik releases are end of life. Traefik image release lines 3.6 and older are end-of-life as of 2026-09-07. This page lists 1 reviewed lifecycle rule for pkg:docker/library/traefik, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Traefik?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:docker/library/traefik."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Traefik dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
