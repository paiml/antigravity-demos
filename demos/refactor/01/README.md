# Let the agent map the code

Plan mode, one prompt, no change to the code: two tables, one of the functions and one of the
places that are most risky to change.

- `map.md` is the agent's answer, byte for byte. Nobody repaired it.
- The check holds each row against `legacy/src/main.rs`: name, first and last line, callers,
  whether it writes files. The code of each risk must be in the line that the map names.
- The check does not judge the sentences about risk. Read them.

Session: Antigravity CLI 1.6.6, Gemini Neon (High), plan mode, 30 December 2026.
In the session the agent asked five times to run a small read-only script, and was allowed to.

    make demos

`commands.out` is what the steps print. With one name wrong in the map, the check turns red.
