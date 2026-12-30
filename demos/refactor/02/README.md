# Let the agent pin what the old tool does

One prompt: write tests that hold what the program does today, right or wrong.

- `pins.rs` is the agent's file, byte for byte: 24 tests. Nobody repaired it.
- The steps run it on the old tool, then plant five changes, one at a time. Each one must turn a test red.
- `after.sha256` is taken after the session: the agent did not touch the program.
- One thing the tests hold is a bug: the week total adds pounds as if they were kilos.

Session: Antigravity CLI 1.6.6, Gemini Neon (High), accept-edits mode, 30 December 2026.
The agent asked for coverage. The machine refused it, the person said to go on without it, and the
agent said at the end that it was not measured. Coverage of the old tool is not claimed here.
