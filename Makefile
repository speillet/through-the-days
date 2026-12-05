.DEFAULT_GOAL := help

PROFILE ?= release
ifeq ($(PROFILE),release)
BUILD_FLAGS :=
CARGO_PROFILE_FLAG := --release
else ifeq ($(PROFILE),debug)
BUILD_FLAGS := -- --debug
CARGO_PROFILE_FLAG :=
else
$(error PROFILE must be release or debug)
endif

export PATH := $(or $(CARGO_HOME),$(HOME)/.cargo)/bin:$(PATH)
export CARGO_BUILD_JOBS ?= 2
export APPLE_SIGNING_IDENTITY ?= -
export CARGO_TARGET_DIR := $(CURDIR)/target

APP_BUNDLE := $(CARGO_TARGET_DIR)/$(PROFILE)/bundle/macos/Through the Days.app
TERMINAL_PACKAGE := through-the-days-terminal
BINDIR ?= $(HOME)/.local/bin

.PHONY: help setup check build open run dev terminal terminal-dev terminal-acceptance install-terminal

help:
	@printf '%s\n' \
	  'make setup  Install the pinned npm dependencies.' \
	  'make check  Run TypeScript and interface/browser tests with the CI settings.' \
	  'make run    Build and open the macOS app (release by default).' \
	  'make build  Build the macOS app without opening it.' \
	  'make open   Open an existing app bundle without rebuilding.' \
	  'make dev    Start the development app with live reloading.' \
	  '' \
	  'make terminal-dev      Run diary, the terminal journal, on the development journal.' \
	  'make terminal-acceptance  Make a synthetic journal for the manual acceptance of diary.' \
	  'make terminal          Build diary (release by default) without installing it.' \
	  'make install-terminal  Install a release diary in $(BINDIR); it opens your real journal.' \
	  '' \
	  'Use PROFILE=debug with build, open or run for the separate development journal.' \
	  'Development builds use TTD_DATA_DIR when it is set, or the .dev data folder.' \
	  'Quit the app with Command-Q before opening a newly built version.'

setup:
	npm ci

check:
	npm run verify:ui

build:
	npm run build:mac $(BUILD_FLAGS)

open:
	@if [ ! -x "$(APP_BUNDLE)/Contents/MacOS/through-the-days" ]; then \
	  printf '%s\n' 'No $(PROFILE) app bundle found. Run: make build PROFILE=$(PROFILE)' >&2; \
	  exit 1; \
	fi
	open -n "$(APP_BUNDLE)"

run: build
	$(MAKE) --no-print-directory open

dev:
	npm run dev

terminal:
	cargo build -p $(TERMINAL_PACKAGE) --locked $(CARGO_PROFILE_FLAG)

# A development build: it uses TTD_DATA_DIR when set, otherwise the .dev data folder.
terminal-dev:
	cargo run -p $(TERMINAL_PACKAGE) --locked

# A fresh synthetic journal and backup folder in a new temporary folder, for the manual
# acceptance in docs/terminal-acceptance.md. REMEMBER=1 makes the plan remember the passphrase.
terminal-acceptance:
	@printf '%s\n' 'Building the development diary and a synthetic journal; the first build takes a few minutes.'
	@folder="$$(mktemp -d "$${TMPDIR:-/tmp}/diary-acceptance.XXXXXX")" && \
	  cargo build -p $(TERMINAL_PACKAGE) --locked --bin diary --example acceptance_journal && \
	  "$(CARGO_TARGET_DIR)/debug/examples/acceptance_journal" \
	    "$$folder/journal" $(if $(REMEMBER),--remember,) > /dev/null && \
	  cp "$(CARGO_TARGET_DIR)/debug/diary" "$$folder/diary" && \
	  printf '%s\n' \
	    '' \
	    'A synthetic journal is ready. Run this development diary on it with:' \
	    '' \
	    "  TTD_DATA_DIR=\"$$folder/journal/data\" \"$$folder/diary\"" \
	    '' \
	    "Its backups go to $$folder/journal/Backups; the whole folder can go once you are done."

install-terminal:
	@if [ "$(PROFILE)" != "release" ]; then \
	  printf '%s\n' 'install-terminal installs a release build only.' >&2; \
	  exit 1; \
	fi
	cargo build -p $(TERMINAL_PACKAGE) --locked --release
	install -d "$(BINDIR)"
	install -m 0755 "$(CARGO_TARGET_DIR)/release/diary" "$(BINDIR)/diary"
	codesign --force --sign "$(APPLE_SIGNING_IDENTITY)" --identifier com.throughthedays.terminal "$(BINDIR)/diary"
