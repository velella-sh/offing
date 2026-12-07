---
title: "Is Drupal end of life? — versions, dates, sources"
description: "Some Drupal releases are end of life. Drupal image release lines 10.5 and older are end-of-life as of 2026-07-01."
permalink: "/eol/docker-drupal.html"
canonical_url: "https://velella.sh/offing/eol/docker-drupal.html"
---

# Is Drupal end of life?

**Some Drupal releases are end of life.** Drupal image release lines 10.5 and older are end-of-life as of 2026-07-01. This page lists 1 reviewed lifecycle rule for `pkg:docker/library/drupal`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:docker/library/drupal
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Drupal image release lines 10.5 and older are end-of-life](../rules/container.drupal.eol-10.5-and-older.html) | End of life | 2026-07-01 | `vers:semver/<10.6.0` | [Drupal release policy (vendor)](https://www.drupal.org/about/core/policies/core-release-cycles/schedule), [Docker Official Image tags for drupal](https://github.com/docker-library/official-images/blob/master/library/drupal), [Drupal core 11.4.0 release record](https://www.drupal.org/project/drupal/releases/11.4.0) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/docker-drupal.html#faq",
  "url": "https://velella.sh/offing/eol/docker-drupal.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Drupal end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Drupal releases are end of life. Drupal image release lines 10.5 and older are end-of-life as of 2026-07-01. This page lists 1 reviewed lifecycle rule for pkg:docker/library/drupal, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Drupal?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:docker/library/drupal."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Drupal dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
