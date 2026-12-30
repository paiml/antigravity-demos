# The folder in which the session starts: the old tool and nothing else, so that no test and no
# finished answer of this repository can be read there. The check builds the same folder.
TO ?= start

.PHONY: start-02
start-02:
	git init -q "$(TO)"
	mkdir -p "$(TO)"/legacy/src
	cp rust-toolchain.toml .gitignore "$(TO)"/
	sed 's/^members = .*/members = ["legacy"]/' Cargo.toml > "$(TO)"/Cargo.toml
	cp legacy/Cargo.toml "$(TO)"/legacy/
	cp legacy/src/main.rs "$(TO)"/legacy/src/
	cargo generate-lockfile -q --offline --manifest-path "$(TO)"/Cargo.toml
