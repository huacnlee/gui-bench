#!/bin/sh
# Builds the NSGo app for the host into target/release/.
#
# `go tool nsgo build` makes a release build: it sets NSGo's release tags and identity flags and
# embeds the app's resources. On Linux it writes a plain executable; on macOS it writes the signed
# `gui-bench.app` bundle NSGo's docs use.
#
# GTK takes the Wayland app id from the executable's name, so on Linux the binary is copied to
# target/release/gui-bench.nsgo and target/release/nsgo-bench is a link to it. On macOS
# target/release/nsgo-bench is a launcher that execs the bundle's executable.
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
	printf '#!/bin/sh\nexec "%s" "$@"\n' "$app/Contents/MacOS/gui-bench" > "$out/nsgo-bench"
	chmod +x "$out/nsgo-bench"
	echo "built $out/nsgo-bench -> $app"
else
	cp target/gui-bench-*-"$target"/gui-bench "$out/gui-bench.nsgo"
	ln -sf gui-bench.nsgo "$out/nsgo-bench"
	echo "built $out/nsgo-bench -> gui-bench.nsgo"
fi
