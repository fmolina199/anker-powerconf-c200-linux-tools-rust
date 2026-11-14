CARGO ?= cargo
CC ?= cc
BUILD_DIR := build
BIN_NAME := anker-powerconf-c200-linux-tools
TARGET_TRIPLE ?=

ifeq ($(TARGET_TRIPLE),)
CARGO_TARGET :=
TARGET_DIR := target/release
else
CARGO_TARGET := --target $(TARGET_TRIPLE)
TARGET_DIR := target/$(TARGET_TRIPLE)/release
endif

RUSTFLAGS := -C linker=$(CC)
export RUSTFLAGS

.PHONY: all test clean

all:
	$(CARGO) build --release $(CARGO_TARGET)
	mkdir -p $(BUILD_DIR)
	cp $(TARGET_DIR)/$(BIN_NAME) $(BUILD_DIR)/$(BIN_NAME)

test:
	$(CARGO) test

clean:
	rm -rf $(BUILD_DIR) target
