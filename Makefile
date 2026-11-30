.PHONY: up down test bench eval clippy fmt check clean

# ---------------------------------------------------------------------------
# Infrastructure
# ---------------------------------------------------------------------------

## Start Qdrant + supporting services
up:
	docker compose up -d

## Stop all services
down:
	docker compose down

## Tail server logs
logs:
	docker compose logs -f sentinel-server

# ---------------------------------------------------------------------------
# Development
# ---------------------------------------------------------------------------

## Run all unit tests (no Qdrant required)
test:
	cargo test --workspace --exclude sentinel-index --exclude sentinel-retrieval

## Run all tests including integration (requires `make up` first)
test-integration:
	cargo test --workspace

## Clippy pedantic, all warnings as errors
clippy:
	cargo clippy --workspace -- -D warnings

## Format all code
fmt:
	cargo fmt --all

## Full check: fmt + clippy + test
check: fmt clippy test

## Run criterion benchmarks
bench:
	cargo bench --workspace

# ---------------------------------------------------------------------------
# Eval
# ---------------------------------------------------------------------------

## Run the Python evaluation harness (requires Python 3.11+ and uv)
eval:
	cd eval && uv run python -m harness.runner

## Install Python eval deps
eval-install:
	cd eval && uv pip install -r requirements.txt

# ---------------------------------------------------------------------------
# MCP
# ---------------------------------------------------------------------------

## Run the MCP stdio server (for testing with an MCP client)
mcp:
	cargo run --release -p sentinel-mcp

# ---------------------------------------------------------------------------
# Clean
# ---------------------------------------------------------------------------

clean:
	cargo clean
