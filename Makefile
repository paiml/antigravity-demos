# `make gate` is the definition of done.
.PHONY: gate lint coverage supply-chain

gate: lint coverage supply-chain

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings

# Every line of every crate runs in a test.
coverage:
	cargo llvm-cov --workspace --locked --fail-under-lines 100

supply-chain:
	cargo deny --locked check

