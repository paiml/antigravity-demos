# One step of a CI job, as a file: `make -f ci.mk step`. No one is there to answer a question.
# It holds no secret. The machine that runs it must be logged in; if not, agy fails, and so does this.
AGY ?= agy
CHECK ?= check
LIMIT ?= 5m

.PHONY: step
step:
	$(AGY) -p "$$(cat prompt.txt)" --settings ./ci-settings.json --print-timeout $(LIMIT) \
		--output-format json > answer.json 2> notices.txt
	$(CHECK) ended answer.json
	git diff --exit-code --name-only --relative -- . ':!src/lib.rs'
	git ls-files --others --exclude-standard > others.tmp
	! grep . others.tmp
	cargo test --locked --test total
