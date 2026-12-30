# What the session before this one left: rules and printing are apart, the bug is still there.
include demos/refactor/04/start.mk

.PHONY: start-05
start-05: start-04
	git -C "$(TO)" apply "$(abspath demos/refactor/04/split.patch)"
