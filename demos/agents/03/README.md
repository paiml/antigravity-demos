# Keep the conversation going

The second request names two things: `previous_interaction_id` for the talk, and `environment` for
the sandbox with the files.

- **The session** (`recorded/`): two real calls by `workout-agent live`, shortened as in demo 01.
- **The check** (`steps.toml`): the same loop runs again on the stored answers. It must build the
  same second request. An answer from another sandbox is red, and so is a request that names another
  talk. The check cannot see into the sandbox: that the file is still there is what the agent says.
  In our session it did not read the file again. It added one line and then showed all four.
