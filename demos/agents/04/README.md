# Let the agent read the training log

The agent asks for `workout_show`. It cannot run it: the log is on our side. Our loop runs it and
sends the result back.

- **The session** (`recorded/`): the real calls by `workout-agent live`, shortened as in demo 01. The
  training data in `log.csv` is invented.
- **The check** (`steps.toml`): the same loop runs again on the stored answers and must send the
  same result. If the agent had asked for another exercise, or the log had another number, it is red.

The loop makes at most 5 calls and stops at 200,000 tokens. The last call can go over that number.
This check does not reach the limits; `app/agent/tests/run.rs` does.
