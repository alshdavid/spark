# Node.js

Node.js details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:** `package.json` (root and every workspace).
- **Lockfiles:**
  - `package-lock.json` (npm), `yarn.lock` (Yarn), `pnpm-lock.yaml` (pnpm), `bun.lock` / `bun.lockb` (Bun);
  - which one exists, plus the `packageManager` field, tells you the package manager.
- **Toolchain pins:**
  - version files: `.nvmrc`, `.node-version`, `.tool-versions`;
  - `package.json`: `volta`, `packageManager` (e.g. `pnpm@9.12.0`);
  - CI: `actions/setup-node` `node-version:`;
  - Docker: `FROM node:<ver>`.
- **Minimum version:** `engines.node` in `package.json`.
- **Latest:**
  - Node LTS: `curl -s https://nodejs.org/dist/index.json | jq -r '[.[] | select(.lts)][0].version'`;
  - package manager: `npm view <npm|pnpm|yarn> version`, and update the `packageManager` field with `corepack use <pm>@latest`.
- **Outdated:**
  - `npx npm-check-updates` (works for every package manager; add `--workspaces --root` in a workspace);
  - or `npm outdated`, `pnpm outdated -r`, `yarn outdated` (Yarn classic).
- **Edit manifests:** `npx npm-check-updates -u` (add `--workspaces --root`), or `npm install <pkg>@latest`, `pnpm up -r --latest`, `yarn up <pkg>@latest`.
- **Snapshot:** `npm ls --depth=0 --workspaces --include-workspace-root`, `pnpm ls -r --depth 0`, `yarn list --depth=0` (classic). Redirect to `/tmp/deps-before-node.txt`.
- **Refresh lockfile:**
  - npm: `npm install && npm update`;
  - pnpm: `pnpm install && pnpm update -r`;
  - Yarn classic: `yarn install && yarn upgrade`;
  - Yarn Berry: `yarn install` (transitive versions move only with `yarn up -R <pkg>`);
  - Bun: `bun install && bun update`.

  None of these list per-package changes, so diff the snapshots.
- **Reverse deps:** `npm explain <pkg>`, `pnpm why -r <pkg>`, `yarn why <pkg>`.
- **Audit:**
  - npm: `npm audit --json | jq -r '.vulnerabilities[] | . as $v | .via[] | objects | "\($v.name) \($v.range) \(.severity) \(.url) \(.title)"' | sort -u`;
  - pnpm: `pnpm audit`;
  - Yarn: `yarn npm audit --all --recursive` (Berry), `yarn audit` (classic).
  - `npm audit fix` without `--force` is a safe lockfile refresh.
  - Overrides live in `overrides` (npm), `pnpm.overrides` (pnpm) and `resolutions` (Yarn); don't add new ones (see step 6).
- **Locked install in CI:** `npm ci`, `pnpm install --frozen-lockfile`, `yarn install --immutable` (Berry) / `--frozen-lockfile` (classic), `bun install --frozen-lockfile`.
- **Changelogs:** `node_modules/<pkg>/CHANGELOG.md`.
