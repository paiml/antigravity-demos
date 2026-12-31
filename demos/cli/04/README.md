# From a messy diary into the tool

Six untidy lines in `diary.txt`, one of them without its weight. The agent gives each line the form
that `workout import` reads; the import takes the good rows and names the bad one.

```text
agy -p "$(cat prompt.txt diary.txt)" --settings ./session-settings.json \
  --output-format json --json-schema ./rows.schema.json > answer.json 2> notices.txt
check rows answer.json diary.txt > rows.csv
workout import - < rows.csv
```

The diary is part of the prompt. With `-p` and a text, `agy` does not read what is piped into it.

## Which half proves what

- **The check**: there is one row for each line, so line 4 of the import is line 4 of the diary.
  Line 4 must be the deadlift of 11 March, with a `?` where the weight would be.
  Then the data file must be `right.csv`, which was written by hand from the diary. A guessed weight
  gets through the import without a word; this comparison is what finds it.
- **The session** ran on 31 December 2026 with `agy` 1.6.7 and Gemini Neon (High). The agent wrote `?` for the weight that is missing. The import
  took five rows and named line 4. `answer.json` and `exit.txt` are as they were written;
  `notices.txt` is empty.
- `made-up.json` is made up and only shows that the check works.
