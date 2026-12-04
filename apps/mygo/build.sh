#!/bin/sh
# Builds the MyGo app for the bench host (linux/amd64) into target/release/.
#
# MyGo is pure Go (it loads GTK 3 with purego at run time, no cgo), so this cross-compiles
# from any OS. The flags are those of `mygo build` (cmd/mygo/build.go: -trimpath, the
# production stamp, the mygo_nodownload and mygo_noinspector tags) without `-s -w`, so the
# binary keeps its symbols for profiling, as the Cargo apps keep debug info.
#
# GTK takes the Wayland app id from the executable's name, so the binary is
# target/release/gui-bench.mygo and target/release/mygo-bench is a link to it.
#
# Needs Go 1.27.3 or later (go.mod); an older `go` fetches that toolchain itself.
set -eu
cd "$(dirname "$0")"

# The toolchain download needs the checksum database; keep it on even where it is turned off.
if [ "$(GOTOOLCHAIN=local go env GOSUMDB)" = "off" ]; then
	export GOSUMDB=sum.golang.org
fi
export GOTOOLCHAIN="${GOTOOLCHAIN:-auto}"

out=target/release
mkdir -p "$out"
GOOS="${GOOS:-linux}" GOARCH="${GOARCH:-amd64}" CGO_ENABLED=0 go build \
	-trimpath \
	-ldflags "-X github.com/egoist/mygo.production=1" \
	-tags mygo_nodownload,mygo_noinspector \
	-o "$out/gui-bench.mygo" .
ln -sf gui-bench.mygo "$out/mygo-bench"
echo "built $out/mygo-bench -> gui-bench.mygo"
