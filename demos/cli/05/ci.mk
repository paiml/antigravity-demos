# One step of a CI job, as a file: `make -f ci.mk step`. No one is there to answer a question.
# It holds no secret. The machine that runs it must be logged in; if not, agy fails, and so does this.
AGY ?= agy
CHECK ?= check
LIMIT ?= 5m

# All that git knows, as it is before the agent starts. `make` keeps it; it is in no file.
BEFORE := $(shell git write-tree)
$(if $(BEFORE),,$(error git names no tree to compare with))
# New files that belong to the step or to a build. Every other one is a fault, also an ignored one.
OURS = ':!answer.json' ':!notices.txt' ':!others.tmp' ':!step.tmp' ':!target' \
	':(top,exclude)target' ':(top,exclude)build.log'

.PHONY: step
step:
	$(AGY) -p "$$(cat prompt.txt)" --settings ./ci-settings.json --print-timeout $(LIMIT) \
		--output-format json > answer.json 2> notices.txt
	$(CHECK) ended answer.json
	git diff --exit-code --name-only $(BEFORE) -- :/ ':!src/lib.rs'
	git ls-files --others -- :/ $(OURS) > others.tmp
	! grep . others.tmp
	cargo test --locked --test total -- --test-threads=1
	cargo clippy --locked --all-targets -- -D warnings
	cargo fmt --check
