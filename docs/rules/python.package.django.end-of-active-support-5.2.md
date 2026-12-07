---
title: "Django 5.2 LTS mainstream support ended — dates, impact, migration"
description: "Mainstream support for Django 5.2 LTS ended on December 3, 2025. Extended support still covers security fixes and data-loss bugs through April 2028."
layout: doc
permalink: "/rules/python.package.django.end-of-active-support-5.2.html"
canonical_url: "https://velella.sh/offing/rules/python.package.django.end-of-active-support-5.2.html"
image: "/assets/og/python.package.django.end-of-active-support-5.2.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/python.package.django.end-of-active-support-5.2.json"
---

# Django 5.2 LTS mainstream support ended

**End of active support** as of 2025-12-03. Replacement: Django 6.1 or a newer supported release. Source: [Django supported versions](https://www.djangoproject.com/download/#supported-versions).

Check a version:

```bash
offing check pkg:pypi/django
```

Mainstream support for Django 5.2 LTS ended on December 3, 2025. Extended support still covers security fixes and data-loss bugs through April 2028.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/django` |
| Affected versions | `vers:pypi/>=5.2\|<5.3.dev0` |
| Date from the source | 2025-12-03 |
| Replacement | Django 6.1 or a newer supported release |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by codex-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `python.package.django.end-of-active-support-5.2` |

## Sources

- [Django supported versions](https://www.djangoproject.com/download/#supported-versions) (accessed 2026-12-06)
- [Django 6.0 released](https://www.djangoproject.com/weblog/2025/dec/03/django-60-released/) (accessed 2026-12-06)

## Detected by

The `python` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Django 1.10 is end-of-life](python.package.django-1.10.eol.html)
- [Django 1.11 LTS is end-of-life](python.package.django-1.11.eol.html)
- [Django 1.3 is end-of-life](python.package.django-1.3.eol.html)
- [Django 1.4 LTS is end-of-life](python.package.django-1.4.eol.html)
- [Django 1.5 is end-of-life](python.package.django-1.5.eol.html)
- [Django 1.6 is end-of-life](python.package.django-1.6.eol.html)
- [Django 1.7 is end-of-life](python.package.django-1.7.eol.html)
- [Django 1.8 LTS is end-of-life](python.package.django-1.8.eol.html)
- [Django 1.9 is end-of-life](python.package.django-1.9.eol.html)
- [Django 2.0 is end-of-life](python.package.django-2.0.eol.html)
- [Django 2.1 is end-of-life](python.package.django-2.1.eol.html)
- [Django 2.2 LTS is end-of-life](python.package.django-2.2.eol.html)

### Same ecosystem

- [The aifc module was removed in Python 3.13](python.module.aifc.removed.html)
- [The asynchat module was removed in Python 3.12](python.module.asynchat.removed.html)
- [The asyncore module was removed in Python 3.12](python.module.asyncore.removed.html)
- [The audioop module was removed in Python 3.13](python.module.audioop.removed.html)
- [The cgi module was removed in Python 3.13](python.module.cgi.removed.html)
- [The cgitb module was removed in Python 3.13](python.module.cgitb.removed.html)
- [The chunk module was removed in Python 3.13](python.module.chunk.removed.html)
- [The crypt module was removed in Python 3.13](python.module.crypt.removed.html)


## Data

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.django.end-of-active-support-5.2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.django.end-of-active-support-5.2.html",
      "url": "https://velella.sh/offing/rules/python.package.django.end-of-active-support-5.2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.django.end-of-active-support-5.2.html",
      "headline": "Django 5.2 LTS mainstream support ended — dates, impact, migration",
      "description": "Mainstream support for Django 5.2 LTS ended on December 3, 2025. Extended support still covers security fixes and data-loss bugs through April 2028.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-active-support",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Django 5.2 LTS mainstream support ended",
        "identifier": "pkg:pypi/django"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Django supported versions",
          "url": "https://www.djangoproject.com/download/#supported-versions"
        },
        {
          "@type": "CreativeWork",
          "name": "Django 6.0 released",
          "url": "https://www.djangoproject.com/weblog/2025/dec/03/django-60-released/"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/python.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/python.package.django.end-of-active-support-5.2.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.django.end-of-active-support-5.2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/django?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2025-12-03. Affected versions: vers:pypi/>=5.2|\u003c5.3.dev0. Source: Django supported versions (https://www.djangoproject.com/download/#supported-versions)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/django?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Django 6.1 or a newer supported release"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/django?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/django."
          }
        }
      ]
    }
  ]
}
</script>
