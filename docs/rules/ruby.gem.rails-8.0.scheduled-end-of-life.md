---
title: "Rails 8.0 security support ended — dates, impact, migration"
description: "Rails 8.0 security support ended on 2026-11-07. The Rails 8.0.5.2 security release reaffirmed this cutoff."
layout: doc
permalink: "/rules/ruby.gem.rails-8.0.scheduled-end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/ruby.gem.rails-8.0.scheduled-end-of-life.html"
image: "/assets/og/ruby.gem.rails-8.0.scheduled-end-of-life.svg"
review_date: "2026-12-03"
last_modified_at: "2026-12-03"
json_twin: "/rules/ruby.gem.rails-8.0.scheduled-end-of-life.json"
---

# Rails 8.0 security support ended

**End of life** as of 2026-11-07. Replacement: Rails 8.1.x. Source: [Ruby on Rails maintenance policy](https://rubyonrails.org/maintenance).

Check a version:

```bash
offing check pkg:gem/rails
```

Rails 8.0 security support ended on 2026-11-07. The Rails 8.0.5.2 security release reaffirmed this cutoff.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `ruby` |
| Component | `pkg:gem/rails` |
| Affected versions | `vers:gem/>=8.0.0\|<8.1.0` |
| Date from the source | 2026-11-07 |
| Replacement | Rails 8.1.x |
| Evidence last seen | 2026-10-23 |
| Reviewed | 2026-12-03 by codex-agent |
| Review due | 2027-03-03 (90 days after the last review) |
| Rule ID | `ruby.gem.rails-8.0.scheduled-end-of-life` |

## Sources

- [Ruby on Rails maintenance policy](https://rubyonrails.org/maintenance) (accessed 2026-12-03)
- [Rails Versions 8.0.5.2 and 8.1.4.1 have been released!](https://rubyonrails.org/2026/11/4/Rails-8.0.5.2-and-8.1.4.1-have-been-released) (accessed 2026-12-03)
- [Upgrading Ruby on Rails](https://guides.rubyonrails.org/upgrading_ruby_on_rails.html) (accessed 2026-12-03)

## Migration

**Constraints**

- Preserve application behavior and public interfaces while applying the official Rails 8.1 upgrade section.
- Keep the Gemfile requirement and every Gemfile.lock on the same Rails 8.1 release series.

**Steps**

1. **Upgrade Rails to 8.1.** Set Rails to the latest 8.1 patch in the Gemfile and run `bundle update rails` to refresh every Gemfile.lock.
2. **Apply the Rails 8.1 upgrade section.** Follow the official 8.0-to-8.1 section and resolve each listed behavior change before enabling the Rails 8.1 framework defaults.
3. **Review the Rails 8.1 defaults.** Run `bin/rails app:update`, review every generated change, enable the new framework defaults gradually, and update `config.load_defaults` only after the application is ready.

**Verification**

- `bundle check`: Confirm the updated Rails dependency set is installed and consistent.
- `bin/rails test`: Run the Rails test suite after the upgrade.
- `bin/rails runner 'puts Rails.version'`: Confirm the application boots on Rails 8.1.

## Detected by

The `ruby` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Rails 7.2 is end-of-life](ruby.gem.rails-7.2.end-of-life.html)
- [Rails 8.0 bug-fix support ended](ruby.gem.rails-8.0.end-of-active-support.html)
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

This page is generated from [`registry/ruby.json`](https://github.com/velella-sh/offing/blob/main/registry/ruby.json), rule `ruby.gem.rails-8.0.scheduled-end-of-life`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.scheduled-end-of-life.html",
      "url": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.scheduled-end-of-life.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.scheduled-end-of-life.html",
      "headline": "Rails 8.0 security support ended — dates, impact, migration",
      "description": "Rails 8.0 security support ended on 2026-11-07. The Rails 8.0.5.2 security release reaffirmed this cutoff.",
      "inLanguage": "en",
      "dateModified": "2026-12-03",
      "keywords": [
        "end-of-life",
        "ruby",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Rails 8.0 security support ended",
        "identifier": "pkg:gem/rails"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Ruby on Rails maintenance policy",
          "url": "https://rubyonrails.org/maintenance"
        },
        {
          "@type": "CreativeWork",
          "name": "Rails Versions 8.0.5.2 and 8.1.4.1 have been released!",
          "url": "https://rubyonrails.org/2026/11/4/Rails-8.0.5.2-and-8.1.4.1-have-been-released"
        },
        {
          "@type": "CreativeWork",
          "name": "Upgrading Ruby on Rails",
          "url": "https://guides.rubyonrails.org/upgrading_ruby_on_rails.html"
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
      "@id": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.scheduled-end-of-life.html#faq",
      "url": "https://velella.sh/offing/rules/ruby.gem.rails-8.0.scheduled-end-of-life.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:gem/rails?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-11-07. Affected versions: vers:gem/>=8.0.0|\u003c8.1.0. Source: Ruby on Rails maintenance policy (https://rubyonrails.org/maintenance)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:gem/rails?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Rails 8.1.x"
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
