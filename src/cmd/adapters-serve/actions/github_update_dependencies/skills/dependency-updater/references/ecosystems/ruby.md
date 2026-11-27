# Ruby

Ruby details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:** `Gemfile`, `*.gemspec`.
- **Lockfiles:** `Gemfile.lock`.
- **Toolchain pins:**
  - `.ruby-version`, `.tool-versions`;
  - `ruby` in `Gemfile`;
  - CI: `ruby/setup-ruby` `ruby-version:`;
  - Docker: `FROM ruby:<ver>`;
  - the Bundler version recorded in the lockfile (update it with `bundle update --bundler`).
- **Minimum version:** `required_ruby_version` in the gemspec.
- **Latest:** `curl -s https://endoflife.date/api/ruby.json | jq -r '.[0].latest'`.
- **Outdated:** `bundle outdated --only-explicit`.
- **Edit manifests:** edit `Gemfile` / gemspec version constraints directly.
- **Snapshot:** `bundle list > /tmp/deps-before-ruby.txt`.
- **Refresh lockfile:** `bundle update` (and `bundle update --bundler`). Diff the snapshots for the record.
- **Reverse deps:** `bundle exec gem dependency -R <gem>`.
- **Audit:**
  - Install with `gem install bundler-audit`.
  - Run `bundle-audit check --update`.
  - Do not use `--ignore` or add entries to `.bundler-audit.yml`.
- **Locked install in CI:** `BUNDLE_FROZEN=true`, `bundle config set frozen true`, `BUNDLE_DEPLOYMENT`.
- **Changelogs:** `$(bundle info --path <gem>)/`.
