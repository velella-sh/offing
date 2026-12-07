---
title: "Is Scala end of life? — versions, dates, sources"
description: "Some Scala releases are end of life. Scala 2.11 reached end of life. The source gives no day."
permalink: "/eol/scala.html"
canonical_url: "https://velella.sh/offing/eol/scala.html"
---

# Is Scala end of life?

**Some Scala releases are end of life.** Scala 2.11 reached end of life. The source gives no day. This page lists 8 reviewed lifecycle rules for `pkg:generic/scala`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/scala
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Scala 2.11 reached end of life](../rules/scala.runtime.eol-2.11.html) | End of life | The source gives no day | `vers:semver/>=2.11.0\|<2.12.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 2 maintenance plans](https://www.scala-lang.org/blog/2024/12/16/scala-2-maintenance.html) |
| [Scala 3.8 no longer receives patches](../rules/scala.runtime.eos-3.8.html) | End of support | 2026-09-03 | `vers:semver/>=3.8.0\|<3.9.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 3.9.0 LTS release](https://www.scala-lang.org/download/3.9.0.html) |
| [Scala 3.7 no longer receives patches](../rules/scala.runtime.eos-3.7.html) | End of support | 2026-01-22 | `vers:semver/>=3.7.0\|<3.8.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 3.8 release announcement](https://www.scala-lang.org/news/3.8/) |
| [Scala 3.6 no longer receives patches](../rules/scala.runtime.eos-3.6.html) | End of support | 2025-05-07 | `vers:semver/>=3.6.0\|<3.7.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 3.7.0 release](https://www.scala-lang.org/download/3.7.0.html) |
| [Scala 3.5 no longer receives patches](../rules/scala.runtime.eos-3.5.html) | End of support | 2024-12-10 | `vers:semver/>=3.5.0\|<3.6.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 3.6.2 release](https://scala-lang.org/download/3.6.2.html) |
| [Scala 3.4 no longer receives patches](../rules/scala.runtime.eos-3.4.html) | End of support | 2024-08-22 | `vers:semver/>=3.4.0\|<3.5.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 3.5.0 release](https://www.scala-lang.org/download/3.5.0.html) |
| [Scala 3.0–3.2 no longer receive patches](../rules/scala.runtime.eos-3.0-3.2.html) | End of support | 2023-05-30 | `vers:semver/>=3.0.0\|<3.3.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 3.9 LTS released](https://scala-lang.org/news/3.9/), [Scala stable release archive](https://www.scala-lang.org/download/all.html), [Scala 3.3.0 release (GitHub, published 2023-05-30)](https://github.com/scala/scala3/releases/tag/3.3.0) |
| [Scala 3.3 LTS reaches end-of-life in September 2027](../rules/scala.runtime.eol-3.3.html) | Scheduled end of life | 2027-09-30 | `vers:semver/>=3.3.0\|<3.4.0` | [Scala development guarantees](https://www.scala-lang.org/development/), [Scala 3.9 LTS released](https://www.scala-lang.org/news/3.9/) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/scala.html#faq",
  "url": "https://velella.sh/offing/eol/scala.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Scala end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Scala releases are end of life. Scala 2.11 reached end of life. The source gives no day. This page lists 8 reviewed lifecycle rules for pkg:generic/scala, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Scala?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/scala."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Scala dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
