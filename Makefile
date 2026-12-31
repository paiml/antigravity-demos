# `make gate` is the definition of done.
.PHONY: gate lint hygiene coverage contracts supply-chain comply demos

# The hook of demos/guardrails has a workspace of its own.
GUARD = demos/guardrails/03/Cargo.toml
# The client that is written in demos/agents, too.
CLIENT = demos/agents/02/Cargo.toml
# So has the server that a learner builds.
PLATES = demos/mcp/02/Cargo.toml
# So has the small library that a CI step repairs. It has no dependencies.
TOTAL = demos/cli/05/Cargo.toml

gate: lint hygiene coverage contracts supply-chain comply demos

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo fmt --manifest-path $(GUARD) --check
	cargo clippy --manifest-path $(GUARD) --all-targets --locked -- -D warnings
	cargo fmt --manifest-path $(CLIENT) --check
	cargo clippy --manifest-path $(CLIENT) --all-targets --locked -- -D warnings
	cargo fmt --manifest-path $(PLATES) --check
	cargo clippy --manifest-path $(PLATES) --all-targets --locked -- -D warnings
	cargo fmt --manifest-path $(TOTAL) --check
	cargo clippy --manifest-path $(TOTAL) --all-targets --locked -- -D warnings

# No key, no home folder and no mail address in any file.
hygiene:
	cargo run -q --locked -p checks -- hygiene

# Every line runs in a test. The old tool has no line target: its answers are held, not its lines.
coverage:
	cargo llvm-cov --workspace --exclude legacy --locked --show-missing-lines --fail-under-lines 100

# Each contract is valid, and each test it names exists and passes.
contracts:
	cargo run -q --locked -p checks -- contracts

supply-chain:
	cargo deny --locked check
	cargo deny --locked --manifest-path $(GUARD) --config deny.toml check
	cargo deny --locked --manifest-path $(CLIENT) --config deny.toml check
	cargo deny --locked --manifest-path $(PLATES) --config deny.toml check

# The index is built new each time: a check on an old one says nothing about this tree.
comply:
	pmat query run --rebuild-index --limit 1
	pmat comply check

# Each demo prints again what is recorded of it.
demos:
	cargo run -q --locked -p checks -- demos
