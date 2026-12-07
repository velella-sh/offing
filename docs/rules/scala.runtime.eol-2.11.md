---
title: "Scala 2.11 reached end of life — dates, impact, migration"
description: "The Scala project's development guarantees page states that Scala 2.11 reached end-of-life in 2016. It remains available in some contexts, but it is no longer maintained."
layout: doc
permalink: "/rules/scala.runtime.eol-2.11.html"
canonical_url: "https://velella.sh/offing/rules/scala.runtime.eol-2.11.html"
image: "/assets/og/scala.runtime.eol-2.11.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/scala.runtime.eol-2.11.json"
---

# Scala 2.11 reached end of life

**End of life.** The source gives no day. Replacement: Scala 2.13 or Scala 3. Source: [Scala development guarantees](https://www.scala-lang.org/development/).

Check a version:

```bash
offing check pkg:generic/scala
```

The Scala project's development guarantees page states that Scala 2.11 reached end-of-life in 2016. It remains available in some contexts, but it is no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `scala` |
| Component | `pkg:generic/scala` |
| Affected versions | `vers:semver/>=2.11.0\|<2.12.0` |
| Date from the source | The source gives no day |
| Replacement | Scala 2.13 or Scala 3 |
| Evidence last seen | 2026-10-27 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `scala.runtime.eol-2.11` |

## Sources

- [Scala development guarantees](https://www.scala-lang.org/development/) (accessed 2026-12-06)
- [Scala 2 maintenance plans](https://www.scala-lang.org/blog/2024/12/16/scala-2-maintenance.html) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep .scala-version, build.sbt scalaVersion, CI setup-java / setup-scala versions, and container images on one supported Scala release line.
- Confirm libraryDependencies cross-build or resolve on the target Scala and re-resolve with sbt after changing the runtime.

**Steps**

1. **Raise the Scala version.** Change the reported declaration from Scala 2.11 to a supported release (see the replacement), using the project's existing version manager or sbt setting.
2. **Align other Scala version surfaces.** Update .scala-version, build.sbt scalaVersion, CI matrices, and Dockerfile Scala images so they agree.

**Verification**

- `scala -version`: Confirm the active Scala runtime is the intended release.
- `sbt -Dsbt.supershell=false compile`: Compile the project on the new Scala.
- `sbt -Dsbt.supershell=false test`: Run the sbt test suite on the new Scala.

## Detected by

The `scala` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Scala 3.3 LTS reaches end-of-life in September 2027](scala.runtime.eol-3.3.html)
- [Scala 3.0–3.2 no longer receive patches](scala.runtime.eos-3.0-3.2.html)
- [Scala 3.4 no longer receives patches](scala.runtime.eos-3.4.html)
- [Scala 3.5 no longer receives patches](scala.runtime.eos-3.5.html)
- [Scala 3.6 no longer receives patches](scala.runtime.eos-3.6.html)
- [Scala 3.7 no longer receives patches](scala.runtime.eos-3.7.html)
- [Scala 3.8 no longer receives patches](scala.runtime.eos-3.8.html)

### Same ecosystem

- [sbt 0.13 reached end of life](scala.sbt.eol-0.13.html)


## Data

This page is generated from [`registry/scala.json`](https://github.com/velella-sh/offing/blob/main/registry/scala.json), rule `scala.runtime.eol-2.11`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/scala.runtime.eol-2.11.html",
      "url": "https://velella.sh/offing/rules/scala.runtime.eol-2.11.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/scala.runtime.eol-2.11.html",
      "headline": "Scala 2.11 reached end of life — dates, impact, migration",
      "description": "The Scala project's development guarantees page states that Scala 2.11 reached end-of-life in 2016. It remains available in some contexts, but it is no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "scala",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Scala 2.11 reached end of life",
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
          "name": "Scala 2 maintenance plans",
          "url": "https://www.scala-lang.org/blog/2024/12/16/scala-2-maintenance.html"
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
      "@id": "https://velella.sh/offing/rules/scala.runtime.eol-2.11.html#faq",
      "url": "https://velella.sh/offing/rules/scala.runtime.eol-2.11.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/scala?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/>=2.11.0|\u003c2.12.0. Source: Scala development guarantees (https://www.scala-lang.org/development/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/scala?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scala 2.13 or Scala 3"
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
