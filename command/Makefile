# The same actions for the terminal: make -C command build
.DEFAULT_GOAL := help
CARGO ?= cargo
export CARGO
ifeq ($(OS),Windows_NT)
PYTHON ?= python
else
PYTHON ?= python3
endif
ACTIONS := help doctor setup dev cli build local run start universal check test lint fmt fmt-check
.PHONY: $(ACTIONS) release download icons
$(ACTIONS):
	"$(PYTHON)" ../tools/project.py $@
release:
	"$(PYTHON)" ../tools/release.py bump $(VERSION)
download:
	"$(PYTHON)" ../tools/github_files.py
icons:
	node ../tools/generate-icons.mjs
