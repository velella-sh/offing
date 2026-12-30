# PHP

The `php` detector reports PHP release lines that no longer receive fixes and Composer packages that are abandoned, as declared in `.php-version`, `.tool-versions`, `composer.json`, and `composer.lock`. It is **supported**: it is scored on the [public corpus](../VALIDATION.md) and held to the corpus precision and recall floors. The full reference, including every supported declaration, is [PHP detector](../compatibility/php.md).

## What it reads

| File | Declaration |
| --- | --- |
| `.php-version`, `.tool-versions` | A pinned PHP version (`7.4.33`, `php-7.4`) |
| `composer.json` | `require.php`, `config.platform.php`, and direct `require` / `require-dev` packages |
| `composer.lock` | `platform.php` and each resolved package |
| `*.info.yml`, `*.info` | A Drupal extension's `core_version_requirement`, `core: 8.x`, or `core = 7.x` |
| A plugin's main `.php` file, `readme.txt` | The WordPress `Requires PHP` and `Tested up to` headers |
| `wp-includes/version.php` | The WordPress core version |

## What it judges

- A pinned runtime on an end-of-life line (PHP 7.0 through 8.1), at the line that pins it.
- A `require.php` or `config.platform.php` constraint that can resolve **only** to end-of-life releases, such as `^7.3`, `~7.2`, `7.4.*`, `>=7.0 <7.3`, or `^5.4 || ^7`. It is reported against the newest line the constraint allows. The release lines compared are 7.0 through 8.5.
- A direct or resolved Composer package a reviewed rule marks abandoned (`swiftmailer/swiftmailer`, `doctrine/cache`, `fzaninotto/faker`, `sensiolabs/security-checker`, `zendframework/zend-stdlib`).
- A `drupal/core` or `drupal/core-recommended` constraint in `composer.json`, or an extension's core requirement, that allows only end-of-life majors (`^9`, `^8 || ^9`, `7.x`).
- A WordPress core version, or a `Tested up to` version, on a line WordPress no longer supports.
- A WordPress `Requires PHP` on an ended PHP line. It is the oldest PHP the plugin accepts, not the one that runs, so it is reported as low severity.
- A `magento/product-community-edition` or `product-enterprise-edition` version that allows only ended Magento releases.

## What it does not judge

- A constraint that also allows a supported or unlisted release (`>=7.4`, `^7.4 || ^8.2`, `*`), because the project can run on a supported PHP. Offing reports a floor only when no allowed release is supported.
- A `.php` file is read for WordPress headers only at the repository root, beside a `readme.txt`, or in `wp-content/plugins` or `mu-plugins`.
- The `php` key of a Drupal `*.info.yml`, which is a minimum version, and `*.info` or `*.info.yml` files under a `core/` or `contrib/` directory, which are downloaded code.
- PHP 5.x and earlier: there is no rule for those lines, so a pin or a constraint that allows only them produces nothing.
- `dev-` branches, `as` aliases, extensions (`ext-*`), and dynamic values.
- Packages without a reviewed rule, vulnerability advisories, and licenses.

## Evidence

The PHP corpus holds 108 repositories: 73 selected blind (68%), 70 expected PHP findings in 34 repositories, and 53 repositories with no expected finding of any detector. The selection rules and counts are in [Validation: PHP corpus](../validation/ecosystems.md#php-corpus).
