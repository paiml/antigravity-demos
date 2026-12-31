# The same questions, the same answers

`ask.jsonl` has five requests for `workout mcp`, one on each line: the list of tools, the squat
history, a purge with a file name in it, a purge with a date, and the history again. `want.jsonl`
has the five answers. `check answers` holds a new run against them.

```text
cp log.csv workouts.csv
workout mcp < ask.jsonl > got.jsonl
check answers want.jsonl got.jsonl
```

Then one rule in `workout-core` is broken on purpose: `one-rule.patch` makes the purge take the day
itself too. The check is red, and names the request, the place and both answers. With the patch
taken back it is green.

## What this proves, and what not

- **No agent and no session is needed.** All of it runs in `make demos`.
- The server has no rule of its own. The rule that was broken is the one of the command line, so
  a test of the command line is red too: `cargo test -p workout --test tool`.
- `want.jsonl` was printed by the server once, then read by its author against the log. A wrong
  answer that is written down as right would stay green. So read it before you keep it.
- The version number of the server must be there as text, but it may be another one: it changes with
  each release.
- It says nothing about what an agent does with the answers.
