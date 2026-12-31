# First call with curl

One POST to the Interactions API, then its answer field by field.

```text
printf 'x-goog-api-key: %s\n' "$GEMINI_API_KEY" | curl -sS --fail-with-body --max-time 900 \
  -H @- -H 'Content-Type: application/json' --data-binary @request.json --create-dirs -o raw/1-answer.json \
  https://generativelanguage.googleapis.com/v1beta/interactions
workout-agent read raw/1-answer.json
```

`printf` is part of the shell and curl reads the header from its input, so the key is not in the
list of processes.

- **The session** (`recorded/`): one real call. The program `workout-agent strip` replaced its ids by
  names such as `interaction-1`, removed the signatures, and left out fields that we do not read.
- **The check** (`steps.toml`): the stored request is `request.json`, and the stored answer is whole and
  finished. Without its id, or with a status that does not exist, it is red. The check cannot see
  whether the answer is true, or that it was given to this request.
