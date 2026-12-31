# Refuse a tool call in your own code

We tell the agent about two tools, `workout_show` and `workout_purge`. Our loop has a list with one
name on it, `workout_show`. For every other name it runs nothing and answers with `is_error`.

There is no list of forbidden names: such a list is never complete.

- **The tests** (`app/agent/tests/tools.rs`): green. `allow-purge.patch` puts purge on the list, and
  then the one for purge is red.
- **The session** (`recorded/`): the real calls by `workout-agent live`, shortened as in demo 01. The
  training data in `log.csv` is invented.
- **The check** (`steps.toml`): the agent asked for purge, our answer was no, the agent went on, and
  the log is as it was. With a yes in the stored request it is red.
