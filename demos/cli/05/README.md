# The agent as a CI step

`ci.mk` is one step of a CI job. No one is there to answer, so all is decided before the start:

- **Rights**, in `ci-settings.json`: write `src/lib.rs`; no command at all. In print mode a refused
  action does not stop the run and does not change the exit code. `check ended` makes it red.
- **A time limit**: `--print-timeout 5m`. A run that is cut off ends with exit 3. The step stops there: `make` prints `Error 3` and ends with its own exit 2.
- **Then the tests decide.** Every other file must be as it was, and `cargo test` must pass. What
  the agent says about its work is not read.

`cargo test` runs what the agent wrote. So run the step on a machine that holds nothing else.
No secret is in this folder; the machine must be logged in before.

## Which half proves what

- **The check**: with a stand-in where `agy` would be, the step is red after a time limit, after an
  answer that only claims success, and after a change to the tests. It is green after a repair.
- **The session** has not been run yet. The stand-ins and `made-up.json` are made up and only show
  that the step works.
