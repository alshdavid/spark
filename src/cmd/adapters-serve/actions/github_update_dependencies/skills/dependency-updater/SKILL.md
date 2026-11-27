---
name: dependency-maintenance
description: >-
  Routine repository maintenance: update every language toolchain (Rust,
  Node.js, Python, Go, Ruby, Java/Kotlin, .NET, PHP and others) and every
  dependency to the latest release, fix code broken by API, type or lint
  changes, fix security advisories reported by the ecosystem's audit tool,
  verify formatting, lint, tests and audit, then open the
  "💾 Maintenance" pull request (or rebase and refresh the one
  already open), and wait for CI.
  Use this whenever an issue asks to update dependencies, bump the toolchain,
  run scheduled or routine maintenance, fix dependency vulnerabilities as part
  of maintenance, or refresh the maintenance PR, even if it only names a
  repository and says "run maintenance". Not for adding a new dependency,
  targeted bug fixes, or reviewing other pull requests.
---

# Dependency maintenance

Update the repository's language toolchain(s) and dependencies to their latest versions, fix any code broken by API, type or lint changes, and fix any security advisories reported by the ecosystem's audit tool. Make sure formatting, linting, tests and the audit pass. Then open a pull request with the result from the `sentinel/maintenance` branch. If a maintenance pull request from an earlier run is still open on that branch, rebase the branch onto `development` and update that pull request instead of opening a new one. If the branch exists but has no open pull request, delete it and start over. Make sure CI passes on that pull request. Do not merge it; it is left for human review. When you finish, whether the work succeeded or not, summarise the outcome (step 11).

## Inputs

- **Repository URL:** taken from the issue you were assigned. If the issue does not name a repository, go to step 11 and report **Blocked**.
- **Ecosystem reference:** the `references/` directory holds one file per ecosystem. Read one file per ecosystem you find in the repository, chosen by manifest. Do not read the files for ecosystems the repository doesn't use.

    | Manifest                                                 | File                                |
    | -------------------------------------------------------- | ----------------------------------- |
    | `Cargo.toml`                                             | `references/ecosystems/rust.md`     |
    | `package.json`                                           | `references/ecosystems/nodejs.md`   |
    | `pyproject.toml`, `requirements*`, `setup.py`, `Pipfile` | `references/ecosystems/python.md`   |
    | `go.mod`                                                 | `references/ecosystems/go.md`       |
    | `Gemfile`, `*.gemspec`                                   | `references/ecosystems/ruby.md`     |
    | `pom.xml`, `build.gradle`, `build.gradle.kts`            | `references/ecosystems/java.md`     |
    | `*.csproj`, `*.fsproj`                                   | `references/ecosystems/dotnet.md`   |
    | `composer.json`                                          | `references/ecosystems/php.md`      |

  - Each ecosystem file lists that ecosystem's manifests, lockfiles, toolchain pins and the commands for each step. The steps below call it "the ecosystem file".
  - For an ecosystem with no file, take the commands from CI and the project's wrappers (see Project commands), find the latest toolchain with the lookup in Toolchain versions, and use the fallback audit in Security audits.

## Rules

### Scope

- **Finding manifests.** Manifests may live anywhere in the repository, not only at the root (e.g. `services/api/go.mod`, `apps/web/package.json`). List them across the whole tree, excluding ignored directories, for example:

  ```bash
  git ls-files '*Cargo.toml' '*package.json' '*pyproject.toml' '*requirements*.txt' '*requirements*.in' \
    '*setup.py' '*setup.cfg' '*Pipfile' '*go.mod' '*go.work' '*Gemfile' '*.gemspec' '*pom.xml' \
    '*build.gradle' '*build.gradle.kts' '*.csproj' '*.fsproj' '*composer.json' \
    | grep -vE '(^|/)(vendor|node_modules|\.venv|third_party)/'
  ```

- **Projects.** A project is a directory whose dependencies are resolved by its own lockfile (or, without a lockfile, a manifest that no workspace includes), together with any workspace members it covers. A repository may contain several projects, in one ecosystem or in several (e.g. a Rust service, a Node frontend and a second, independent Node app). Apply every step to each project, and run its commands from its own directory.
- **Ecosystems.** Each project belongs to one ecosystem. Read that ecosystem's file once, however many projects use it. Projects in the same ecosystem may use different package managers (e.g. one app on npm and another on pnpm); tell which from the lockfile in each project's directory.
- **Workspaces.** A workspace (Cargo workspace, npm/pnpm/yarn workspaces, a Go `go.work`, a uv workspace) is one project: run its commands from the workspace root and update every member package. Members are not separate projects.
- **Per-project file names.** Where a step saves a file under `/tmp` per project, `<project>` stands for the ecosystem plus the project's directory with `/` replaced by `-`, or `root` for the repository root (e.g. `node-apps-web` for `apps/web`, `rust-root`), so that two projects in the same ecosystem don't overwrite each other's files.
- **Ignored directories.** Skip vendored and generated directories (`vendor/`, `node_modules/`, `.venv/`, `third_party/`, build output).

### The maintenance branch and PR

All maintenance work happens on a single branch with a fixed name: `sentinel/maintenance`. It never carries a date or a numeric suffix. Its PR is titled "🗿 Maintenance".

A maintenance PR from an earlier run may still be open, awaiting human review. There must never be a second one, because reviewers would then have two overlapping diffs to reconcile. Step 1 decides which of three cases applies:

- **Open PR on `sentinel/maintenance`:** you are **refreshing** it. Reuse the branch: rebase it onto `development`, apply the current round of updates on top, and force-push. Steps 3, 6, 9, 10 and 11 say what changes when refreshing.
- **Branch exists on the remote but has no open PR** (e.g. its PR was merged or closed, or an earlier run pushed but never opened one): the branch is stale. Delete it and start over as if it had never existed.
- **No branch:** create `sentinel/maintenance` from `development` and open a new PR in step 9.

### Toolchain versions

- **Where versions are pinned.** The toolchain (compiler, runtime or SDK, plus the package manager and build tool) may be pinned in several places. Check all of them so they stay consistent:
  - version files such as `rust-toolchain.toml`, `.nvmrc`, `.python-version`, `global.json`, and version-manager files (`.tool-versions`, `mise.toml`, `.mise.toml`) that can pin several toolchains at once;
  - manifest fields such as `packageManager` in `package.json` and the `toolchain` directive in `go.mod`;
  - build-tool wrappers (Gradle, Maven);
  - CI workflow files, including matrix entries;
  - `Dockerfile*`, `docker-compose*.yml` and `.devcontainer/` (`FROM <image>:<tag>` lines and `ARG <NAME>_VERSION=`);
  - any other script that names a version.

  Each ecosystem file lists the usual places for that ecosystem.
- **Minimum-supported-version declarations** are separate from the pinned toolchain: `rust-version`, `engines` in `package.json`, `requires-python`, the `go` directive, Java `release`, .NET `TargetFramework`, `require.php`. They are a promise to the project's users, so step 2 changes them only under specific conditions.
- **"Latest" toolchain** means the latest stable release. For runtimes that publish LTS lines (Node.js, Java, .NET), use the latest LTS release unless the project already tracks non-LTS releases.
- **Looking up the latest version.** Use the lookup in the ecosystem file. For a runtime it doesn't cover, use endoflife.date, which lists releases newest first: `curl -s https://endoflife.date/api/<product>.json | jq -r '.[0] | "\(.cycle) latest=\(.latest) lts=\(.lts)"'`, or `jq -r '[.[] | select(.lts != false)][0].latest'` for the newest LTS. Example products: `nodejs`, `python`, `go`, `ruby`, `php`, `eclipse-temurin`, `dotnet`.

### Lockfiles

Lockfiles are generated, and their contents do not matter for review. Reading one floods your context with thousands of lines that say nothing a package-manager command can't tell you more compactly.

- Change versions only in manifest files, let the package manager regenerate the lockfile, and commit whatever it produces.
- Do not open, read, search or diff a lockfile with any tool (`cat`, `grep`, `git diff`, `git diff --stat`, `git show` or anything else). Checking whether one exists by name (e.g. `git ls-files | grep -E 'lock|go.sum'`) is fine.
- Exclude lockfiles when reviewing your changes, e.g. `git diff -- . ':!*.lock' ':!*.lockb' ':!*.lockfile' ':!*package-lock.json' ':!*pnpm-lock.yaml' ':!*packages.lock.json' ':!*go.sum' ':!*go.work.sum'`. Every pattern needs a wildcard: a pathspec without one (`':!go.sum'`) matches only at the repository root, so a lockfile in a subdirectory would still show.
- Package-manager commands that read the lockfile themselves without printing it (build, install, dependency-tree and audit commands) are fine.
- To put a lockfile back to its original state, use `git checkout <default-branch> -- <lockfile>` with the lockfile's path from the repository root, which does not require reading it.

Each ecosystem file lists its lockfile names, and the Python file covers compiled `requirements*.txt` files.

### Project commands

Determine the project's own commands in step 1 and use them throughout. Prefer, in this order:

1. what CI runs (`.github/workflows/`), because that is what the PR will be judged by;
2. the project's wrappers (Makefile/justfile targets, `package.json` scripts, cargo aliases in `.cargo/config.toml`, tox/nox sessions);
3. the plain tools.

If the project defines a custom alias for a task (e.g. a formatting alias), use it instead of the plain tool. If the project has no linter or formatter configured, skip that check and say so in the PR rather than adding one.

| Purpose            | When                                       | Examples                                                                                     |
| ------------------ | ------------------------------------------ | -------------------------------------------------------------------------------------------- |
| Build / type-check | Validation gate for every change           | `cargo check --quiet --workspace`, `npx tsc --noEmit`, `go build ./...`, `mypy .`            |
| Format             | After the gate passes                      | `cargo fmt`, `npx prettier --write .`, `ruff format`, `gofmt -w .`                           |
| Lint               | After the gate passes; no warnings allowed | `cargo clippy --quiet --all-targets --workspace -- -D warnings`, `npx eslint . --max-warnings 0`, `ruff check` |
| Lint autofix       | When lint fails                            | `cargo clippy --fix --all-targets --workspace --allow-dirty`, `npx eslint . --fix`, `ruff check --fix` |
| Test               | After lint passes                          | `cargo test --quiet --workspace`, `npm test`, `pytest -q`, `go test ./...`                   |
| Audit              | Security check                             | Per ecosystem, see the ecosystem file                                                        |

For languages without a compile step, the gate is the project's type checker if it uses one; otherwise the test suite serves as the gate.

### Keeping output small

Every line you read stays in context for the rest of the task, and this task is long.

- Use quiet flags (`--quiet`, `-q`, `--silent`, `--no-progress`).
- Filter long output to the lines that matter.
- Read files in targeted ranges rather than whole.
- Skip exploratory listings you don't need (e.g. every remote branch).
- Save snapshots and update logs to files under `/tmp`, outside the repository, and read only diffs or filtered lines from them.

### Security audits

- **The audit tool.** Each ecosystem's audit tool checks the whole dependency graph against an advisory database. If it is not installed, install it as the ecosystem file describes.
- **Fallback audit.** For an ecosystem with no native audit tool (or no ecosystem file), use `osv-scanner`. Install it with `go install github.com/google/osv-scanner/v2/cmd/osv-scanner@latest` and run `osv-scanner scan source -r .`. It reads lockfiles itself without printing them, and exits non-zero when it finds vulnerabilities.
- **Failures vs warnings.** Reported vulnerabilities are failures. Informational notices (`unmaintained`, `unsound`, `yanked`, `deprecated`) are warnings.
- **Filtering.** Audit reports can be long, so filter them to advisory ID, package, installed version, patched versions and title. Each ecosystem file gives a filter for its tool.
- **When an audit can't run.** If an audit cannot run (e.g. it cannot fetch the advisory database), or no audit tool is available for an ecosystem, say so in the PR and the step 11 summary rather than silently skipping it.

### Let the build drive the work

Do not read changelogs, migration guides or package source up front; most upgrades need no code changes, and reading guides for them wastes context. Run the build/type-check gate (and, for dynamic languages, the tests) first, and open documentation only to resolve a specific error.

- Search the package's `CHANGELOG.md`, `MIGRATING.md` or `UPGRADING.md` in the local package cache (locations are in the ecosystem file) for the symbol named in the error with `grep -n`, and read only the matching section.
- If the package does not ship a changelog, open only the release notes for the version that introduced the change.
- Decide whether an upgrade is a large redesign from the error list (how many errors, across how many files and packages), not from reading the guide.

### Limits

- **CI timing.** CI can take up to an hour. Wait on it with the single bounded `gh pr checks --watch` call in step 10, with the shell tool's timeout set to cover it. Never use an unbounded wait or chains of `sleep`.
- **Never merge.** Do not merge the pull request, enable auto-merge, or bypass branch protection, even if your credentials allow it. The PR exists so a human can review it.
- **Branch deletion.** The only branch you may delete is `sentinel/maintenance`, and only when it has no open PR (step 1). Never delete any other branch.
- **Always summarise.** Every way this task can end (PR opened or refreshed, CI still failing, no updates needed, or an error you cannot resolve) finishes with step 11.

## Steps

1. **Get the code.**
   - Check out the repository with `multica repo checkout <repo-url>`.
   - Find the default branch with `gh repo view --json defaultBranchRef -q .defaultBranchRef.name` and work from it.
   - If the checkout fails, go to step 11 and report the error.
   - Check whether an open PR exists for the `sentinel/maintenance` branch:

     ```bash
     gh pr list --state open --head sentinel/maintenance --json number --jq '.[0].number // empty'
     ```

     If it prints a number, record it as the PR number: from here on you are **refreshing** that PR rather than opening a new one. Rebase the branch onto `development`:

     ```bash
     git fetch origin
     git checkout -B sentinel/maintenance origin/sentinel/maintenance
     git rebase origin/development
     ```

     - If the rebase stops on a lockfile conflict, do not open the file. Take `development`'s copy with `git checkout origin/development -- <lockfile> && git add <lockfile> && GIT_EDITOR=true git rebase --continue` (step 7 regenerates it anyway).
     - Resolve conflicts in manifests, toolchain pins or source files by hand. Where both sides bumped the same dependency or toolchain, keep the higher version.
     - If the conflicts are too extensive to resolve confidently, run `git rebase --abort` and start the branch over from `development` with `git checkout -B sentinel/maintenance origin/development`. Steps 2–8 redo the full update on it, and the push in step 9 replaces the PR's old contents.
     - Confirm the result with `git log --oneline origin/development..HEAD` before continuing.
     - Leave any review comments on the PR for a human; this task only refreshes the branch.
   - If no open PR exists, check whether the branch exists on the remote anyway:

     ```bash
     git ls-remote --exit-code --heads origin sentinel/maintenance >/dev/null && echo exists
     ```

     If it prints `exists`, the branch is stale (see Rules). Delete it on the remote and locally, then continue as if it had never existed:

     ```bash
     git push origin --delete sentinel/maintenance
     git branch -D sentinel/maintenance 2>/dev/null || true
     git fetch --prune origin
     ```

     Record that you deleted it, for the step 11 summary. If the deletion is refused (e.g. the branch is protected), go to step 11 and report **Blocked** with the error.
   - Find every project in the repository (see Scope): list the manifests across the whole tree, then group them into projects by lockfile and workspace. For each project, record its directory, its ecosystem, the package manager it uses (from which lockfile exists in its directory, by name), and its commands for build/type-check, format, lint, lint autofix, test and audit (see Rules). CI often runs different commands per directory, so match each project to the CI jobs that cover it. Read CI workflows and build scripts in targeted ranges. Then read the ecosystem file for each ecosystem you found, once per ecosystem (see Inputs).

2. **Update the toolchain(s).**
   - Find every place each toolchain is pinned, using the locations listed in the ecosystem file and in Rules (Toolchain versions). Use a targeted search that excludes vendored directories.
   - Find the latest stable (or LTS, see Rules) release with the lookup in the ecosystem file, or the endoflife.date lookup in Rules.
   - If the project pins a specific version, bump it to the latest in every place it appears, keeping them consistent.
     - Keep the pin's precision: a major-only pin (`node-version: 20`) stays major-only, and a full version stays a full version.
     - Keep image variants (`-alpine`, `-slim`) and settings that are not versions (`components`, `targets` and `profile` in `rust-toolchain.toml`, CI matrix structure) as they are.
   - Bump pinned package-manager and build-tool versions (`packageManager`, Poetry/uv versions in CI, the Gradle or Maven wrapper, Bundler) to their latest releases too.
   - If the project pins a dated nightly or pre-release, bump it to a recent one that has every component the project needs.
   - If the project uses an unpinned channel (e.g. `channel = "stable"`, `lts/*`, `latest`), there is nothing to bump; just make sure your local toolchain is current.
   - If the newest toolchain cannot be used because dependencies don't support it yet (e.g. no build of a native package for the new Python version), use the newest version that works and explain why in the PR.
   - Minimum-supported-version declarations (see Rules): if one was set to the same version as the pinned toolchain, keep them in sync. Otherwise, only raise it if an upgraded dependency requires a newer toolchain, and note this in the PR.
   - Do not change language-edition or language-level settings that are separate from the toolchain version (e.g. Rust `edition`, TypeScript `target`/`lib`).
   - Confirm the new toolchain is installed and active in the repo with the version manager (e.g. `rustup show active-toolchain`, `node --version`, `python --version`, `go version`).

3. **Check for outdated dependencies and security advisories.**
   - Before changing anything, save a snapshot of each project's resolved direct-dependency versions to `/tmp/deps-before-<project>.txt` (see Scope for the name) with the snapshot command in the ecosystem file, run from the project's directory. Step 7 uses it.
   - For each project, list outdated dependencies with the ecosystem's command. Find the latest version of each declared dependency, including major/breaking versions, not just those within the current range.
   - Run each project's audit (see Rules). A vulnerability is reason enough to open a PR even when nothing else is outdated.
   - If neither a toolchain nor any dependency needs updating and the audits report no vulnerabilities, do not open a PR; go to step 11. When refreshing an existing PR, continue at step 8 instead, so the rebased branch is still verified and pushed.

4. **Update dependencies.**
   - Bump versions in every manifest to the latest releases, including breaking/major versions, across all dependency groups (runtime, dev/test, build, optional extras, version catalogs, central package management files).
   - Also raise declared minimums that are behind the latest compatible release (e.g. `"^1.53.1"` → `"^1.53.3"`, `tokio = "1.53.1"` → `"1.53.3"`).
   - Keep each requirement's existing range style (caret, tilde, exact pin, `>=`).
   - Use the package manager's manifest-editing command from the ecosystem file where one exists, or edit the manifests directly.
   - While experimenting you may run the update/install commands as often as you like; the authoritative record of changes is produced in step 7.

5. **Fix breaking changes.**
   - Run the build/type-check gate and fix every error caused by changed APIs or the new toolchain. For dynamic languages, also run the tests, since that is where breakage shows. If the build needs a missing system tool (e.g. `protoc`), install it.
   - If the package manager refuses to resolve the new versions (e.g. npm peer-dependency conflicts, incompatible Python requirements), treat that like a compile error: find the newest combination that resolves. Do not bypass resolution with `--force`, `--legacy-peer-deps` or similar unless the project already does so, because that hides real incompatibilities.
   - For each error from an upgraded package, look up the replacement API as described in Rules (search the changelog or migration guide for the failing symbol). Move the code to the recommended new API rather than a deprecated one.
   - If a dependency can't be upgraded without a large redesign, revert it to its current version and explain in the PR. Also add a short comment next to it in the manifest saying why, if the manifest format allows comments (`package.json` and other JSON manifests do not; there, note it only in the PR).
   - Once the gate passes, run the full build if it is a separate command.

6. **Fix security advisories.**
   - Refresh the lockfile so it reflects your manifest changes, then run the audit. Each vulnerability names the affected package and version, its advisory ID (`RUSTSEC-…`, `GHSA-…`, `CVE-…`, `PYSEC-…`, `GO-…`), and the patched versions, or says that none exist.
   - For each vulnerability, find the direct dependency that pulls the package in with the ecosystem's reverse-dependency command (see the ecosystem file).
   - If the patched version is within the range its parent already allows, refreshing the lockfile fixes it (e.g. `npm audit fix` without `--force` is fine).
   - If the vulnerable package is the language's standard library or runtime (e.g. a Go stdlib advisory), the toolchain bump in step 2 is the fix.
   - Otherwise, move the direct dependency to a release that uses a patched version: bump it in the manifest (even if that is a breaking upgrade) and fix the code as in step 5. Since step 4 already took every dependency to its latest release, this mostly means redoing an upgrade you reverted in step 5. Do it unless it is a large redesign, because a security fix justifies more work than a routine update.
   - If no patched release exists, or the latest release of the direct dependency still depends on the vulnerable version, leave the dependency as it is and record the advisory for the PR.
     - Do not force a transitive version outside its parent's declared range with overrides or resolutions (npm/pnpm `overrides`, yarn `resolutions`, pip constraints, Gradle forced versions); the parent was never tested with that version, so that is for a human to decide. If the project already overrides that package, you may update the existing override to the patched version.
     - Replacing the package with another one is a redesign for a human to decide on.
     - Do not hide the advisory with ignore flags or ignore files (`--ignore`, `.cargo/audit.toml`, `.nsprc`, audit-ci allowlists, `pip-audit --ignore-vuln`, `NuGetAuditSuppress`, Composer `audit.ignore`, a raised `--audit-level`, `npm audit fix --force`).
   - Warnings (`unmaintained`, `unsound`, `yanked`, `deprecated`) do not fail the audit. Do not replace packages to clear them; list them in the PR.
   - After any change, run the gate, refresh the lockfile and run the audit again, until the only vulnerabilities reported are the ones you recorded as unfixable.
   - If this leaves nothing to change (nothing was outdated in step 3 and every advisory is unfixable), do not open a PR; go to step 11. When refreshing an existing PR, continue at step 8 instead.

7. **Regenerate the lockfiles and record the changes.**
   - Once your manifest changes are final, reset each lockfile with `git checkout <default-branch> -- <lockfile>`.
   - Run, once per project and from its directory, the lockfile-refresh command from the ecosystem file (it resolves every dependency to the newest version the manifests allow). Save its output to `/tmp/update-<project>.log`.
   - If that output lists each change (Cargo prints `Updating <crate> vX -> vY`, Composer prints `Upgrading <pkg> (X => Y)`), it is your record. Otherwise, take a second snapshot with the same command as in step 3, save it to `/tmp/deps-after-<project>.txt`, and diff it against the first.
   - Check the manifest diff afterwards. Some refresh commands also rewrite manifest ranges; keep that only if it matches what step 4 intended.
   - This single run, together with your manifest diff, is your record of what changed. Earlier runs during experimentation will not show changes they already applied, so do not rely on them.

8. **Verify locally**, in this order, for every project, running its commands from its directory:
   - The build/type-check gate must pass.
   - Run the formatter in write mode and keep any formatting changes (the new formatter version may format some code differently).
   - Run the linter with warnings treated as errors. If it reports problems:
     - run the lint autofix, then re-run the check;
     - fix whatever remains by hand, including new lints introduced by the toolchain or linter upgrade;
     - fix the code rather than suppressing the lint (`#[allow(...)]`, `// eslint-disable-next-line`, `# noqa`, `//nolint`), unless a fix would be a large redesign. In that case, suppress it as narrowly as possible and explain why in the PR.
   - Run the tests and make sure all of them pass.
   - Run the audit; the only vulnerabilities it may still report are the ones you recorded as unfixable in step 6.

9. **Raise a pull request, or update the existing one.**
   - If you are refreshing an existing PR (step 1), do not create a branch or a new PR.
     - Commit the new changes on `sentinel/maintenance` with the same two-commit split described below, skipping a commit that would be empty.
     - Push with `git push --force-with-lease origin sentinel/maintenance`; the rebase rewrote the branch's history, so a plain push is rejected.
     - Keep the PR title, and replace the description with `gh pr edit <pr-number> --body "..."` following the outline below, so that it describes the whole change against `development`.
     - Take the manifest changes from `git diff origin/development -- <manifest paths>` (e.g. `'*Cargo.toml' '*package.json' '*pyproject.toml' '*go.mod'`) rather than only this run's edits, together with the record saved in step 7.
     - Begin the description with a line saying the branch was rebased onto `development` and refreshed on today's date (from `date +%F`). Then go to step 10.
   - Otherwise, create the branch with `git checkout -b sentinel/maintenance`. Step 1 has already deleted any stale copy, so the name is free; do not add a date or a suffix.
   - Commit with clear messages in two commits, so a reviewer can look at the toolchain change separately from the dependency churn:
     1. the toolchain bump(s) plus fixes for new lints;
     2. the dependency updates (including those made for the audit) plus fixes for changed APIs and the regenerated lockfiles.
   - Push with `git push -u origin sentinel/maintenance`, and open a PR against the default branch with `gh pr create --head sentinel/maintenance`.
   - Title the PR "💾 Maintenance". Do not include the issue's identifier in the PR title.
   - In the PR description:
     - for each toolchain (and package manager or build tool), give the old → new version and list every file where it was changed; say whether any minimum-supported-version declaration changed and why;
     - list each dependency with its old → new version, grouped by ecosystem and then by project directory (omit the directory level when an ecosystem has only one project), taken from your manifest changes and the record saved in step 7 (never from a lockfile);
     - report each project's audit result: each advisory fixed (ID, package, old → new version), each advisory left unresolved and why, and any warnings; or state "The audit reported no vulnerabilities". Also note any project whose audit could not run or whose ecosystem has no audit tool;
     - summarise code changes made for new APIs and new lints, or state "No code changes were required" if there were none;
     - note any dependencies or toolchains left un-upgraded and why, and any checks skipped because the project has no such tool configured.

10. **Wait for CI and fix failures.**
    - `<pr-number>` below is the PR you opened in step 9, or the one you are refreshing. Checks can take a minute or two to appear. If `gh pr checks <pr-number>` reports no checks, check again every 30 seconds for up to 5 minutes. If none appear, the PR has no CI; skip to step 11.
    - Wait for the checks with this single command. When you run it, set the shell tool's timeout to at least 5700000 ms (95 minutes); the default of 2 minutes will kill it. It waits up to 90 minutes, discards the periodic refresh output, and prints only the final state:

      ```bash
      timeout 5400 gh pr checks <pr-number> --watch --interval 60 --fail-fast >/dev/null 2>&1; gh pr checks <pr-number>
      ```

      The final `gh pr checks` exits 0 when every check has passed, 1 when any have failed, and 8 if any are still pending. Treat still-pending after 90 minutes as a failure.
    - If any check fails, read why.
      - For GitHub Actions, find the run with `gh pr checks` and read its logs with `gh run view <run-id> --log-failed`.
      - For external CI (e.g. Jenkins), the check links to that system's own page, which you may not be able to open. Use the check's description and reproduce the failure locally (e.g. with the repo's `make` targets).
      - Fix the cause, run step 8 again, commit, push, and wait again.
      - CI may use a toolchain version you missed in step 2 (including CI matrix entries and Dockerfiles); if so, update it there too.
    - If a check fails because a lockfile is out of date (the "locked install" checks listed in the ecosystem file), fix it by running the package manager locally and committing the result, not by editing the lockfile.
    - Repeat up to 3 times. If CI still fails, stop and go to step 11.

11. **Summarise the outcome** (always do this, however the task ended).
    - Start with one outcome line: **PR ready for review**, **CI failing**, **No updates needed** (only when every audit was clean too), or **Blocked** (including a vulnerability you could not fix when no PR was opened). Then include, as applicable:
      - a link to the PR, whether it was newly opened or an existing PR refreshed (rebased onto `development`), and the final CI result;
      - whether a stale `sentinel/maintenance` branch with no open PR was deleted in step 1;
      - a one-line summary of any source-code changes that need review;
      - each project's audit result: advisories fixed, any left unresolved with the reason, and any project whose audit could not run;
      - dependencies or toolchains left un-upgraded and why;
      - for **CI failing** or **Blocked**: which checks or steps failed, the error, and what you tried.
