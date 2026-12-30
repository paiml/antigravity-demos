# The old tool with the tests that the session before this one wrote.
include demos/refactor/02/start.mk

.PHONY: start-03
start-03: start-02
	mkdir -p "$(TO)"/legacy/tests
	cp demos/refactor/02/pins.rs "$(TO)"/legacy/tests/
