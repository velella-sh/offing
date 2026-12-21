---
title: "Is Rails end of life? — versions, dates, sources"
description: "Some Rails releases are end of life. Rails 8.0 security support ended as of 2026-11-07. This page lists 6 reviewed lifecycle rules for pkg:gem/rails, with the status, date, and source for each."
permalink: "/eol/rails.html"
canonical_url: "https://velella.sh/offing/eol/rails.html"
---

# Is Rails end of life?

**Some Rails releases are end of life.** Rails 8.0 security support ended as of 2026-11-07. This page lists 6 reviewed lifecycle rules for `pkg:gem/rails`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:gem/rails
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Rails 8.0 security support ended](../rules/ruby.gem.rails-8.0.scheduled-end-of-life.html) | End of life | 2026-11-07 | `vers:gem/>=8.0.0\|<8.1.0` | [Ruby on Rails maintenance policy](https://rubyonrails.org/maintenance), [Rails Versions 8.0.5.2 and 8.1.4.1 have been released!](https://rubyonrails.org/2026/11/4/Rails-8.0.5.2-and-8.1.4.1-have-been-released), [Upgrading Ruby on Rails](https://guides.rubyonrails.org/upgrading_ruby_on_rails.html) |
| [Rails 7.2 is end-of-life](../rules/ruby.gem.rails-7.2.end-of-life.html) | End of life | 2026-08-09 | `vers:gem/>=7.2.0\|<8.0.0` | [Ruby on Rails maintenance policy](https://rubyonrails.org/maintenance), [Rails releases and end-of-support announcement](https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement), [Upgrading Ruby on Rails](https://guides.rubyonrails.org/upgrading_ruby_on_rails.html) |
| [rails 6.0 upstream security support ended](../rules/ruby.framework.rails.rails.6.0.support.html) | End of support | The source gives no day | `vers:gem/>=6.0.0\|<6.1.0.a` | [Rails maintenance policy when 7.1 development started](https://raw.githubusercontent.com/rails/rails/83d85b22074f1986077791234f737e0e4faba03b/guides/source/maintenance_policy.md), [Rails maintenance policy before 7.1 development](https://raw.githubusercontent.com/rails/rails/1b455e2e9d6937d4107e19cb32e2f98aa08886b9/guides/source/maintenance_policy.md), [Rails 6.0.0 gem specification](https://raw.githubusercontent.com/rails/rails/v6.0.0/rails.gemspec) |
| [Rails 8.1 bug-fix support ended](../rules/ruby.gem.rails-8.1.end-of-active-support.html) | End of active support | 2026-10-10 | `vers:gem/>=8.1.0\|<8.2.0` | [New Rails Releases and End of Support Announcement](https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement), [Rails maintenance policy](https://rubyonrails.org/maintenance) |
| [Rails 8.0 bug-fix support ended](../rules/ruby.gem.rails-8.0.end-of-active-support.html) | End of active support | 2026-05-07 | `vers:gem/>=8.0.0\|<8.1.0` | [New Rails Releases and End of Support Announcement](https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement), [Rails maintenance policy](https://rubyonrails.org/maintenance) |
| [Rails 8.1 security support ends](../rules/ruby.gem.rails-8.1.scheduled-end-of-life.html) | Scheduled end of life | 2027-10-10 | `vers:gem/>=8.1.0\|<8.2.0` | [New Rails Releases and End of Support Announcement](https://rubyonrails.org/2025/10/29/new-rails-releases-and-end-of-support-announcement), [Rails maintenance policy](https://rubyonrails.org/maintenance) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/rails.html#faq",
  "url": "https://velella.sh/offing/eol/rails.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Rails end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Rails releases are end of life. Rails 8.0 security support ended as of 2026-11-07. This page lists 6 reviewed lifecycle rules for pkg:gem/rails, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Rails?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:gem/rails."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Rails dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
