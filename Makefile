.PHONY: help test test-rust test-frontend test-e2e test-all bench coverage clean install dev build

# Default target
help:
	@echo "AI Dev Studio - Development Commands"
	@echo ""
	@echo "Testing:"
	@echo "  make test          - Run all tests (Rust + Frontend)"
	@echo "  make test-rust     - Run Rust tests only"
	@echo "  make test-frontend - Run frontend tests only"
	@echo "  make test-e2e      - Run E2E tests only"
	@echo "  make test-all      - Run complete test suite (includes E2E)"
	@echo "  make bench         - Run performance benchmarks"
	@echo "  make coverage      - Generate coverage report"
	@echo ""
	@echo "Development:"
	@echo "  make install       - Install dependencies"
	@echo "  make dev           - Start development server"
	@echo "  make build         - Build production app"
	@echo "  make clean         - Clean build artifacts"
	@echo ""
	@echo "Quality:"
	@echo "  make fix           - Auto-fix issues (clippy + format)"
	@echo "  make lint          - Run linters (Rust + Frontend)"
	@echo "  make fmt           - Format code"
	@echo "  make check         - Full checks (lint + type check)"

# Testing
test: test-rust test-frontend

test-rust:
	@echo "Running Rust tests..."
	cd src-tauri && cargo test --all-features

test-frontend:
	@echo "Running frontend tests..."
	npm test -- --run

test-e2e:
	@echo "Running E2E tests..."
	npm run test:e2e

test-all: test-rust test-frontend test-e2e

bench:
	@echo "Running performance benchmarks..."
	cd src-tauri && cargo bench

coverage:
	@echo "Generating coverage report..."
	npm run test:coverage
	@echo "Opening coverage report..."
	open coverage/index.html

# Development
install:
	@echo "Installing dependencies..."
	npm install
	cd src-tauri && cargo fetch

dev:
	@echo "Starting development server..."
	npm run tauri:dev

build:
	@echo "Building production app..."
	npm run tauri:build

clean:
	@echo "Cleaning build artifacts..."
	rm -rf node_modules
	rm -rf src-tauri/target
	rm -rf build
	rm -rf coverage
	rm -rf playwright-report

# Quality - dev-flow compatible
fix:
	@echo "Auto-fixing issues..."
	cd src-tauri && cargo clippy --fix --allow-dirty --allow-staged
	cd src-tauri && cargo fmt
	npx prettier --write .

lint:
	@echo "Running linters..."
	cd src-tauri && cargo clippy -- -D warnings
	npm run check

fmt:
	@echo "Formatting code..."
	cd src-tauri && cargo fmt
	npx prettier --write .

check: lint
	@echo "Running full checks..."
