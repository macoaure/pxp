.DEFAULT_GOAL := help

.PHONY: help code\:build code\:check test\:run test\:list test\:list\:json test\:coverage code\:fmt code\:fmt\:check code\:lint docs\:build docs\:serve ci clean

help: ## Show available commands
	@awk ' \
	/##/ { \
		split($$0, line, "##"); target = line[1]; sub(/: .*/, "", target); gsub(/\\:/, ":", target); \
		if (target !~ /^[[:alnum:]_-]+(:[[:alnum:]_-]+)*$$/) next; \
		if (index(target, ":")) { \
			split(target, parts, ":"); group = parts[1]; command = parts[2]; \
			if (!(group in items)) groups[++count] = group; \
			items[group] = items[group] sprintf("    \033[36m%-16s\033[0m %s\n", target, line[2]); \
		} else commands = commands sprintf("  \033[36m%-12s\033[0m %s\n", target, line[2]); \
	} \
	END { \
		printf "Available commands:\n"; \
		if (commands) printf "%s", commands; \
		for (i = 1; i <= count; i++) printf "\033[36m%s\033[0m\n%s", groups[i], items[groups[i]]; \
	}' $(MAKEFILE_LIST)

code\:build: ## Compile the project into build/
	cargo build --all-targets --target-dir build

code\:check: ## Check all targets without producing executables
	cargo check --all-targets --target-dir build

test\:run: ## Run tests and write a JUnit report to build/nextest/ci/
	cargo nextest run --profile ci --target-dir build --no-tests=pass

test\:list: ## List discovered tests in a readable format
	cargo nextest list --target-dir build --verbose --message-format human

test\:list\:json: ## List discovered tests as JSON for tools
	cargo nextest list --target-dir build --message-format json

test\:coverage: ## Generate text, JSON, LCOV, and HTML coverage reports in build/coverage/
	@mkdir -p build/coverage
	CARGO_TARGET_DIR=build cargo llvm-cov --all-targets --no-report
	CARGO_TARGET_DIR=build cargo llvm-cov report --text
	CARGO_TARGET_DIR=build cargo llvm-cov report --json --summary-only --output-path build/coverage/summary.json
	CARGO_TARGET_DIR=build cargo llvm-cov report --lcov --output-path build/coverage/lcov.info
	CARGO_TARGET_DIR=build cargo llvm-cov report --html --output-dir build/coverage

code\:fmt: ## Format Rust source files
	cargo fmt --all

code\:fmt\:check: ## Check Rust formatting without changing files
	cargo fmt --all -- --check

code\:lint: ## Run Clippy and fail on warnings
	cargo clippy --all-targets --target-dir build -- -D warnings

docs\:build: ## Build Rust API documentation
	cargo doc --no-deps --target-dir build

.venv/bin/mkdocs: ## Set up the MkDocs virtual environment
	python3 -m venv .venv
	.venv/bin/pip install mkdocs

docs\:serve: .venv/bin/mkdocs ## Run the MkDocs development server with live reload
	.venv/bin/mkdocs serve

ci: code\:fmt\:check code\:lint test\:run test\:coverage ## Run formatting, lint, tests, and coverage

clean: ## Remove generated build files
	cargo clean --target-dir build
	@mkdir -p build
	@touch build/.gitkeep
