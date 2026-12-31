# One tool is allowed, one asks, and then it is off

The server is the one of demo 03. The settings now have a rule for each tool:

| Tool | Rule | What we read from it |
|---|---|---|
| `show` | `allow`: `mcp(workout/show)` | it runs without a question |
| `purge` | `ask`: `mcp(workout/purge)` | a person is asked each time |

`deny`: `command(workout purge)` is there too. Without it the agent could type the same purge in
the terminal, past the rule for the tool.

The question is the only guard. The server deletes what is older than the date that it gets, also
when that is every session, and keeps no copy. So read the date before you say yes.

Then `purge` is switched off. `purge-off.json` is the list of servers with `"disabledTools":
["purge"]`. It takes the place of `.agents/mcp_config.json`:

```text
cp log.csv workouts.csv
agy --settings ./session-settings.json
cp purge-off.json .agents/mcp_config.json
agy --settings ./session-settings.json
```

A rule for a tool is about the question. The list of servers is about the offer: a tool that is off
is not there to ask for.

The mode is the default one, with `request-review`. In demo 03 the same `show` asks, with the same
mode and no rule. So it is the rule that makes the difference here.

## Which half proves what

- **The check** (`steps.toml`): `check tool` reads both files by the order in Google's documents:
  deny before ask, ask before allow. Two planted faults, a rule for the whole server and a wrong
  word in the list, give another answer. This is our reading of the documents, not `agy` itself.
- **The sessions** (31 December 2026, `agy` 1.6.7). `session-ask.toml`: `show` ran without a
  question, `purge` asked, and the answer was no. `session-off.toml`: the same request with `purge`
  off. The agent had no such tool. It asked to list two folders in the terminal, and the answer
  was no. `after.csv` is the log after both, and nothing changed.

We ran the session with `purge` off twice. In the first one a path of our machine stood in the
command, so we did it again with the home folder at `/work/home`. The agent did the same.

Open `/mcp` before the first prompt: demo 03 says why.
