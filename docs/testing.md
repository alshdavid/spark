```bash
export PATH="$PWD/bin:$PATH"
which spark
```

```bash
spark serve --spark-home-dir .
```

# List Models

```bash
curl http://localhost:8088/api/harnesses | jq
```

# Example Prompt

Start a prompt. The response is the prompt id; the harness keeps running in the background.

```bash
PROMPT_ID=$(curl -s -X POST http://localhost:8088/api/prompts \
  -H 'Content-Type: application/json' \
  -d '{
    "harness": "pi",
    "prompt": "List the files in this directory and summarise what the project does.",
    "model": "bifrost/deepseek/deepseek-flash",
    "thinking_level": "low",
    "system_prompt": { "content": "You are a concise coding assistant." }
  }' | jq -r .id)
  
echo $PROMPT_ID

curl -sN http://localhost:8088/api/prompts/$PROMPT_ID | jq
```

# Stream a Prompt

Replays every event so far as newline-delimited JSON, then streams new events until the run finishes. Each event has an `at` field: when spark recorded it, in milliseconds since the Unix epoch (absent on runs saved before events were timed). If the run is still going, a synthetic `{ "type": "history_live_stream_start" }` event separates the replayed events from the live ones; a finished run ends after its history without it. Run it again at any time to replay the full history.

```bash
curl -sN http://localhost:8088/api/prompts/$PROMPT_ID | jq
```

# Cancel a Prompt

Asks the harness to stop. Returns `202`, or `409` if the run has already finished. The prompt's stream then ends with `{ "type": "run_end", "status": "aborted" }`.

```bash
curl -s -X POST http://localhost:8088/api/prompts/$PROMPT_ID/cancel | jq
```
