# Connect a ready server; the agent asks first

`units` is a small server of this repo, with one tool: `to_kilos` turns pounds into kilograms. It
needs no key and no network, and it reads and writes no file. The commit pins it.

The servers that others offer to try are mostly fetched from the network when they start. That is
no first step: look at what you start before an agent uses it.

```text
units < ask.jsonl
agy mcp add units units
agy mcp list
agy --settings ./session-settings.json
```

`agy mcp add` takes a name and a command. It writes to your own list of servers, not to that of
the project. To leave your own list alone, do it in a profile that you can throw away.

The tool says that it only reads. In auto mode, where a personal account may start, such a tool
runs without a question. So `session-settings.json` sets the default mode, with `request-review`,
and has no rule for the tool. Sources: Google's pages on permissions and settings, and
`agy changelog`, 1.6.0.

## Which half proves what

- **The check** (`steps.toml`): what `units` offers and answers, and by our reading of the
  documents, that these settings ask. A planted `allow` rule gives another answer.
  `example.json` is a list of servers **written by hand** for this check, in the form of Google's
  page. It is not what `agy mcp add` wrote.
- **The session** (`session.toml`, 31 December 2026, `agy` 1.6.7): `agy` read its own description
  of the tool, asked, and after a yes it answered 102.06 kg. `written.json` is the file that
  `agy mcp add` wrote, and `list.txt` is what `agy mcp list` showed. The answer itself is in the
  recording, not in these files.
