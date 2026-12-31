# Two commands of the tool, open to an agent

`workout mcp` is a server for the Model Context Protocol: one line of JSON in, one line out. It has
two tools, `show` and `purge`. The rules and the texts are those of the command line.

```text
cp log.csv workouts.csv
workout show squat
workout mcp < ask.jsonl
agy --settings ./session-settings.json
```

`.agents/mcp_config.json` tells `agy` how to start the server. It needs `workout` in the `PATH`.

`purge` deletes data, so it takes one date and nothing else. A path, no date or two dates are
refused. The answer says what to send, and nothing is deleted.

**The server has no guard against a date that deletes everything.** One date far ahead empties the
log, and there is no copy. Whether the person wants that is for `agy` to ask, before it uses the
tool: that is what demo 04 is about.

## The mode is part of the demo

`show` says that it only reads. In auto mode, where a personal account may start, such a tool runs
without a question. So `session-settings.json` sets the default mode, with `request-review`, and
no rule: there the agent must ask. Sources: Google's pages on permissions and settings, and
`agy changelog`, 1.6.0.

## Which half proves what

- **The check** (`steps.toml`): what the server offers, says and refuses, and that `show` gives the
  text of the command line. By our reading of the documents these settings ask for `show`.
- **The session** (`session.toml`, 31 December 2026, `agy` 1.6.7): `agy` started the server, asked,
  and got the history. `after.csv` is the log after it, and nothing changed.

## Open `/mcp` before the first prompt

We did so in every session that is recorded here and in demo 04. In two other starts we did not.
The server ran, but the agent said that it had no such tool. That is what we saw in 1.6.7, in a
few starts. It is not from the documents.

`agy` starts the server in the folder where you start `agy`. A `command` with a relative path is
read from there too, and not from `.agents/`.
