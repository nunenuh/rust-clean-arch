# Tasks for rust-clean-arch. `make help` lists them.
SHELL := /bin/bash
.DEFAULT_GOAL := help

COMPOSE      := docker compose -p rust-clean-arch
TEST_PSQL_URL ?= postgres://app:app@127.0.0.1:55488/postgres
IMAGE        ?= rust-clean-arch:local

.PHONY: help db-up db-down run migrate test test-db lint fmt docker-build up down new-module test-new-module

help: ## List tasks
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-13s %s\n", $$1, $$2}'

db-up: ## Start local Postgres (127.0.0.1:55488)
	$(COMPOSE) up -d --wait psql

db-down: ## Stop Postgres (data is kept)
	$(COMPOSE) down

run: ## Run the HTTP server from source (reads .env)
	cargo run -- serve

migrate: ## Apply migrations from source
	cargo run -- migrate

test: ## All tests; Postgres tests skip
	cargo test --workspace

test-db: ## All tests including Postgres (needs db-up)
	TEST_PSQL_URL=$(TEST_PSQL_URL) cargo test --workspace

lint: ## fmt check, clippy -D warnings, layer check
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings
	./scripts/check-layers.sh

fmt: ## Format code
	cargo fmt --all

new-module: ## Make a Standard module: make new-module NAME=note [PLURAL=notes]
	@test -n "$(NAME)" || { echo "usage: make new-module NAME=note [PLURAL=notes]"; exit 1; }
	./scripts/new-module.sh $(NAME) $(PLURAL)

test-new-module: ## Generate modules in a temp copy and run lint + tests there
	TEST_PSQL_URL=$(TEST_PSQL_URL) ./scripts/test-new-module.sh

docker-build: ## Build the production image
	docker build -t $(IMAGE) .

up: ## Postgres + migrate + app + worker in Docker (needs JWT__SECRET in .env)
	$(COMPOSE) --profile app up -d --build --wait app worker

down: ## Stop the Docker app and Postgres
	$(COMPOSE) --profile app down
