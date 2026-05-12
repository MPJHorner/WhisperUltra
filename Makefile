# Whisper Ultra — common developer tasks.
# Run `make` (or `make help`) for the full list.

.DEFAULT_GOAL := help

CARGO       ?= $(shell command -v cargo 2>/dev/null || echo $(HOME)/.cargo/bin/cargo)
BIN         ?= whisper-ultra
HOST_TRIPLE := $(shell rustc -vV | awk '/host:/ { print $$2 }')
HOST_APP    := target/$(HOST_TRIPLE)/release/WhisperUltra.app

.PHONY: help
help: ## Show this help
	@awk 'BEGIN {FS = ":.*##"; printf "Targets:\n"} /^[a-zA-Z0-9_-]+:.*##/ {printf "  \033[36m%-18s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

# ---- iteration ----

.PHONY: run
run: ## Run via cargo (debug build, no .app shell). Fastest iteration.
	$(CARGO) run

.PHONY: launch
launch: app ## Build the .app and open it (the real Mac install experience)
	open $(HOST_APP)

.PHONY: build
build: ## Debug build
	$(CARGO) build

.PHONY: release
release: ## Optimised release build (bare binary, no .app)
	$(CARGO) build --release

# ---- gates ----

.PHONY: test
test: ## Run unit + integration tests
	$(CARGO) test --all-features

.PHONY: fmt
fmt: ## Format code
	$(CARGO) fmt --all

.PHONY: fmt-check
fmt-check: ## Verify formatting (CI parity)
	$(CARGO) fmt --all -- --check

.PHONY: clippy
clippy: ## Run clippy with -D warnings
	$(CARGO) clippy --all-targets --all-features -- -D warnings

.PHONY: lint
lint: fmt-check clippy ## fmt-check + clippy (what CI runs)

.PHONY: check
check: lint test ## Lint + test — full pre-commit gate

.PHONY: clean
clean: ## Remove build artifacts (preserves icon/AppIcon.icns)
	$(CARGO) clean

# ---- macOS bundling ----

icon/AppIcon.icns: icon/icon.svg
	$(CARGO) run --bin icon-gen --features icon-tool
	iconutil -c icns icon/AppIcon.iconset -o $@

.PHONY: icon
icon: icon/AppIcon.icns ## Rasterise icon/icon.svg -> icon/AppIcon.icns

.PHONY: screenshot
screenshot: ## Rasterise docs/screenshot-hud.svg -> docs/screenshot-hud.png (+ site/static)
	$(CARGO) run --bin screenshot-gen --features icon-tool
	cp docs/screenshot-hud.png site/static/screenshot-hud.png

.PHONY: app
app: icon/AppIcon.icns ## Build WhisperUltra.app for the host architecture
	./mac/build-app.sh

.PHONY: app-arm
app-arm: icon/AppIcon.icns ## Build WhisperUltra.app for Apple Silicon
	./mac/build-app.sh aarch64-apple-darwin

.PHONY: app-x86
app-x86: icon/AppIcon.icns ## Build WhisperUltra.app for Intel Macs
	./mac/build-app.sh x86_64-apple-darwin

.PHONY: app-universal
app-universal: icon/AppIcon.icns ## Universal WhisperUltra.app (Intel + Apple Silicon)
	./mac/build-app-universal.sh

.PHONY: dmg
dmg: app ## Package the host-arch .app into a DMG
	./mac/build-dmg.sh

.PHONY: dmg-arm
dmg-arm: app-arm ## Package the Apple Silicon .app into a DMG
	./mac/build-dmg.sh aarch64-apple-darwin

.PHONY: dmg-x86
dmg-x86: app-x86 ## Package the Intel .app into a DMG
	./mac/build-dmg.sh x86_64-apple-darwin

# ---- site ----

.PHONY: site
site: ## Build the docs site into site/dist
	cd site && npm ci && npm run build

.PHONY: site-dev
site-dev: ## Build + serve the docs site on :4173
	cd site && npm ci && npm run build && python3 -m http.server 4173 -d dist
