---
title: "Ruby 2.4 is end-of-life — dates, impact, migration"
description: "The Ruby maintenance branches page marks Ruby 2.4 as eol: normal maintenance ended on 2019-04-01 and the branch reached end-of-life on 2020-03-31."
layout: doc
permalink: "/rules/ruby.runtime.eol-2.4.html"
canonical_url: "https://velella.sh/offing/rules/ruby.runtime.eol-2.4.html"
image: "/assets/og/ruby.runtime.eol-2.4.svg"
review_date: "2026-12-12"
last_modified_at: "2026-12-12"
json_twin: "/rules/ruby.runtime.eol-2.4.json"
---

# Ruby 2.4 is end-of-life

**End of life** as of 2020-03-31. Replacement: Ruby 3.4 or later. Source: [Ruby maintenance branches](https://www.ruby-lang.org/en/downloads/branches/).

Check a version:

```bash
offing check pkg:github/ruby/ruby
```

The Ruby maintenance branches page marks Ruby 2.4 as eol: normal maintenance ended on 2019-04-01 and the branch reached end-of-life on 2020-03-31.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `ruby` |
| Component | `pkg:github/ruby/ruby` |
| Affected versions | `vers:gem/>=2.4.0\|<2.5.0` |
| Date from the source | 2020-03-31 |
| Replacement | Ruby 3.4 or later |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-12 by ebb-gates@16 |
| Review due | 2027-03-12 (90 days after the last review) |
| Rule ID | `ruby.runtime.eol-2.4` |

## Sources

- [Ruby maintenance branches](https://www.ruby-lang.org/en/downloads/branches/) (accessed 2026-12-12)
- [Ruby core notice for Ruby 2.4 end of support](https://raw.githubusercontent.com/ruby/www.ruby-lang.org/master/en/news/_posts/2020-04-05-support-of-ruby-2-4-has-ended.md) (accessed 2026-12-12)

## Migration

**Constraints**

- Keep .ruby-version, .tool-versions, the Gemfile ruby directive, Gemfile.lock RUBY VERSION, gemspec required_ruby_version, CI matrices, and container images on one supported Ruby branch.
- Confirm gems with native extensions build on the target Ruby and reinstall bundled gems.

**Steps**

1. **Raise the Ruby version.** Change the reported declaration from Ruby 2.4 to a supported release (see the replacement), using the project's existing version manager.
2. **Align other Ruby version surfaces.** Update CI setup-ruby versions, Dockerfile `ruby:` images, the Gemfile ruby directive, Gemfile.lock, and gemspec required_ruby_version so they agree.

**Verification**

- `ruby --version`: Confirm the active runtime is the intended release.
- `bundle install`: Re-resolve and install gems on the new Ruby.
- `bundle exec rake test`: Run the test suite on the new Ruby.

## Detected by

The `ruby` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Ruby 1.9.3 is end-of-life](ruby.runtime.eol-1.9.3.html)
- [Ruby 2.0.0 is end-of-life](ruby.runtime.eol-2.0.0.html)
- [Ruby 2.1 is end-of-life](ruby.runtime.eol-2.1.html)
- [Ruby 2.2 is end-of-life](ruby.runtime.eol-2.2.html)
- [Ruby 2.3 is end-of-life](ruby.runtime.eol-2.3.html)
- [Ruby 2.5 is end-of-life](ruby.runtime.eol-2.5.html)
- [Ruby 2.6 is end-of-life](ruby.runtime.eol-2.6.html)
- [Ruby 2.7 is end-of-life](ruby.runtime.eol-2.7.html)
- [Ruby 3.0 is end-of-life](ruby.runtime.eol-3.0.html)
- [Ruby 3.1 is end-of-life](ruby.runtime.eol-3.1.html)
- [Ruby 3.2 is end-of-life](ruby.runtime.eol-3.2.html)
- [Ruby 3.3 reaches end-of-life on 2027-03-31](ruby.runtime.eol-3.3.html)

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

This page is generated from [`registry/ruby.json`](https://github.com/velella-sh/offing/blob/main/registry/ruby.json), rule `ruby.runtime.eol-2.4`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ruby.runtime.eol-2.4.html",
      "url": "https://velella.sh/offing/rules/ruby.runtime.eol-2.4.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ruby.runtime.eol-2.4.html",
      "headline": "Ruby 2.4 is end-of-life — dates, impact, migration",
      "description": "The Ruby maintenance branches page marks Ruby 2.4 as eol: normal maintenance ended on 2019-04-01 and the branch reached end-of-life on 2020-03-31.",
      "inLanguage": "en",
      "dateModified": "2026-12-12",
      "keywords": [
        "end-of-life",
        "ruby",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Ruby 2.4 is end-of-life",
        "identifier": "pkg:github/ruby/ruby"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Ruby maintenance branches",
          "url": "https://www.ruby-lang.org/en/downloads/branches/"
        },
        {
          "@type": "CreativeWork",
          "name": "Ruby core notice for Ruby 2.4 end of support",
          "url": "https://raw.githubusercontent.com/ruby/www.ruby-lang.org/master/en/news/_posts/2020-04-05-support-of-ruby-2-4-has-ended.md"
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
      "@id": "https://velella.sh/offing/rules/ruby.runtime.eol-2.4.html#faq",
      "url": "https://velella.sh/offing/rules/ruby.runtime.eol-2.4.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/ruby/ruby?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2020-03-31. Affected versions: vers:gem/>=2.4.0|\u003c2.5.0. Source: Ruby maintenance branches (https://www.ruby-lang.org/en/downloads/branches/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/ruby/ruby?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Ruby 3.4 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/ruby/ruby?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/ruby/ruby."
          }
        }
      ]
    }
  ]
}
</script>
