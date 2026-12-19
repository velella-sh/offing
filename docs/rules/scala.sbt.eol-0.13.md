---
title: "sbt 0.13 reached end of life — dates, impact, migration"
description: "The sbt download page lists the 0.13.x series as end of life on 2018-11-30 after five years. The final release in that line is 0.13.18."
layout: doc
permalink: "/rules/scala.sbt.eol-0.13.html"
canonical_url: "https://velella.sh/offing/rules/scala.sbt.eol-0.13.html"
image: "/assets/og/scala.sbt.eol-0.13.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/scala.sbt.eol-0.13.json"
---

# sbt 0.13 reached end of life

**End of life** as of 2018-11-30. Replacement: sbt 1.x or sbt 2.x. Source: [sbt download — release timeline](https://www.scala-sbt.org/download/).

Check a version:

```bash
offing check pkg:github/sbt/sbt
```

The sbt download page lists the 0.13.x series as end of life on 2018-11-30 after five years. The final release in that line is 0.13.18.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `scala` |
| Component | `pkg:github/sbt/sbt` |
| Affected versions | `vers:semver/>=0.13.0\|<1.0.0` |
| Date from the source | 2018-11-30 |
| Replacement | sbt 1.x or sbt 2.x |
| Evidence last seen | 2026-10-27 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-02-26 (90 days after the last review) |
| Rule ID | `scala.sbt.eol-0.13` |

## Sources

- [sbt download — release timeline](https://www.scala-sbt.org/download/) (accessed 2026-11-28)
- [Migrating from sbt 0.13.x](https://www.scala-sbt.org/1.x/docs/Migrating-from-sbt-013x.html) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep project/build.properties sbt.version, the installed sbt launcher, and CI sbt setup on one supported sbt major.
- Migrate build definitions away from 0.13-only syntax before raising sbt.version; see the migration guide.

**Steps**

1. **Raise the sbt version.** Change project/build.properties sbt.version from 0.13.x to a supported release (see the replacement).
2. **Migrate the build definition.** Apply the sbt 0.13 → 1.x migration guide for operators, Build.scala layouts, and plugins, then re-resolve plugins.

**Verification**

- `sbt -Dsbt.supershell=false sbtVersion`: Confirm the active sbt version is the intended release.
- `sbt -Dsbt.supershell=false compile`: Compile the project on the new sbt.
- `sbt -Dsbt.supershell=false test`: Run the sbt test suite on the new sbt.

## Detected by

The `scala` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Scala 2.11 reached end of life](scala.runtime.eol-2.11.html)
- [Scala 3.3 LTS reaches end-of-life in September 2027](scala.runtime.eol-3.3.html)
- [Scala 3.0–3.2 no longer receive patches](scala.runtime.eos-3.0-3.2.html)
- [Scala 3.4 no longer receives patches](scala.runtime.eos-3.4.html)
- [Scala 3.5 no longer receives patches](scala.runtime.eos-3.5.html)
- [Scala 3.6 no longer receives patches](scala.runtime.eos-3.6.html)
- [Scala 3.7 no longer receives patches](scala.runtime.eos-3.7.html)
- [Scala 3.8 no longer receives patches](scala.runtime.eos-3.8.html)


## Data

This page is generated from [`registry/scala.json`](https://github.com/velella-sh/offing/blob/main/registry/scala.json), rule `scala.sbt.eol-0.13`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/scala.sbt.eol-0.13.html",
      "url": "https://velella.sh/offing/rules/scala.sbt.eol-0.13.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/scala.sbt.eol-0.13.html",
      "headline": "sbt 0.13 reached end of life — dates, impact, migration",
      "description": "The sbt download page lists the 0.13.x series as end of life on 2018-11-30 after five years. The final release in that line is 0.13.18.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-life",
        "scala",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "sbt 0.13 reached end of life",
        "identifier": "pkg:github/sbt/sbt"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "sbt download — release timeline",
          "url": "https://www.scala-sbt.org/download/"
        },
        {
          "@type": "CreativeWork",
          "name": "Migrating from sbt 0.13.x",
          "url": "https://www.scala-sbt.org/1.x/docs/Migrating-from-sbt-013x.html"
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
      "@id": "https://velella.sh/offing/rules/scala.sbt.eol-0.13.html#faq",
      "url": "https://velella.sh/offing/rules/scala.sbt.eol-0.13.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/sbt/sbt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2018-11-30. Affected versions: vers:semver/>=0.13.0|\u003c1.0.0. Source: sbt download — release timeline (https://www.scala-sbt.org/download/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/sbt/sbt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "sbt 1.x or sbt 2.x"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/sbt/sbt?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/sbt/sbt."
          }
        }
      ]
    }
  ]
}
</script>
