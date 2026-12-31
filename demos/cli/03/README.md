# JSON against a schema

`week.schema.json` gives the answer its form. The envelope around it says how the run ended.

```text
agy -p "$(cat prompt.txt)" --settings ./session-settings.json \
  --output-format json --json-schema ./week.schema.json > answer.json 2> notices.txt
```

A schema can ask for a number. It cannot ask for the right one. So a small Rust check,
`checks/src/answer.rs`, reads the stored file and holds each field against `workout week --json`.

## Which half proves what

- **The schema** is held against what the tool prints, so a field that the tool has and the schema
  does not ask for is red before a prompt is sent.
- **The check**: the run came to its end, nothing was refused, and each field is what the tool
  prints. It names every field that is wrong, missing or unknown, not only the first.
- **The session** ran on 31 December 2026 with `agy` 1.6.7 and Gemini Neon (High). `answer.json` and `exit.txt` are as they were written.
  `notices.txt` is empty: there was no notice.
- `made-up.json` is made up and only shows that the check works.
