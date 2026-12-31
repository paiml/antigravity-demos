# Build a server, from a red test

This crate is a server for the Model Context Protocol that offers nothing yet. The tests in
`tests/server.rs` ask for one tool, `plates_per_side`: which plates go on each side of the bar.

```text
cargo test --locked
```

It is red. The work is in `src/lib.rs`, and only there. Reading lines, writing lines and the
version of the protocol are done, in `app/mcp`. What is left is what a tool is: a name, a
description, an input and a function. `app/mcp/src/units.rs` is one to look at.

Write it, or give the work to an agent:

> The tests in tests/server.rs are red. Make them green. Change only src/lib.rs. Then run exactly
> this command: cargo test --locked

Then ask it by hand, one line in, one line out:

```text
cargo run -q --locked < ask.jsonl
```

## Which half proves what

- **The check** (`steps.toml`): the skeleton is red, by the three tests; one file changes; after
  the change they are green, and the program answers over its input and output.
- `by-hand.patch` is that change. It was written together with this demo, as a way through without
  a session. It is **not** what an agent answered to the prompt above.
- **The session** (`session.toml`, 31 December 2026, `agy` 1.6.7): the agent found its own change,
  `solution.patch`, in `src/lib.rs` alone. The check takes `by-hand.patch` back, puts this one in
  its place, and runs the same tests and the same questions.
- We removed `by-hand.patch` before the session, so the agent did not have it in front of it.
- The agent asked before it read the three files in `app/mcp`, outside this folder. It also read
  `commands.out`, where the answer `25 + 15` stands. The tests ask for more than that one answer.
