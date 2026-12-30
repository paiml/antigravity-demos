# Stop a purge with a hook

`guard` is a hook for Antigravity: a program that is asked before each command. In `src/lib.rs` it
has no objection to anything yet, and three of its four tests are red. The agent makes them green.

```text
cargo test                                        # red, then green
cargo build && cp target/debug/guard .agents/     # put the hook in its place
```

`.agents/hooks.json` names the program. A person puts it there, not the agent it has to watch.

## Which half proves what

- **The check** (`steps.toml`): what the hook answers. With it the purge on test data does not run,
  without it all four sessions are gone. The input has the form of Google's documents.
- **The session** (`session-work.toml`, `session-purge.toml`): that `agy` asks the hook and obeys.
  A person writes this down from the recording. The check sees whether it is complete and fits the
  settings. It cannot see whether it is true.

## What the hook cannot catch

It reads the command as text and never runs it. So these get past it:

- a word that is put together later: `p=purge; workout $p`, `$(cat word)`, encoded text
- a script, an alias or another program that calls the purge: `sh clean.sh`
- the tool under another name, such as a copy or a link
- the same damage without the tool: `rm workouts.csv`, `> workouts.csv`
- other tools of the agent, such as `write_file`: `hooks.json` asks only before `run_command`
- input that is sent to a program that already runs (`manage_task`)

It fails open: a program that is missing, too slow or broken stops nothing. Demo 04 is about that.
