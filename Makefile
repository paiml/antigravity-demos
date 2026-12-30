# `make gate` is the definition of done.
.PHONY: gate lint hygiene coverage contracts supply-chain comply

gate: lint hygiene coverage contracts supply-chain comply

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings

# No key, no home folder and no mail address in any file.
hygiene:
	cargo run -q --locked -p checks -- hygiene

# Every line of every crate runs in a test.
coverage:
	cargo llvm-cov --workspace --locked --fail-under-lines 100

# Each contract is valid, and each test it names exists and passes.
contracts:
	cargo run -q --locked -p checks -- contracts

supply-chain:
	cargo deny --locked check


# The index is built new each time: a check on an old one says nothing about this tree.
comply:
	pmat query run --rebuild-index --limit 1 > target/index.log
	pmat comply check
