# Move the rules, and change no answer

One prompt with the corrected plan of demo 3: move the rules into a library. The program keeps its output.

- `split.patch` is what the session left, byte for byte. Nobody repaired it.
- The pinned tests of demo 2 are the same file before and after, and green both times.
- The four tests in `core/tests` were red before the session and are green after it.
- Then the check breaks one rule of the library at a time. Each time a pinned test turns red.
- The wrong total of 9302.5 kg stays. This demo moves code; demo 5 repairs it.

Session: Antigravity CLI 1.6.6, Gemini Neon (High), accept edits, 30 December 2026.
