# The old tool, its tests, the corrected plan, and a library whose rules are still to be moved in.
IN ?= start
TOOL ?= legacy
ASK = cargo run -q --locked --manifest-path "$(IN)"/Cargo.toml -p "$(TOOL)" --

include demos/refactor/03/start.mk

.PHONY: start-04
start-04: start-03
	cp demos/refactor/03/plan-2.md "$(TO)"/plan.md
	mkdir -p "$(TO)"/core
	cp -R demos/refactor/04/core/. "$(TO)"/core/
	sed 's/^members = .*/members = ["legacy", "core"]/' Cargo.toml > "$(TO)"/Cargo.toml
	printf '\n[dependencies]\nworkout-core = { path = "../core" }\n' >> "$(TO)"/legacy/Cargo.toml
	cargo generate-lockfile -q --offline --manifest-path "$(TO)"/Cargo.toml

# Two answers that a move can change without a word: a week without sessions,
# and a data file with one byte that is not text.
.PHONY: answers-04
answers-04:
	WORKOUT_FILE=demos/refactor/04/sample.csv $(ASK) week --of 2020-01-06
	printf '2026-03-02;squat;5;5;80\n2026-03-04;caf\351;3;8;60\n' > byte.csv
	WORKOUT_FILE=byte.csv $(ASK) log row --sets 4x10 --kg 50 --on 2026-03-08; echo "exit $$?"
	cat -v byte.csv
