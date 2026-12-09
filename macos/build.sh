#!/bin/sh
# Builds the macOS measuring tool and the empty-window reference into macos/target/.
set -e
cd "$(dirname "$0")" && mkdir -p target
swiftc -O macbench.swift -o target/macbench
swiftc -O empty-window.swift -o target/empty-window
