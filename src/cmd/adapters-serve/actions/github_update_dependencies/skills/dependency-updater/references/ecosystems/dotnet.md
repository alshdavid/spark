# .NET

.NET details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:** `*.csproj` / `*.fsproj`, `Directory.Packages.props` (central package management), `Directory.Build.props`.
- **Lockfiles:** `packages.lock.json`, only if `RestorePackagesWithLockFile` is set.
- **Toolchain pins:**
  - `global.json` (`sdk.version`; keep `rollForward`);
  - CI: `actions/setup-dotnet` `dotnet-version:`;
  - Docker: `FROM mcr.microsoft.com/dotnet/sdk:<ver>` and `aspnet`/`runtime` images.
- **Minimum version:** `TargetFramework` / `TargetFrameworks`. A newer SDK builds older targets, so bumping the SDK does not require changing it.
- **Latest:** latest LTS SDK: `curl -s https://dotnetcli.blob.core.windows.net/dotnet/release-metadata/releases-index.json | jq -r '[."releases-index"[] | select(."release-type"=="lts" and ."support-phase"=="active")][0]."latest-sdk"'`.
- **Outdated:** `dotnet list package --outdated`.
- **Edit manifests:** `dotnet add <project> package <id>` (takes the latest), or edit `Directory.Packages.props` directly.
- **Snapshot:** `dotnet list package > /tmp/deps-before-dotnet.txt`.
- **Refresh lockfile:** `dotnet restore --force-evaluate`. Diff the snapshots for the record.
- **Reverse deps:** `dotnet nuget why <project-or-solution> <package>`.
- **Audit:**
  - Run `dotnet list package --vulnerable --include-transitive`.
  - Restore also reports NuGet audit warnings (`NU1901`–`NU1904`), which break the build under `TreatWarningsAsErrors`.
  - Do not add `NuGetAuditSuppress` items or `NoWarn` entries for them.
- **Locked install in CI:** `dotnet restore --locked-mode`.
- **Changelogs:** rarely shipped in packages; read the release notes for the specific version.
