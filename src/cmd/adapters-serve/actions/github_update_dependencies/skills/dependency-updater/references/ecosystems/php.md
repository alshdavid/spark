# PHP

PHP details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:** `composer.json`.
- **Lockfiles:** `composer.lock`.
- **Toolchain pins:**
  - `config.platform.php` in `composer.json` (keep it in sync with the minimum if it already matched it);
  - CI: `shivammathur/setup-php` `php-version:`;
  - Docker: `FROM php:<ver>`.
- **Minimum version:** `require.php` in `composer.json`.
- **Latest:** `curl -s https://endoflife.date/api/php.json | jq -r '.[0].latest'`.
- **Outdated:** `composer outdated --direct`.
- **Edit manifests:** `composer require <pkg>:^<ver>` for major bumps; `composer bump` raises declared minimums to the installed versions after an update.
- **Snapshot:** `composer show --direct > /tmp/deps-before-php.txt`.
- **Refresh lockfile:** `composer update`. It prints `Upgrading <pkg> (X => Y)` for each change, so its output is the record.
- **Reverse deps:** `composer why <pkg>`.
- **Audit:**
  - Run `composer audit`.
  - Do not add entries to `config.audit.ignore`.
- **Locked install in CI:** `composer validate --strict` and `composer install` warn or fail when the lockfile is out of date.
- **Changelogs:** `vendor/<vendor>/<pkg>/CHANGELOG.md` or `UPGRADE.md`.
