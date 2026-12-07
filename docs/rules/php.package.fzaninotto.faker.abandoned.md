---
title: "fzaninotto/faker is abandoned — dates, impact, migration"
description: "Packagist marks fzaninotto/faker as abandoned and no longer maintained."
layout: doc
permalink: "/rules/php.package.fzaninotto.faker.abandoned.html"
canonical_url: "https://velella.sh/offing/rules/php.package.fzaninotto.faker.abandoned.html"
image: "/assets/og/php.package.fzaninotto.faker.abandoned.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/php.package.fzaninotto.faker.abandoned.json"
---

# fzaninotto/faker is abandoned

**Deprecated.** The source gives no day. Source: [fzaninotto/faker on Packagist](https://packagist.org/packages/fzaninotto/faker).

Check a version:

```bash
offing check pkg:composer/fzaninotto/faker
```

Packagist marks fzaninotto/faker as abandoned and no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `php` |
| Component | `pkg:composer/fzaninotto/faker` |
| Affected versions | `vers:composer/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-03-05 (90 days after the last review) |
| Rule ID | `php.package.fzaninotto.faker.abandoned` |

## Sources

- [fzaninotto/faker on Packagist](https://packagist.org/packages/fzaninotto/faker) (accessed 2026-12-05)
- [fzaninotto/faker Composer metadata](https://repo.packagist.org/p2/fzaninotto/faker.json) (accessed 2026-12-05)
- [Faker publisher's archive notice](https://github.com/fzaninotto/Faker#readme) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep composer.json and composer.lock consistent after removing fzaninotto/faker, and check that no other package still requires it.
- Preserve existing behavior while replacing the abandoned package; review its public API usage before choosing a replacement.

**Steps**

1. **Replace the abandoned package.** Remove fzaninotto/faker from composer.json and replace it with a maintained alternative that fits how the project uses it, then run `composer update`.

**Verification**

- `composer validate && composer install`: Confirm the Composer project is valid and installs without the abandoned package.
- `composer validate && vendor/bin/phpunit`: Validate the Composer project and run the PHPUnit suite after the replacement.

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

This page is generated from [`registry/php.json`](https://github.com/velella-sh/offing/blob/main/registry/php.json), rule `php.package.fzaninotto.faker.abandoned`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/php.package.fzaninotto.faker.abandoned.html",
      "url": "https://velella.sh/offing/rules/php.package.fzaninotto.faker.abandoned.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/php.package.fzaninotto.faker.abandoned.html",
      "headline": "fzaninotto/faker is abandoned — dates, impact, migration",
      "description": "Packagist marks fzaninotto/faker as abandoned and no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "php",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "fzaninotto/faker is abandoned",
        "identifier": "pkg:composer/fzaninotto/faker"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "fzaninotto/faker on Packagist",
          "url": "https://packagist.org/packages/fzaninotto/faker"
        },
        {
          "@type": "CreativeWork",
          "name": "fzaninotto/faker Composer metadata",
          "url": "https://repo.packagist.org/p2/fzaninotto/faker.json"
        },
        {
          "@type": "CreativeWork",
          "name": "Faker publisher's archive notice",
          "url": "https://github.com/fzaninotto/Faker#readme"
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
      "@id": "https://velella.sh/offing/rules/php.package.fzaninotto.faker.abandoned.html#faq",
      "url": "https://velella.sh/offing/rules/php.package.fzaninotto.faker.abandoned.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:composer/fzaninotto/faker?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:composer/*. Source: fzaninotto/faker on Packagist (https://packagist.org/packages/fzaninotto/faker)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:composer/fzaninotto/faker?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:composer/fzaninotto/faker."
          }
        }
      ]
    }
  ]
}
</script>
