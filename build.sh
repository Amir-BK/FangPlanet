#!/bin/bash
# Builds the planet with rustc on Linux (also inside WSL). No cargo and nothing to download: the crates are the folders here.
#   ./build.sh                 build/planet, for this Linux. Needs at run time libvulkan.so.1 and libxcb.so.1
#   ./build.sh --windows       build/planet.exe. Needs the package mingw-w64
#   --console                  (with --windows) a console program, so that one sees what it prints
set -euo pipefail
cd "$(dirname "$0")"
WIN=0 CON=0
for a in "$@"; do case $a in --windows) WIN=1 ;; --console) CON=1 ;; *) sed -n '2,5p' "$0"; exit 2 ;; esac; done
command -v rustc > /dev/null || { echo "rustc not found: install Rust from https://rustup.rs" >&2; exit 1; }
V=$(rustc --version | sed -E 's/^rustc 1\.([0-9]+).*/\1/')
[ "$V" -ge 83 ] || { echo "$(command -v rustc) is $(rustc --version): 1.83 or later is needed (a distribution's own package is often older; https://rustup.rs)" >&2; exit 1; }
if [ $WIN = 1 ]; then
  O=build/windows OUT=build/planet.exe T="--target x86_64-pc-windows-gnu -C target-feature=+crt-static"
  command -v x86_64-w64-mingw32-dlltool > /dev/null || { echo "x86_64-w64-mingw32-dlltool not found: install mingw-w64" >&2; exit 1; }
  mkdir -p $O
  # the import library of vulkan-1.dll, from the names that the bindings use
  { echo "LIBRARY vulkan-1.dll"; echo "EXPORTS"; grep -ohE 'pub fn vk[A-Za-z0-9]+' engine/fangvk/src/sys.rs engine/fangvk/src/win32.rs | awk '{print "  " $3}' | sort -u; } > $O/vulkan-1.def
  x86_64-w64-mingw32-dlltool -d $O/vulkan-1.def -l $O/libvulkan-1.a
  LINK="-C link-arg=-L$O -C link-arg=-lvulkan-1"
  [ $CON = 1 ] || LINK="$LINK -C link-arg=-mwindows"
else
  O=build/linux OUT=build/planet T=""
  mkdir -p $O
  LINK="-C link-arg=-l:libvulkan.so.1 -C link-arg=-l:libxcb.so.1"
fi
# NAME FOLDER NEEDS...
lib() {
  local name=$1 dir=$2 e="" d; shift 2
  for d in "$@"; do e="$e --extern $d=$O/lib$d.rlib"; done
  rustc --edition 2021 -O $T -L dependency=$O -A dead_code --crate-type rlib --crate-name "$name" $e -o "$O/lib$name.rlib" "$dir/src/lib.rs"
}
all() { local p; for p in $(jobs -p); do wait "$p"; done; } # waits for what was started, and fails if any of it did
echo "building (one to three minutes)"
lib fang engine/fang & lib worldgen engine/worldgen & lib gamerules_rs engine/gamerules_rs & all
lib fangvk engine/fangvk fang & lib rattlib engine/rattlib fang & lib flightlib engine/flightlib fang & lib survival engine/survival fang gamerules_rs & lib vela vela fang & all
lib worldlib engine/worldlib fang worldgen flightlib survival
lib starship starship fang fangvk worldlib
E=""; for d in fang fangvk rattlib worldgen worldlib starship vela; do E="$E --extern $d=$O/lib$d.rlib"; done
rustc --edition 2021 -O $T -L dependency=$O $E $LINK -o $OUT.new planet/src/main.rs
mv -f $OUT.new $OUT
echo "commit=$(git rev-parse --short=12 HEAD 2> /dev/null || echo unknown) changed=unknown" > build/planet.build # (what a report says it was made with)
echo "$OUT is ready"
