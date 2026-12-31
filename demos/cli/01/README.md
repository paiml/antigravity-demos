# Start, stop and resume

A session is told a goal that is not in the log. Then it is left, continued, and later opened again
by its id. It may read no file, so if the goal comes back, it came from the conversation.

- `agy -c` continues the most recent conversation of this folder
- `agy -r <id>` opens the one with this id
- `agy conversations list` shows the conversations of the whole machine, also those of other work.
  With the ids of this demo in `ids.txt`, one in a line, only its own lines are shown:

```text
agy conversations list --sort age --limit 0 | grep -F -f ids.txt
```

`--sort age` puts the oldest first, so a small `--limit` can miss the newest. An empty line in
`ids.txt` would let every line through; the check is red on it, so it runs before the list. `grep` looks
at the whole line, so a title that holds one of these ids would come through, too.

`prompts.txt` has the four prompts. Each start gets `--settings ./session-settings.json`: default
mode, no rule.

## Which half proves what

- **The check**, `check talks ids.txt 4`, or with 3 before the last start: the first, the
  continued and the resumed conversation have one id, the new one has another; and the goal in the file is the one that was given. Every other case is red,
  also a start that is missing.
- **The session** ran on 31 December 2026 with `agy` 1.6.7 and Gemini Neon (High). `ids.txt`, `goal.txt`
  and `list.txt`, the two lines of the filtered list, are as they were written. What was said is not
  in the files. By the recording the second start knew the goal, the third said it was given none,
  and the fourth, opened by its id, asked before it wrote `goal.txt`.
- `made-up-ids.txt` and `made-up-list.txt` are made up and only show that the check works.
