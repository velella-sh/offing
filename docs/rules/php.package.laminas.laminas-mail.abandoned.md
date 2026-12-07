---
title: "laminas/laminas-mail is abandoned — dates, impact, migration"
description: "Packagist marks laminas/laminas-mail as abandoned and no longer maintained, and the author suggests using symfony/mailer instead."
layout: doc
permalink: "/rules/php.package.laminas.laminas-mail.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.laminas.laminas-mail.abandoned.html"
image: "/assets/og/php.package.laminas.laminas-mail.abandoned.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/php.package.laminas.laminas-mail.abandoned.json"
---

# laminas/laminas-mail is abandoned

**Deprecated.** The source gives no day. Replacement: symfony/mailer. Source: [laminas/laminas-mail on Packagist](https://packagist.org/packages/laminas/laminas-mail).

Check a version:

```bash
offing check pkg:composer/laminas/laminas-mail
```

Packagist marks laminas/laminas-mail as abandoned and no longer maintained, and the author suggests using symfony/mailer instead.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/laminas/laminas-mail` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Replacement | symfony/mailer |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `php-2` importer |
| Review due | 2027-03-06 (90 days after the last review) |
| Rule ID | `php.package.laminas.laminas-mail.abandoned` |

## Sources

- [laminas/laminas-mail on Packagist](https://packagist.org/packages/laminas/laminas-mail) (accessed 2026-12-06)
- [laminas/laminas-mail Composer metadata](https://repo.packagist.org/p2/laminas/laminas-mail.json) (accessed 2026-12-06)

## Detected by

The `php` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [24slides/laravel-saml2 is abandoned](php.package.24slides.laravel-saml2.abandoned.html)
- [acquia/memcache-settings is abandoned](php.package.acquia.memcache-settings.abandoned.html)
- [alleyinteractive/wp-command-palette is abandoned](php.package.alleyinteractive.wp-command-palette.abandoned.html)
- [apache/log4php is abandoned](php.package.apache.log4php.abandoned.html)
- [appwrite/php-clamav is abandoned](php.package.appwrite.php-clamav.abandoned.html)
- [aptoma/twig-markdown is abandoned](php.package.aptoma.twig-markdown.abandoned.html)
- [authy/php is abandoned](php.package.authy.php.abandoned.html)
- [automattic/wp-feature-api is abandoned](php.package.automattic.wp-feature-api.abandoned.html)


## Data

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.laminas.laminas-mail.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.laminas.laminas-mail.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.laminas.laminas-mail.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.laminas.laminas-mail.abandoned.html",
      "headline": "laminas/laminas-mail is abandoned — dates, impact, migration",
      "description": "Packagist marks laminas/laminas-mail as abandoned and no longer maintained, and the author suggests using symfony/mailer instead.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "laminas/laminas-mail is abandoned",
        "identifier": "pkg:composer/laminas/laminas-mail"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "laminas/laminas-mail on Packagist",
          "url": "https://packagist.org/packages/laminas/laminas-mail"
        },
        {
          "@type": "CreativeWork",
          "name": "laminas/laminas-mail Composer metadata",
          "url": "https://repo.packagist.org/p2/laminas/laminas-mail.json"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/php.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/php.package.laminas.laminas-mail.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.laminas.laminas-mail.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/laminas/laminas-mail?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: laminas/laminas-mail on Packagist (https://packagist.org/packages/laminas/laminas-mail)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:composer/laminas/laminas-mail?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "symfony/mailer"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/laminas/laminas-mail?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/laminas/laminas-mail."
          }
        }
      ]
    }
  ]
}
</script>
