# SPDX-License-Identifier: Apache-2.0
# Makefile for photo_desc (macOS native/universal, WASM/Spin, and extensible Linux targets)

SHELL := /bin/bash
CARGO ?= cargo
RUSTUP ?= rustup

APP_CLI := photo_desc_cli
APP_BIN_NAME := photo_desc
LIB_SPIN := photo_desc_spin

DIST_DIR := dist

# Host OS and architecture detection
UNAME_S := $(shell uname -s)
UNAME_M := $(shell uname -m)

# Rust target triples — macOS
MACOS_ARM64_TARGET := aarch64-apple-darwin
MACOS_X86_64_TARGET := x86_64-apple-darwin

# Rust target triples — Linux (prepared for native Linux builds or cross/zigbuild extension)
LINUX_X86_64_TARGET := x86_64-unknown-linux-gnu
LINUX_ARM64_TARGET := aarch64-unknown-linux-gnu

# Rust target triple — WebAssembly (Spin / Wasmtime component)
WASM_TARGET ?= wasm32-wasip2

# Determine default macOS host target from uname -m
ifeq ($(UNAME_M),arm64)
  MACOS_HOST_TARGET := $(MACOS_ARM64_TARGET)
  MACOS_HOST_ARCH := arm64
else
  MACOS_HOST_TARGET := $(MACOS_X86_64_TARGET)
  MACOS_HOST_ARCH := x86_64
endif

# Determine default Linux host target from uname -m
ifeq ($(UNAME_M),aarch64)
  LINUX_HOST_TARGET := $(LINUX_ARM64_TARGET)
  LINUX_HOST_ARCH := arm64
else ifeq ($(UNAME_M),arm64)
  LINUX_HOST_TARGET := $(LINUX_ARM64_TARGET)
  LINUX_HOST_ARCH := arm64
else
  LINUX_HOST_TARGET := $(LINUX_X86_64_TARGET)
  LINUX_HOST_ARCH := x86_64
endif

.PHONY: all help build build-macos build-macos-arm64 build-macos-x86_64 build-macos-universal \
        build-wasm build-linux build-linux-x86_64 build-linux-arm64 test sdd clean

## Default target: build all binaries for the current host OS (macOS or Linux) plus WASM component
all: build build-wasm

## Build release binaries for the detected host OS
build:
ifeq ($(UNAME_S),Darwin)
	@$(MAKE) build-macos
else ifeq ($(UNAME_S),Linux)
	@$(MAKE) build-linux
else
	$(error Unsupported host OS '$(UNAME_S)'. Use explicit target such as build-macos or build-linux)
endif

# ==============================================================================
# macOS Targets
# ==============================================================================

## Build all release binaries for the current macOS architecture
build-macos:
ifeq ($(MACOS_HOST_ARCH),arm64)
	@$(MAKE) build-macos-arm64
else
	@$(MAKE) build-macos-x86_64
endif

## Build macOS Apple Silicon (aarch64-apple-darwin) binaries
build-macos-arm64:
	@echo "==> Building macOS arm64 ($(MACOS_ARM64_TARGET)) release binaries..."
	$(CARGO) build --release --workspace --target $(MACOS_ARM64_TARGET)
	@mkdir -p $(DIST_DIR)/macos-arm64
	@cp target/$(MACOS_ARM64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/macos-arm64/$(APP_CLI)
	@cp target/$(MACOS_ARM64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/macos-arm64/$(APP_BIN_NAME)
	@cp target/$(MACOS_ARM64_TARGET)/release/lib$(LIB_SPIN).dylib $(DIST_DIR)/macos-arm64/lib$(LIB_SPIN).dylib
	@echo "==> Staged macOS arm64 binaries in $(DIST_DIR)/macos-arm64/"

## Build macOS Intel (x86_64-apple-darwin) binaries
build-macos-x86_64:
	@echo "==> Building macOS x86_64 ($(MACOS_X86_64_TARGET)) release binaries..."
	$(RUSTUP) target add $(MACOS_X86_64_TARGET)
	$(CARGO) build --release --workspace --target $(MACOS_X86_64_TARGET)
	@mkdir -p $(DIST_DIR)/macos-x86_64
	@cp target/$(MACOS_X86_64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/macos-x86_64/$(APP_CLI)
	@cp target/$(MACOS_X86_64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/macos-x86_64/$(APP_BIN_NAME)
	@cp target/$(MACOS_X86_64_TARGET)/release/lib$(LIB_SPIN).dylib $(DIST_DIR)/macos-x86_64/lib$(LIB_SPIN).dylib
	@echo "==> Staged macOS x86_64 binaries in $(DIST_DIR)/macos-x86_64/"

## Build macOS Universal 2 (arm64 + x86_64) binaries via lipo
build-macos-universal: build-macos-arm64 build-macos-x86_64
	@echo "==> Creating macOS Universal 2 binaries via lipo..."
	@mkdir -p $(DIST_DIR)/macos-universal
	lipo -create \
		target/$(MACOS_ARM64_TARGET)/release/$(APP_CLI) \
		target/$(MACOS_X86_64_TARGET)/release/$(APP_CLI) \
		-output $(DIST_DIR)/macos-universal/$(APP_CLI)
	@cp $(DIST_DIR)/macos-universal/$(APP_CLI) $(DIST_DIR)/macos-universal/$(APP_BIN_NAME)
	lipo -create \
		target/$(MACOS_ARM64_TARGET)/release/lib$(LIB_SPIN).dylib \
		target/$(MACOS_X86_64_TARGET)/release/lib$(LIB_SPIN).dylib \
		-output $(DIST_DIR)/macos-universal/lib$(LIB_SPIN).dylib
	@echo "==> Staged macOS Universal 2 binaries in $(DIST_DIR)/macos-universal/"

# ==============================================================================
# WebAssembly (Spin / Wasmtime) Target
# ==============================================================================

## Build the Spin/Wasmtime WebAssembly component (photo_desc_spin)
build-wasm:
	@echo "==> Building WebAssembly component ($(WASM_TARGET))..."
	$(CARGO) build --release -p $(LIB_SPIN) --target $(WASM_TARGET)
	@mkdir -p $(DIST_DIR)/wasm
	@cp target/$(WASM_TARGET)/release/$(LIB_SPIN).wasm $(DIST_DIR)/wasm/$(LIB_SPIN).wasm
	@echo "==> Staged WASM component in $(DIST_DIR)/wasm/$(LIB_SPIN).wasm"

# ==============================================================================
# Linux Targets (Extension Hook for Native Linux or Cross-Compilation)
# ==============================================================================
# Override CARGO_LINUX_BUILD (e.g. `make build-linux-x86_64 CARGO_LINUX_BUILD="cargo zigbuild"`)
# when cross-compiling from macOS to Linux.
CARGO_LINUX_BUILD ?= $(CARGO) build

## Build all release binaries for the current Linux architecture
build-linux:
ifeq ($(LINUX_HOST_ARCH),arm64)
	@$(MAKE) build-linux-arm64
else
	@$(MAKE) build-linux-x86_64
endif

## Build Linux x86_64 (x86_64-unknown-linux-gnu) binaries
build-linux-x86_64:
	@echo "==> Building Linux x86_64 ($(LINUX_X86_64_TARGET)) release binaries..."
	$(CARGO_LINUX_BUILD) --release --workspace --target $(LINUX_X86_64_TARGET)
	@mkdir -p $(DIST_DIR)/linux-x86_64
	@cp target/$(LINUX_X86_64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/linux-x86_64/$(APP_CLI)
	@cp target/$(LINUX_X86_64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/linux-x86_64/$(APP_BIN_NAME)
	@cp target/$(LINUX_X86_64_TARGET)/release/lib$(LIB_SPIN).so $(DIST_DIR)/linux-x86_64/lib$(LIB_SPIN).so
	@echo "==> Staged Linux x86_64 binaries in $(DIST_DIR)/linux-x86_64/"

## Build Linux arm64 (aarch64-unknown-linux-gnu) binaries
build-linux-arm64:
	@echo "==> Building Linux arm64 ($(LINUX_ARM64_TARGET)) release binaries..."
	$(CARGO_LINUX_BUILD) --release --workspace --target $(LINUX_ARM64_TARGET)
	@mkdir -p $(DIST_DIR)/linux-arm64
	@cp target/$(LINUX_ARM64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/linux-arm64/$(APP_CLI)
	@cp target/$(LINUX_ARM64_TARGET)/release/$(APP_CLI) $(DIST_DIR)/linux-arm64/$(APP_BIN_NAME)
	@cp target/$(LINUX_ARM64_TARGET)/release/lib$(LIB_SPIN).so $(DIST_DIR)/linux-arm64/lib$(LIB_SPIN).so
	@echo "==> Staged Linux arm64 binaries in $(DIST_DIR)/linux-arm64/"

# ==============================================================================
# Verification & Housekeeping
# ==============================================================================

## Run all unit and integration tests across the workspace
test:
	$(CARGO) test --workspace

## Run Spec-Driven Development (SDD) lint and pre-merge gate
sdd:
	sdd lint
	sdd gate pre-merge

## Remove build artifacts (target/ and dist/)
clean:
	$(CARGO) clean
	rm -rf $(DIST_DIR)

## Display available make targets
help:
	@echo "Usage: make [target]"
	@echo ""
	@echo "Build Targets (macOS):"
	@echo "  all                   Build host OS release binaries + WASM component"
	@echo "  build                 Build release binaries for detected host OS ($(UNAME_S)/$(UNAME_M))"
	@echo "  build-macos           Build macOS release binaries for current architecture ($(MACOS_HOST_ARCH))"
	@echo "  build-macos-arm64     Build macOS Apple Silicon (aarch64-apple-darwin) binaries into dist/macos-arm64/"
	@echo "  build-macos-x86_64    Build macOS Intel (x86_64-apple-darwin) binaries into dist/macos-x86_64/"
	@echo "  build-macos-universal Build macOS Universal 2 (arm64 + x86_64) binaries via lipo into dist/macos-universal/"
	@echo ""
	@echo "Build Targets (WebAssembly / Spin):"
	@echo "  build-wasm            Build photo_desc_spin for $(WASM_TARGET) into dist/wasm/"
	@echo ""
	@echo "Build Targets (Linux — prepared for native Linux or cargo-zigbuild/cross):"
	@echo "  build-linux           Build Linux release binaries for current architecture"
	@echo "  build-linux-x86_64    Build Linux x86_64 (x86_64-unknown-linux-gnu) binaries into dist/linux-x86_64/"
	@echo "  build-linux-arm64     Build Linux arm64 (aarch64-unknown-linux-gnu) binaries into dist/linux-arm64/"
	@echo ""
	@echo "Quality & Maintenance:"
	@echo "  test                  Run cargo test across the workspace"
	@echo "  sdd                   Run sdd lint and sdd gate pre-merge"
	@echo "  clean                 Remove target/ and dist/ directories"
