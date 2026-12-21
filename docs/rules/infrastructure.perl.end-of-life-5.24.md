---
title: "Perl 5.24 end of life — dates, impact, migration"
description: "The Perl core policy marks stable series older than 5.40 end-of-life without dating their retirement."
layout: doc
permalink: "/rules/infrastructure.perl.end-of-life-5.24.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.perl.end-of-life-5.24.html"
image: "/assets/og/infrastructure.perl.end-of-life-5.24.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.perl.end-of-life-5.24.json"
---

# Perl 5.24 end of life

**End of life.** The source gives no day. Source: [Perl 5.44 maintenance and support policy](https://raw.githubusercontent.com/Perl/perl5/v5.44.0/pod/perlpolicy.pod).

Check a version:

```bash
offing check pkg:generic/perl
```

The Perl core policy marks stable series older than 5.40 end-of-life without dating their retirement.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/perl` |
| Affected versions | `vers:semver/>=5.24.0\|<5.25.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@31, drafted by the `dev-tools` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.perl.end-of-life-5.24` |

## Sources

- [Perl 5.44 maintenance and support policy](https://raw.githubusercontent.com/Perl/perl5/v5.44.0/pod/perlpolicy.pod) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [Perl 5.10 end of life](infrastructure.perl.end-of-life-5.10.html)
- [Perl 5.12 end of life](infrastructure.perl.end-of-life-5.12.html)
- [Perl 5.14 end of life](infrastructure.perl.end-of-life-5.14.html)
- [Perl 5.16 end of life](infrastructure.perl.end-of-life-5.16.html)
- [Perl 5.18 end of life](infrastructure.perl.end-of-life-5.18.html)
- [Perl 5.20 end of life](infrastructure.perl.end-of-life-5.20.html)
- [Perl 5.22 end of life](infrastructure.perl.end-of-life-5.22.html)
- [Perl 5.26 end of life](infrastructure.perl.end-of-life-5.26.html)
- [Perl 5.28 end of life](infrastructure.perl.end-of-life-5.28.html)
- [Perl 5.30 end of life](infrastructure.perl.end-of-life-5.30.html)
- [Perl 5.32 end of life](infrastructure.perl.end-of-life-5.32.html)
- [Perl 5.34 end of life](infrastructure.perl.end-of-life-5.34.html)

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.perl.end-of-life-5.24`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.perl.end-of-life-5.24.html",
      "url": "https://velella.sh/offing/rules/infrastructure.perl.end-of-life-5.24.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.perl.end-of-life-5.24.html",
      "headline": "Perl 5.24 end of life — dates, impact, migration",
      "description": "The Perl core policy marks stable series older than 5.40 end-of-life without dating their retirement.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Perl 5.24 end of life",
        "identifier": "pkg:generic/perl"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Perl 5.44 maintenance and support policy",
          "url": "https://raw.githubusercontent.com/Perl/perl5/v5.44.0/pod/perlpolicy.pod"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/infrastructure.perl.end-of-life-5.24.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.perl.end-of-life-5.24.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/perl?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/>=5.24.0|\u003c5.25.0-0. Source: Perl 5.44 maintenance and support policy (https://raw.githubusercontent.com/Perl/perl5/v5.44.0/pod/perlpolicy.pod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/perl?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/perl."
          }
        }
      ]
    }
  ]
}
</script>
