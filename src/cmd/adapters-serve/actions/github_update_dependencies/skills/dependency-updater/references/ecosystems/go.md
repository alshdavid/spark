# Go

Go details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:** `go.mod` (every module) and `go.work` for multi-module repositories. `go.mod` is not a lockfile; its diff is reviewable.
- **Lockfiles:** `go.sum`, `go.work.sum`.
- **Toolchain pins:**
  - the `toolchain` directive in `go.mod`;
  - CI: `actions/setup-go` `go-version:` (or `go-version-file:`, which follows `go.mod`);
  - Docker: `FROM golang:<ver>`.
- **Minimum version:** the `go` directive in `go.mod`. It also sets language semantics, so only raise it when a dependency requires it; `go mod tidy` raises it automatically in that case, which is fine.
- **Latest:** `curl -s 'https://go.dev/VERSION?m=text' | head -1`.
- **Outdated:** `go list -m -u -f '{{if and (not .Indirect) .Update}}{{.Path}} {{.Version}} -> {{.Update.Version}}{{end}}' all`.
  - This does not report new major versions, which have a new module path (`example.com/mod/v2`).
  - Check for one with `go list -m -versions <path>/v<N+1>`. Adopting it means changing imports, so treat it as a breaking upgrade.
- **Edit manifests:** `go get <module>@latest` per direct dependency, or `go get -u ./...`, then `go mod tidy`.
- **Snapshot:** `go list -m -f '{{if not .Indirect}}{{.Path}} {{.Version}}{{end}}' all > /tmp/deps-before-go.txt`.
- **Refresh lockfile:** `go mod tidy`. The `go.mod` diff plus the snapshot diff is the record.
- **Reverse deps:** `go mod why -m <module>`, or `go mod graph | grep ' <module>@'`.
- **Audit:**
  - Install with `go install golang.org/x/vuln/cmd/govulncheck@latest`.
  - Filter: `govulncheck ./... 2>&1 | grep -E 'Vulnerability #|Found in:|Fixed in:|More info:|Your code is affected|also found'`.
  - It exits 3 when vulnerabilities affect the code.
  - Standard-library advisories (`Found in: stdlib@...`) are fixed by the toolchain bump.
- **Locked install in CI:** `go mod tidy` followed by `git diff --exit-code go.mod go.sum`; `-mod=readonly`.
- **Changelogs:** `$(go env GOMODCACHE)/<module>@<version>/`. Uppercase letters in module paths are escaped as `!` plus the lowercase letter.
