#!/bin/sh
# Builds the release binary of the Qt Quick app into target/release/qt-bench, against the Qt 6
# of the host (6.5 or later: Qt Base, Qt Declarative, and Qt Wayland to run on Wayland), and
# runs the data test.
set -eu
cd "$(dirname "$0")"
cmake -S . -B target/build -DCMAKE_BUILD_TYPE=Release
cmake --build target/build --parallel
mkdir -p target/release
install -m 755 target/build/qt-bench target/release/qt-bench
ctest --test-dir target/build --output-on-failure
