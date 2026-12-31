# One prompt without the interface

`agy -p` takes one prompt, prints the answer and ends:

```text
agy -p "$(cat prompt.txt)" --settings ./session-settings.json > answer.txt 2> notices.txt
echo "exit $?"
```

The answer goes to stdout. Notices go to stderr, so they do not get into the file with the answer.

## Which half proves what

- **The check**: the last line of the answer is the last line of `workout week`, letter for letter.
  A sum that is 50 kg off is red. The sentences above that line are for a reader.
- **What it cannot see**: whether an action was refused. That leaves the exit code at 0, and this
  check does not look for it. The JSON of demo 03 has a field for it, and there the check reads it.
- **The session** ran on 31 December 2026 with `agy` 1.6.7 and Gemini Neon (High). `answer.txt` and `exit.txt` are as they were written.
  `notices.txt` is empty: there was no notice.
- `made-up-answer.txt` is made up and only shows that the check works.
