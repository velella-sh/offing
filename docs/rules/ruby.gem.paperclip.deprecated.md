---
title: "Paperclip is deprecated — dates, impact, migration"
description: "thoughtbot deprecated the Paperclip gem and accepts pull requests only for its migration guide."
layout: doc
permalink: "/rules/ruby.gem.paperclip.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/ruby.gem.paperclip.deprecated.html"
image: "/assets/og/ruby.gem.paperclip.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/ruby.gem.paperclip.deprecated.json"
---

# Paperclip is deprecated

**Deprecated.** The source gives no day. Replacement: Active Storage for new Rails projects or kt-paperclip for existing projects. Source: [Paperclip deprecation and migration options](https://raw.githubusercontent.com/thoughtbot/paperclip/master/README.md).

Check a version:

```bash
offing check pkg:gem/paperclip
```

thoughtbot deprecated the Paperclip gem and accepts pull requests only for its migration guide.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `ruby` |
| Component | `pkg:gem/paperclip` |
| Affected versions | `vers:gem/*` |
| Date from the source | The source gives no day |
| Replacement | Active Storage for new Rails projects or kt-paperclip for existing projects |
| Evidence last seen | 2026-12-19 |
| Reviewed | 2026-12-19 by ebb-gates@24 |
| Review due | 2027-03-19 (90 days after the last review) |
| Rule ID | `ruby.gem.paperclip.deprecated` |

## Sources

- [Paperclip deprecation and migration options](https://raw.githubusercontent.com/thoughtbot/paperclip/master/README.md) (accessed 2026-12-19)

## Detected by

The `ruby` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [actioncable 6.0 upstream security support ended](ruby.framework.rails.actioncable.6.0.support.html)
- [actionmailbox 6.0 upstream security support ended](ruby.framework.rails.actionmailbox.6.0.support.html)
- [actionmailer 6.0 upstream security support ended](ruby.framework.rails.actionmailer.6.0.support.html)
- [actionpack 6.0 upstream security support ended](ruby.framework.rails.actionpack.6.0.support.html)
- [actiontext 6.0 upstream security support ended](ruby.framework.rails.actiontext.6.0.support.html)
- [actionview 6.0 upstream security support ended](ruby.framework.rails.actionview.6.0.support.html)
- [activejob 6.0 upstream security support ended](ruby.framework.rails.activejob.6.0.support.html)
- [activemodel 6.0 upstream security support ended](ruby.framework.rails.activemodel.6.0.support.html)


## Data

This page is generated from [`registry/ruby.json`](https://github.com/velella-sh/offing/blob/main/registry/ruby.json), rule `ruby.gem.paperclip.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ruby.gem.paperclip.deprecated.html",
      "url": "https://velella.sh/offing/rules/ruby.gem.paperclip.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ruby.gem.paperclip.deprecated.html",
      "headline": "Paperclip is deprecated — dates, impact, migration",
      "description": "thoughtbot deprecated the Paperclip gem and accepts pull requests only for its migration guide.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "ruby",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Paperclip is deprecated",
        "identifier": "pkg:gem/paperclip"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Paperclip deprecation and migration options",
          "url": "https://raw.githubusercontent.com/thoughtbot/paperclip/master/README.md"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/ruby.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/ruby.gem.paperclip.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/ruby.gem.paperclip.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:gem/paperclip?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:gem/*. Source: Paperclip deprecation and migration options (https://raw.githubusercontent.com/thoughtbot/paperclip/master/README.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:gem/paperclip?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Active Storage for new Rails projects or kt-paperclip for existing projects"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:gem/paperclip?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:gem/paperclip."
          }
        }
      ]
    }
  ]
}
</script>
