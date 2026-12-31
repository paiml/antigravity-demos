# The agent as a CI step

`ci.mk` is one step of a CI job. No one is there to answer, so all is decided before the start:

- **Rights**, in `ci-settings.json`: write `src/lib.rs`; no command at all. In print mode a refused
  action does not stop the run and does not change the exit code. `check ended` makes it red.
- **A time limit**: `--print-timeout 5m`. A run that is cut off ends with exit 3. The step stops there: `make` prints `Error 3` and ends with its own exit 2.
- **Then the tests decide.** Every other file of the repository must be as it was before the start,
  staged or not, and there may be no new one, not even an ignored one. Then `cargo test`, `clippy` and
  `cargo fmt --check` must pass. What the agent says about its work is not read. Start the step in a
  clean checkout: a new file that was there before makes it red, too. What lies in `target` is not
  looked at.

`cargo test` runs what the agent wrote. So run the step on a machine that holds nothing else.
No secret is in this folder; the machine must be logged in before.

## Which half proves what

- **The check**: with a stand-in where `agy` would be, the step is red after a time limit, after a
  refused action, after an answer that only claims success, after a change to the tests, and
  after a new file, staged or ignored. It is green after a repair.
- **The session** ran on 31 December 2026 with `agy` 1.6.7 and Gemini Neon (High): the whole step, no question, exit 0. `session-lib.rs` is the
  library as the agent left it and `session-answer.json` what it printed. The run gave no notice; that file is not here,
  because the step writes it anew. Here the step runs again with both put in place, so the tests judge the real repair each time.
- The stand-ins and the files named `made-up` are made up and only show that the step works.
