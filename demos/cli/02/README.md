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
- **The session** has not been run yet. `made-up-answer.txt` is made up and only shows that the check works.
