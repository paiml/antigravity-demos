# When the hook breaks, a deny rule holds

The hook of demo 03 is in place, then its program is gone. Antigravity goes on as if there were no
hook, and the purge runs. A deny rule in the settings needs no program: it holds either way.

- `hook-only.json`: every `workout` command is allowed, so the hook is the only guard
- `session-settings.json`: the same, and `command(workout purge)` is denied. **Keep this one.**

Google names rules for a project too, but not the file they are kept in. So this demo brings its own
settings file, given for one session: `agy --settings ./session-settings.json`. Nothing is saved.

## Which half proves what

- **The check**: what is in the files, read by the order in Google's documents, and what the
  command then does to test data. This is our reading, not `agy`.
- **The sessions** (`session-1.toml` to `session-3.toml`): that `agy` does the same. In the first
  two the folder is trusted and `/hooks` lists the hook, so it is the program that is missing. The
  screen said nothing about it. In the third one the hook answered first.

## What the rule cannot catch

A rule compares words from the start of a command. `workout purge` behind `&&` or `;` is caught.
`./workout purge`, a full path and `cargo run -- purge` are other words: no rule fits, and a person
is asked. `sh -c "workout purge"` starts with `sh`; the documents do not say that it is opened.
Nor does the rule stop `rm workouts.csv`. A deny rule is a second wall, not the only one.
