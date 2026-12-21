---
title: "Ruby 1.9.3 is end-of-life — dates, impact, migration"
description: "The Ruby maintenance branches page marks Ruby 1.9.3 as eol: normal maintenance ended on 2014-02-24 and the branch reached end-of-life on 2015-02-23."
layout: doc
permalink: "/rules/ruby.runtime.eol-1.9.3.html"
canonical_url: "https://velella.sh/offing/rules/ruby.runtime.eol-1.9.3.html"
image: "/assets/og/ruby.runtime.eol-1.9.3.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/ruby.runtime.eol-1.9.3.json"
---

# Ruby 1.9.3 is end-of-life

**End of life** as of 2015-02-23. Replacement: Ruby 3.4 or later. Source: [Ruby maintenance branches](https://www.ruby-lang.org/en/downloads/branches/).

Check a version:

```bash
offing check pkg:github/ruby/ruby
```

The Ruby maintenance branches page marks Ruby 1.9.3 as eol: normal maintenance ended on 2014-02-24 and the branch reached end-of-life on 2015-02-23.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `ruby` |
| Component | `pkg:github/ruby/ruby` |
| Affected versions | `vers:gem/>=1.9.3\|<2.0.0` |
| Date from the source | 2015-02-23 |
| Replacement | Ruby 3.4 or later |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `ruby.runtime.eol-1.9.3` |

## Sources

- [Ruby maintenance branches](https://www.ruby-lang.org/en/downloads/branches/) (accessed 2026-12-05)
- [Ruby core notice for Ruby 1.9.3 end of support](https://www.ruby-lang.org/en/news/2015/02/23/support-for-ruby-1-9-3-has-ended/) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep .ruby-version, .tool-versions, the Gemfile ruby directive, Gemfile.lock RUBY VERSION, gemspec required_ruby_version, CI matrices, and container images on one supported Ruby branch.
- Confirm gems with native extensions build on the target Ruby and reinstall bundled gems.

**Steps**

1. **Raise the Ruby version.** Change the reported declaration from Ruby 1.9.3 to a supported release (see the replacement), using the project's existing version manager.
2. **Align other Ruby version surfaces.** Update CI setup-ruby versions, Dockerfile `ruby:` images, the Gemfile ruby directive, Gemfile.lock, and gemspec required_ruby_version so they agree.

**Verification**

- `ruby --version`: Confirm the active runtime is the intended release.
- `bundle install`: Re-resolve and install gems on the new Ruby.
- `bundle exec rake test`: Run the test suite on the new Ruby.

## Detected by

The `ruby` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Ruby 2.0.0 is end-of-life](ruby.runtime.eol-2.0.0.html)
- [Ruby 2.1 is end-of-life](ruby.runtime.eol-2.1.html)
- [Ruby 2.2 is end-of-life](ruby.runtime.eol-2.2.html)
- [Ruby 2.3 is end-of-life](ruby.runtime.eol-2.3.html)
- [Ruby 2.4 is end-of-life](ruby.runtime.eol-2.4.html)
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

This page is generated from [`registry/ruby.json`](https://github.com/velella-sh/offing/blob/main/registry/ruby.json), rule `ruby.runtime.eol-1.9.3`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ruby.runtime.eol-1.9.3.html",
      "url": "https://velella.sh/offing/rules/ruby.runtime.eol-1.9.3.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ruby.runtime.eol-1.9.3.html",
      "headline": "Ruby 1.9.3 is end-of-life — dates, impact, migration",
      "description": "The Ruby maintenance branches page marks Ruby 1.9.3 as eol: normal maintenance ended on 2014-02-24 and the branch reached end-of-life on 2015-02-23.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "ruby",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Ruby 1.9.3 is end-of-life",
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
          "name": "Ruby core notice for Ruby 1.9.3 end of support",
          "url": "https://www.ruby-lang.org/en/news/2015/02/23/support-for-ruby-1-9-3-has-ended/"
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
      "@id": "https://velella.sh/offing/rules/ruby.runtime.eol-1.9.3.html#faq",
      "url": "https://velella.sh/offing/rules/ruby.runtime.eol-1.9.3.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/ruby/ruby?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2015-02-23. Affected versions: vers:gem/>=1.9.3|\u003c2.0.0. Source: Ruby maintenance branches (https://www.ruby-lang.org/en/downloads/branches/)."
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
