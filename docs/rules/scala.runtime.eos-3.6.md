---
title: "Scala 3.6 no longer receives patches — dates, impact, migration"
description: "The Scala project's development guarantees page states that a non-LTS Scala 3 minor receives patches only until the next minor ships. Scala 3.7.0 was released on 2025-05-07."
layout: doc
permalink: "/rules/scala.runtime.eos-3.6.html"
canonical_url: "https://velella.sh/offing/rules/scala.runtime.eos-3.6.html"
image: "/assets/og/scala.runtime.eos-3.6.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/scala.runtime.eos-3.6.json"
---

# Scala 3.6 no longer receives patches

**End of support** as of 2025-05-07. Replacement: Scala 3.3 LTS or Scala 3.9 LTS. Source: [Scala development guarantees](https://www.scala-lang.org/development/).

Check a version:

```bash
offing check pkg:generic/scala
```

The Scala project's development guarantees page states that a non-LTS Scala 3 minor receives patches only until the next minor ships. Scala 3.7.0 was released on 2025-05-07.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `scala` |
| Component | `pkg:generic/scala` |
| Affected versions | `vers:semver/>=3.6.0\|<3.7.0` |
| Date from the source | 2025-05-07 |
| Replacement | Scala 3.3 LTS or Scala 3.9 LTS |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `scala.runtime.eos-3.6` |

## Sources

- [Scala development guarantees](https://www.scala-lang.org/development/) (accessed 2026-12-06)
- [Scala 3.7.0 release](https://www.scala-lang.org/download/3.7.0.html) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep .scala-version, build.sbt scalaVersion, CI matrices, and container images on one supported Scala 3 LTS or Next line.
- Confirm dependencies publish for the target Scala 3 line and re-resolve with sbt after changing the runtime.

**Steps**

1. **Raise the Scala version.** Change the reported declaration from Scala 3.6 to a supported release (see the replacement).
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
- [Scala 3.0–3.2 no longer receive patches](scala.runtime.eos-3.0-3.2.html)
- [Scala 3.4 no longer receives patches](scala.runtime.eos-3.4.html)
- [Scala 3.5 no longer receives patches](scala.runtime.eos-3.5.html)
- [Scala 3.7 no longer receives patches](scala.runtime.eos-3.7.html)
- [Scala 3.8 no longer receives patches](scala.runtime.eos-3.8.html)

### Same ecosystem

- [sbt 0.13 reached end of life](scala.sbt.eol-0.13.html)


## Data

This page is generated from [`registry/scala.json`](https://github.com/velella-sh/offing/blob/main/registry/scala.json), rule `scala.runtime.eos-3.6`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/scala.runtime.eos-3.6.html",
      "url": "https://velella.sh/offing/rules/scala.runtime.eos-3.6.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/scala.runtime.eos-3.6.html",
      "headline": "Scala 3.6 no longer receives patches — dates, impact, migration",
      "description": "The Scala project's development guarantees page states that a non-LTS Scala 3 minor receives patches only until the next minor ships. Scala 3.7.0 was released on 2025-05-07.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "scala",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Scala 3.6 no longer receives patches",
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
          "name": "Scala 3.7.0 release",
          "url": "https://www.scala-lang.org/download/3.7.0.html"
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
      "@id": "https://velella.sh/offing/rules/scala.runtime.eos-3.6.html#faq",
      "url": "https://velella.sh/offing/rules/scala.runtime.eos-3.6.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/scala?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2025-05-07. Affected versions: vers:semver/>=3.6.0|\u003c3.7.0. Source: Scala development guarantees (https://www.scala-lang.org/development/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/scala?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scala 3.3 LTS or Scala 3.9 LTS"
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
