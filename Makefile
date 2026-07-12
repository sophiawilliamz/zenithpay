.PHONY: all build test fmt fmt-check lint clean

all: build test

build:
	stellar contract build

test:
	cargo test

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

lint:
	cargo clippy --all-targets --all-features -- -D warnings

clean:
	cargo clean
