#!/bin/bash
# The ship of the tiny planet (vela/), looked at and checked without a graphics card. Run on Linux (WSL):
#   bash tools/vela.sh check                          no faces that would flicker, none inside out (10 s)
#   bash tools/vela.sh links                          the legs, ramp and doors over all their travel (10 s)
#   bash tools/vela.sh picture OUT.ppm front          a picture (views and options: vela/look/main.rs)
#   bash tools/vela.sh sheet OUT.ppm front side top   several, one beside the other, two or three in a row (an option such as clay or state=open is for all)
[ "$1" = "--help" ] && { sed -n '2,6p' "$0"; exit 0; }
set -e
cd "$(dirname "$0")/.."
O=build/vela; mkdir -p $O
F="--edition 2021 -O -D warnings -L dependency=$O"
newer() { [ ! -f "$1" ] || [ -n "$(find "${@:2}" -newer "$1" | head -1)" ]; }
if newer $O/libfang.rlib engine/fang/src; then rustc $F -A dead_code --crate-type rlib --crate-name fang -o $O/libfang.rlib engine/fang/src/lib.rs; fi
if newer $O/libvela.rlib vela/src $O/libfang.rlib; then rustc $F -A dead_code --crate-type rlib --crate-name vela --extern fang=$O/libfang.rlib -o $O/libvela.rlib vela/src/lib.rs; fi
if newer $O/look vela/look $O/libvela.rlib; then rustc $F --extern fang=$O/libfang.rlib --extern vela=$O/libvela.rlib -o $O/look vela/look/main.rs; fi
[ "$1" = sheet ] || exec $O/look "$@"
out=$2; shift 2
views=(); rest=()
for a in "$@"; do case "$a" in clay) rest+=(clay) ;; state=*) rest+=(state "${a#state=}") ;; *) views+=("$a") ;; esac; done
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
i=10; for v in "${views[@]}"; do $O/look picture "$T/$i.ppm" "$v" 800 450 "${rest[@]}" & i=$((i + 1)); done; wait
python3 - "$out" "$T" <<'P'
import glob, sys
pics = []
for p in sorted(glob.glob(sys.argv[2] + "/*.ppm")):
    d = open(p, "rb").read().split(b"\n", 3)
    w, h = map(int, d[1].split())
    pics.append((w, h, d[3]))
w, h = pics[0][:2]; cols = min(len(pics), 2 if len(pics) < 5 else 3); rows = (len(pics) + cols - 1) // cols
out = bytearray(b"\x20" * (w * cols * h * rows * 3))
for k, (_, _, d) in enumerate(pics):
    x, y = k % cols * w, k // cols * h
    for r in range(h):
        at = ((y + r) * w * cols + x) * 3
        out[at:at + w * 3] = d[r * w * 3:(r + 1) * w * 3]
open(sys.argv[1], "wb").write(b"P6\n%d %d\n255\n" % (w * cols, h * rows) + out)
P
