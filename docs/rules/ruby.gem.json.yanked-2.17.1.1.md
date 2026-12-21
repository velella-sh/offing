---
title: "json 2.17.1.1 is yanked — dates, impact, migration"
description: "RubyGems lists json 2.17.1.1 as yanked: the version is not available for download or for other gems that depended on it. The version page also flags two known security vulnerabilities."
layout: doc
permalink: "/rules/ruby.gem.json.yanked-2.17.1.1.html"
canonical_url: "https://velella.sh/offing/rules/ruby.gem.json.yanked-2.17.1.1.html"
image: "/assets/og/ruby.gem.json.yanked-2.17.1.1.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/ruby.gem.json.yanked-2.17.1.1.json"
---

# json 2.17.1.1 is yanked

**Removed.** The source gives no day. Replacement: A published json release that is not yanked. Source: [RubyGems: json 2.17.1.1 is yanked](https://rubygems.org/gems/json/versions/2.17.1.1).

Check a version:

```bash
offing check pkg:gem/json
```

RubyGems lists json 2.17.1.1 as yanked: the version is not available for download or for other gems that depended on it. The version page also flags two known security vulnerabilities.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `ruby` |
| Component | `pkg:gem/json` |
| Affected versions | `vers:gem/2.17.1.1` |
| Date from the source | The source gives no day |
| Replacement | A published json release that is not yanked |
| Evidence last seen | 2026-10-18 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `ruby.gem.json.yanked-2.17.1.1` |

## Sources

- [RubyGems: json 2.17.1.1 is yanked](https://rubygems.org/gems/json/versions/2.17.1.1) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep the Gemfile requirement, Gemfile.lock resolved version, and gemspec constraint on a published json release.
- Regenerate the lockfile after changing the requirement; do not keep a yanked version in the resolution.

**Steps**

1. **Move off the yanked version.** Change the Gemfile or gemspec constraint to a published json release and run `bundle update json` so Gemfile.lock resolves a version that is not yanked.
2. **Align the lockfile and gemspec.** Check every Gemfile.lock in the repository and the gemspec constraint so none resolves the yanked version.

**Verification**

- `bundle exec ruby -e 'require "json"; puts JSON::VERSION'`: Confirm the resolved json version.
- `bundle exec rake test`: Run the test suite with the replacement version.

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

This page is generated from [`registry/ruby.json`](https://github.com/velella-sh/offing/blob/main/registry/ruby.json), rule `ruby.gem.json.yanked-2.17.1.1`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ruby.gem.json.yanked-2.17.1.1.html",
      "url": "https://velella.sh/offing/rules/ruby.gem.json.yanked-2.17.1.1.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ruby.gem.json.yanked-2.17.1.1.html",
      "headline": "json 2.17.1.1 is yanked — dates, impact, migration",
      "description": "RubyGems lists json 2.17.1.1 as yanked: the version is not available for download or for other gems that depended on it. The version page also flags two known security vulnerabilities.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "ruby",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "json 2.17.1.1 is yanked",
        "identifier": "pkg:gem/json"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RubyGems: json 2.17.1.1 is yanked",
          "url": "https://rubygems.org/gems/json/versions/2.17.1.1"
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
      "@id": "https://velella.sh/offing/rules/ruby.gem.json.yanked-2.17.1.1.html#faq",
      "url": "https://velella.sh/offing/rules/ruby.gem.json.yanked-2.17.1.1.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:gem/json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed. The source gives no day. Affected versions: vers:gem/2.17.1.1. Source: RubyGems: json 2.17.1.1 is yanked (https://rubygems.org/gems/json/versions/2.17.1.1)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:gem/json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A published json release that is not yanked"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:gem/json?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:gem/json."
          }
        }
      ]
    }
  ]
}
</script>
