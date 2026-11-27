# spark

Run coding agents (`claude`, `codex`, `pi`, `opencode` or any ACP agent) from a web UI or HTTP API.

```bash
spark serve     # http://localhost:8088
spark upgrade   # install the latest release
```

Configure harnesses in `$SPARK_HOME/config.yml` (default `~/.spark`):

```yaml
harnesses:
  - name: claude
    kind: claude
    bin: /usr/local/bin/claude
  - name: gemini
    kind: acp # any Agent Client Protocol agent
    bin: /usr/local/bin/gemini
    args: [--experimental-acp]
```

Configure model APIs, called directly without a harness, in the same file:

```yaml
model_apis:
  - name: deepseek
    api: chat-completions # chat-completions | responses | messages
    base_url: https://api.deepseek.com/v1
    api_key: "${env.DEEPSEEK_TOKEN}"
```

Any string value in the config may use `${env.NAME}` to read an environment variable, and the server fails to start if the variable is not set. Use it for `api_key` in particular, because [`GET /api/config`](docs/api.md#get-apiconfig), shown on the Settings page, returns the config file as written.

API examples: [docs/testing.md](docs/testing.md).

# Install

```
curl -L https://github.com/alshlabs/spark/releases/latest/download/spark-linux-amd64.tar.gz | sudo tar -xzf - -C /usr/local/bin/ spark

# Commands
spark --version
spark upgrade
spark serve
```
