---
title: "Scala 3.0–3.2 no longer receive patches — dates, impact, migration"
description: "The Scala project's development guarantees page states that a non-LTS Scala 3 minor receives patches only until the next minor ships."
layout: doc
permalink: "/rules/scala.runtime.eos-3.0-3.2.html"
canonical_url: "https://velella.sh/offing/rules/scala.runtime.eos-3.0-3.2.html"
image: "/assets/og/scala.runtime.eos-3.0-3.2.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/scala.runtime.eos-3.0-3.2.json"
---

# Scala 3.0–3.2 no longer receive patches

**End of support** as of 2023-05-30. Replacement: Scala 3.3 LTS or a current Scala Next / LTS line. Source: [Scala development guarantees](https://www.scala-lang.org/development/).

Check a version:

```bash
offing check pkg:generic/scala
```

The Scala project's development guarantees page states that a non-LTS Scala 3 minor receives patches only until the next minor ships. Scala 3.0, 3.1, and 3.2 are frozen on their last patches; later fixes landed only in 3.3 LTS and newer lines.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `scala` |
| Component | `pkg:generic/scala` |
| Affected versions | `vers:semver/>=3.0.0\|<3.3.0` |
| Date from the source | 2023-05-30 |
| Replacement | Scala 3.3 LTS or a current Scala Next / LTS line |
| Evidence last seen | 2026-10-27 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `scala.runtime.eos-3.0-3.2` |

## Sources

- [Scala development guarantees](https://www.scala-lang.org/development/) (accessed 2026-12-06)
- [Scala 3.9 LTS released](https://scala-lang.org/news/3.9/) (accessed 2026-11-28)
- [Scala stable release archive](https://www.scala-lang.org/download/all.html) (accessed 2026-12-06)
- [Scala 3.3.0 release (GitHub, published 2023-05-30)](https://github.com/scala/scala3/releases/tag/3.3.0) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep .scala-version, build.sbt scalaVersion, CI matrices, and container images on one supported Scala 3 LTS or Next line.
- Confirm dependencies publish for the target Scala 3 line and re-resolve with sbt after changing the runtime.

**Steps**

1. **Raise the Scala version.** Change the reported declaration from Scala 3.0–3.2 to a supported release (see the replacement).
2. **Align other Scala version surfaces.** Update .scala-version, build.sbt scalaVersion, CI matrices, and Dockerfile Scala images so they agree.

**Verification**

- `scala -version`: Confirm the active Scala runtime is the intended release.
- `sbt -Dsbt.supershell=false compile`: Compile the project on the new Scala.
- `sbt -Dsbt.supershell=false test`: Run the sbt test suite on the new Scala.

## Detected by

The `scala` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Scala 2.11 reached end of life](scala.runtime.eol-2.11.html)
- [Scala 3.3 LTS reaches end-of-life in September 2027](scala.runtime.eol-3.3.html)
- [Scala 3.4 no longer receives patches](scala.runtime.eos-3.4.html)
- [Scala 3.5 no longer receives patches](scala.runtime.eos-3.5.html)
- [Scala 3.6 no longer receives patches](scala.runtime.eos-3.6.html)
- [Scala 3.7 no longer receives patches](scala.runtime.eos-3.7.html)
- [Scala 3.8 no longer receives patches](scala.runtime.eos-3.8.html)

### Same ecosystem

- [sbt 0.13 reached end of life](scala.sbt.eol-0.13.html)


## Data

This page is generated from [`registry/scala.json`](https://github.com/velella-sh/offing/blob/main/registry/scala.json), rule `scala.runtime.eos-3.0-3.2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/scala.runtime.eos-3.0-3.2.html",
      "url": "https://velella.sh/offing/rules/scala.runtime.eos-3.0-3.2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/scala.runtime.eos-3.0-3.2.html",
      "headline": "Scala 3.0–3.2 no longer receive patches — dates, impact, migration",
      "description": "The Scala project's development guarantees page states that a non-LTS Scala 3 minor receives patches only until the next minor ships.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "scala",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Scala 3.0–3.2 no longer receive patches",
        "identifier": "pkg:generic/scala"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Scala development guarantees",
          "url": "https://www.scala-lang.org/development/"
        },
        {
          "@type": "CreativeWork",
          "name": "Scala 3.9 LTS released",
          "url": "https://scala-lang.org/news/3.9/"
        },
        {
          "@type": "CreativeWork",
          "name": "Scala stable release archive",
          "url": "https://www.scala-lang.org/download/all.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Scala 3.3.0 release (GitHub, published 2023-05-30)",
          "url": "https://github.com/scala/scala3/releases/tag/3.3.0"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/scala.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/scala.runtime.eos-3.0-3.2.html#faq",
      "url": "https://velella.sh/offing/rules/scala.runtime.eos-3.0-3.2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/scala?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2023-05-30. Affected versions: vers:semver/>=3.0.0|\u003c3.3.0. Source: Scala development guarantees (https://www.scala-lang.org/development/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/scala?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scala 3.3 LTS or a current Scala Next / LTS line"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/scala?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/scala."
          }
        }
      ]
    }
  ]
}
</script>
