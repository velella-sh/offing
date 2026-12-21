---
title: "Rails 7.2 is end-of-life — dates, impact, migration"
description: "The Rails maintenance policy no longer lists Rails 7.2.x as supported. The Rails end-of-support announcement set its security support deadline to 2026-08-09."
layout: doc
permalink: "/rules/ruby.gem.rails-7.2.end-of-life.html"
canonical_url: "https://velella.sh/offing/rules/ruby.gem.rails-7.2.end-of-life.html"
image: "/assets/og/ruby.gem.rails-7.2.end-of-life.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/ruby.gem.rails-7.2.end-of-life.json"
---

# Rails 7.2 is end-of-life

**End of life** as of 2026-08-09. Replacement: Rails 8.1.x. Source: [Ruby on Rails maintenance policy](https://rubyonrails.org/maintenance).

Check a version:

```bash
offing check pkg:gem/rails
```

The Rails maintenance policy no longer lists Rails 7.2.x as supported. The Rails end-of-support announcement set its security support deadline to 2026-08-09.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `ruby` |
| Component | `pkg:gem/rails` |
| Affected versions | `vers:gem/>=7.2.0\|<8.0.0` |
| Date from the source | 2026-08-09 |
| Replacement | Rails 8.1.x |
| Evidence last seen | 2026-10-23 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-02-26 (90 days after the last review) |
| Rule ID | `ruby.gem.rails-7.2.end-of-life` |

## Sources

- [Ruby on Rails maintenance policy](https://rubyonrails.org/maintenance) (accessed 2026-11-28)
- [Rails releases and end-of-support announcement](https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement) (accessed 2026-11-28)
- [Upgrading Ruby on Rails](https://guides.rubyonrails.org/upgrading_ruby_on_rails.html) (accessed 2026-11-28)

## Migration

**Constraints**

- Preserve application behavior and public interfaces while applying the official Rails 8.0 and 8.1 upgrade sections in order.
- Upgrade Ruby separately and first when necessary; Rails 8.0 and 8.1 require Ruby 3.2 or newer.
- Keep the Gemfile requirement and every Gemfile.lock on the same supported Rails release series.

**Steps**

1. **Upgrade Rails 7.2 to Rails 8.0, then 8.1.** Set Rails to the latest 8.0 patch and run `bundle update rails`; after the application passes its checks, repeat for Rails 8.1.x.
2. **Apply the Rails 8.0 and 8.1 upgrade sections.** Follow the official 7.2-to-8.0 and 8.0-to-8.1 sections, resolve each listed behavior change, and run the application tests between the two upgrades.
3. **Review the new framework defaults.** Run `bin/rails app:update`, review every generated change, enable the new framework defaults gradually, and update `config.load_defaults` only after the application is ready.

**Verification**

- `bundle check`: Confirm the updated Rails dependency set is installed and consistent.
- `bin/rails test`: Run the Rails test suite after each upgrade step.
- `bin/rails runner 'puts Rails.version'`: Confirm the application boots on the intended Rails release.

## Detected by

The `ruby` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Rails 8.0 bug-fix support ended](ruby.gem.rails-8.0.end-of-active-support.html)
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

This page is generated from [`registry/ruby.json`](https://github.com/velella-sh/offing/blob/main/registry/ruby.json), rule `ruby.gem.rails-7.2.end-of-life`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ruby.gem.rails-7.2.end-of-life.html",
      "url": "https://velella.sh/offing/rules/ruby.gem.rails-7.2.end-of-life.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ruby.gem.rails-7.2.end-of-life.html",
      "headline": "Rails 7.2 is end-of-life — dates, impact, migration",
      "description": "The Rails maintenance policy no longer lists Rails 7.2.x as supported. The Rails end-of-support announcement set its security support deadline to 2026-08-09.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-life",
        "ruby",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Rails 7.2 is end-of-life",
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
          "name": "Rails releases and end-of-support announcement",
          "url": "https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement"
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
      "@id": "https://velella.sh/offing/rules/ruby.gem.rails-7.2.end-of-life.html#faq",
      "url": "https://velella.sh/offing/rules/ruby.gem.rails-7.2.end-of-life.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:gem/rails?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-08-09. Affected versions: vers:gem/>=7.2.0|\u003c8.0.0. Source: Ruby on Rails maintenance policy (https://rubyonrails.org/maintenance)."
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
