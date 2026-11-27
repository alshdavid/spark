# Java / Kotlin

Java / Kotlin details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:** `pom.xml` (and modules), `build.gradle(.kts)`, `settings.gradle(.kts)`, `gradle/libs.versions.toml`, version properties in `gradle.properties`.
- **Lockfiles:** `gradle.lockfile` / `*.lockfile`, only if Gradle dependency locking is enabled. Maven has none.
- **Toolchain pins:**
  - JDK: `.java-version`, `.sdkmanrc`, the Gradle Java toolchain (`JavaLanguageVersion.of(N)`), the Maven toolchains plugin;
  - CI: `actions/setup-java` `java-version:`;
  - Docker: `FROM eclipse-temurin:<ver>`;
  - build tools: `gradle/wrapper/gradle-wrapper.properties`, `.mvn/wrapper/maven-wrapper.properties`.

  Treat the Kotlin Gradle plugin as a dependency.
- **Minimum version:** `maven.compiler.release` / `<release>`, Gradle `options.release`, Kotlin `jvmTarget`.
- **Latest:**
  - JDK LTS: `curl -s https://endoflife.date/api/eclipse-temurin.json | jq -r '[.[] | select(.lts != false)][0].cycle'`;
  - Gradle: `curl -s https://services.gradle.org/versions/current | jq -r .version`, then `./gradlew wrapper --gradle-version <ver>` (run it twice so the wrapper scripts update too);
  - Maven wrapper: `mvn wrapper:wrapper -Dmaven=<ver>`.
- **Outdated:**
  - Maven: `mvn -q versions:display-dependency-updates versions:display-plugin-updates`;
  - Gradle: `./gradlew dependencyUpdates` if the versions plugin is configured; otherwise check each catalog entry's latest version.
- **Edit manifests:** `mvn versions:use-latest-releases versions:update-properties -DgenerateBackupPoms=false`; for Gradle, edit the version catalog directly.
- **Snapshot:** `mvn -q dependency:list -DexcludeTransitive=true -DoutputFile=/tmp/deps-before-java.txt`, or `./gradlew -q dependencies --configuration runtimeClasspath > /tmp/deps-before-java.txt`.
- **Refresh lockfile:** Gradle with locking: `./gradlew dependencies --write-locks`. Maven: nothing to refresh. Diff the snapshots for the record.
- **Reverse deps:** `mvn dependency:tree -Dincludes=<group>:<artifact>`, `./gradlew dependencyInsight --dependency <name> --configuration runtimeClasspath`.
- **Audit:**
  - Use OWASP dependency-check if the project configures it (`mvn org.owasp:dependency-check-maven:check`, `./gradlew dependencyCheckAnalyze`); it may need an NVD API key.
  - Otherwise use the fallback audit in `SKILL.md` (`osv-scanner`).
- **Locked install in CI:** Gradle `--locked` / `STRICT` lock mode, dependency verification (`gradle/verification-metadata.xml`; regenerate with `./gradlew --write-verification-metadata sha256 help`).
- **Changelogs:** rarely shipped in jars; read the release notes for the specific version.
