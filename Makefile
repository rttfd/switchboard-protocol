# Switchboard Protocol Makefile

.PHONY: build test clippy fmt check clean

build:
	cargo build

test:
	cargo test

clippy:
	cargo clippy

fmt:
	cargo fmt

# Build + clippy + test
check: clippy test

clean:
	cargo clean
