# Python

Python details for the steps in `SKILL.md`. These are common defaults: the project's own commands and CI take precedence, and you should verify a command works in the repo before relying on it.

- **Manifests:**
  - `pyproject.toml`: `[project].dependencies`, `optional-dependencies`, `[dependency-groups]`, `[tool.poetry.*]`;
  - `requirements*.in`;
  - `requirements*.txt` that are hand-written (no matching `.in`);
  - `setup.cfg` / `setup.py`, `Pipfile`.
- **Lockfiles:** `uv.lock`, `poetry.lock`, `pdm.lock`, `Pipfile.lock`, and `requirements*.txt` compiled from a matching `.in` by pip-compile or `uv pip compile`.
- **Toolchain pins:**
  - version files: `.python-version`, `.tool-versions`;
  - CI: `actions/setup-python` `python-version:`, tox/nox env lists (`py312`);
  - Docker: `FROM python:<ver>`;
  - tool versions: uv, Poetry, PDM in CI or `[tool.uv] required-version`.
- **Minimum version:** `requires-python`, Poetry's `python = "..."`. Tool settings that follow it (`ruff` `target-version`, `mypy` `python_version`, `black` `target-version`) are language-level settings: keep them in sync with the minimum only if they already matched it.
- **Latest:** `curl -s https://endoflife.date/api/python.json | jq -r '.[0].latest'`.
- **Outdated:** `uv tree --outdated --depth 1`, `poetry show --outdated --top-level`, `pip list --outdated`.
- **Edit manifests:** edit `pyproject.toml` or the `.in` file directly, or use `poetry add <pkg>@latest` or `uv add '<pkg>>=<ver>'`.
- **Snapshot:** `uv tree --depth 1`, `poetry show --top-level`, or `pip freeze` in the synced environment. Redirect to `/tmp/deps-before-python.txt`.
- **Refresh lockfile:** `uv lock --upgrade`, `poetry update`, `pdm update`, `pipenv update`, `pip-compile --upgrade <file>.in` or `uv pip compile --upgrade <file>.in -o <file>.txt`. Diff the snapshots for the record.
- **Reverse deps:** `uv tree --invert --package <pkg>`, or `pipdeptree -r -p <pkg>` (`pip install pipdeptree` in the environment).
- **Audit:**
  - Install with `pipx install pip-audit` or `uv tool install pip-audit`.
  - Export the resolved set to a temporary file without reading it, then audit that file:
    - uv: `uv export --format requirements-txt --no-hashes -o /tmp/req-audit.txt && pip-audit -r /tmp/req-audit.txt`;
    - Poetry: `poetry export -f requirements.txt --without-hashes -o /tmp/req-audit.txt` (Poetry 2 needs `poetry-plugin-export`);
    - plain requirements: `pip-audit -r requirements.txt`.
  - The default output is a compact table of name, version, ID and fix versions.
  - Do not use `--ignore-vuln`.
- **Locked install in CI:** `uv sync --locked`, `uv lock --check`, `poetry check --lock`, `pipenv install --deploy`.
- **Changelogs:** wheels rarely ship them. Try `site-packages/<pkg>-<ver>.dist-info/METADATA`, otherwise read the release notes for the specific version.
