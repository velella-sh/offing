---
title: "Rails 8.0 bug-fix support ended — dates, impact, migration"
description: "Rails 8.0 bug-fix support ended on 2026-05-07 after a six-month extension."
layout: doc
permalink: "/rules/ruby.gem.rails-8.0.end-of-active-support.html"
canonical_url: "https://velella.sh/offing/rules/ruby.gem.rails-8.0.end-of-active-support.html"
image: "/assets/og/ruby.gem.rails-8.0.end-of-active-support.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/ruby.gem.rails-8.0.end-of-active-support.json"
---

# Rails 8.0 bug-fix support ended

**End of active support** as of 2026-05-07. Source: [New Rails Releases and End of Support Announcement](https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement).

Check a version:

```bash
offing check pkg:gem/rails
```

Rails 8.0 bug-fix support ended on 2026-05-07 after a six-month extension.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | medium |
| Ecosystem | `ruby` |
| Component | `pkg:gem/rails` |
| Affected versions | `vers:gem/>=8.0.0\|<8.1.0` |
| Date from the source | 2026-05-07 |
| Evidence last seen | 2026-12-03 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `ruby.gem.rails-8.0.end-of-active-support` |

## Sources

- [New Rails Releases and End of Support Announcement](https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement) (accessed 2026-12-06)
- [Rails maintenance policy](https://rubyonrails.org/maintenance) (accessed 2026-12-06)

## Detected by

The `ruby` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Rails 7.2 is end-of-life](ruby.gem.rails-7.2.end-of-life.html)
- [Rails 8.0 security support ended](ruby.gem.rails-8.0.scheduled-end-of-life.html)
- [Rails 8.1 bug-fix support ended](ruby.gem.rails-8.1.end-of-active-support.html)
- [Rails 8.1 security support ends](ruby.gem.rails-8.1.scheduled-end-of-life.html)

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

This page is generated from [`registry/ruby.json`](https://github.com/velella-sh/offing/blob/main/registry/ruby.json), rule `ruby.gem.rails-8.0.end-of-active-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.end-of-active-support.html",
      "url": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.end-of-active-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.end-of-active-support.html",
      "headline": "Rails 8.0 bug-fix support ended — dates, impact, migration",
      "description": "Rails 8.0 bug-fix support ended on 2026-05-07 after a six-month extension.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-active-support",
        "ruby",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Rails 8.0 bug-fix support ended",
        "identifier": "pkg:gem/rails"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "New Rails Releases and End of Support Announcement",
          "url": "https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement"
        },
        {
          "@type": "CreativeWork",
          "name": "Rails maintenance policy",
          "url": "https://rubyonrails.org/maintenance"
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
      "@id": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.end-of-active-support.html#faq",
      "url": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.end-of-active-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:gem/rails?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2026-05-07. Affected versions: vers:gem/>=8.0.0|\u003c8.1.0. Source: New Rails Releases and End of Support Announcement (https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:gem/rails?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:gem/rails."
          }
        }
      ]
    }
  ]
}
</script>
