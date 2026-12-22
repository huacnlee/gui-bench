#!/bin/sh
# Builds the NSGo TSX app for the host into target/release/.
#
# The TSX plugin of go.mod's `tool` lines compiles App.tsx and src/*.tsx into the app's build, so
# the build goes through `go tool nsgo build`, as `nsgo build` does, without installers. On Linux
# the result is `target/gui-bench-<version>-linux_<arch>/gui-bench`, named by nsgo.yaml. On macOS
# it is the signed `gui-bench.app` bundle NSGo's docs use.
#
# GTK takes the Wayland app id from the executable's name, so on Linux the binary is copied to
# target/release/gui-bench.nsgotsx and target/release/nsgo-tsx-bench is a link to it. On macOS
# target/release/nsgo-tsx-bench is a launcher that execs the bundle's executable.
#
# Needs Go 1.27.5 or later (go.mod).
set -eu
cd "$(dirname "$0")"

if [ "$(GOTOOLCHAIN=local go env GOSUMDB)" = "off" ]; then
	export GOSUMDB=sum.golang.org
fi
export GOTOOLCHAIN="${GOTOOLCHAIN:-auto}"

case "$(go env GOOS)/$(go env GOARCH)" in
	linux/amd64) target=linux_x64 ;;
	linux/arm64) target=linux_arm64 ;;
	darwin/arm64) target=macos_arm64 ;;
	darwin/amd64) target=macos_x64 ;;
	*) echo "unsupported host $(go env GOOS)/$(go env GOARCH)" >&2; exit 1 ;;
esac

rm -rf target/gui-bench-*
go tool nsgo build -target "$target"

out=target/release
mkdir -p "$out"
if [ "$(go env GOOS)" = darwin ]; then
	app=$(cd "$(dirname target/gui-bench-*-"$target"/gui-bench.app)" && pwd)/gui-bench.app
	printf '#!/bin/sh\nexec "%s" "$@"\n' "$app/Contents/MacOS/gui-bench" > "$out/nsgo-tsx-bench"
	chmod +x "$out/nsgo-tsx-bench"
	echo "built $out/nsgo-tsx-bench -> $app"
else
	cp target/gui-bench-*-"$target"/gui-bench "$out/gui-bench.nsgotsx"
	ln -sf gui-bench.nsgotsx "$out/nsgo-tsx-bench"
	echo "built $out/nsgo-tsx-bench -> gui-bench.nsgotsx"
fi
