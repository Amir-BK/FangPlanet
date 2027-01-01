# Vela

The explorer's ship of the [tiny planet](../README.md): 19 m long, one smooth hull between two engines, with a cockpit, a lounge to live in and a hold with a ramp. It is a model made by code, without a file of corners and
without textures, and it knows how its moving parts stand at any moment. Codex Astra designed it; [`SPEC.md`](SPEC.md) is that design with all its measures. It replaces the look of SOLARIS-IX ([`starship`](../starship/README.md)), whose
person, ways about the cabin and collisions the planet still uses: so table, bunk, galley and seats stand where they stood there.

| | |
|---|---|
| Check | `bash tools/vela.sh check`: no two faces in one plane that would flicker, none inside out, in five states (parked, flying, folding, uneven ground, open) |
| Legs, doors, ramp | `bash tools/vela.sh links`: every pin at one place and every telescope inside its tube over the whole travel, the feet on their ground, the folded legs inside their bays |
| A picture without a graphics card | `bash tools/vela.sh picture OUT.ppm front`; several: `sheet OUT.ppm front side top` |
| In the planet, close up | `build/planet.exe --pictures DIR --view landed --watch "-6,0.9,6,-2.2,0.8,2.9,45"` |

## To use it

`vela::parts()` gives the meshes, one for each thing that moves (`Joint`); corners carry a material, a tint and the way of the grain. `vela::gear::pose(joint, &state)` says where a part is: `State` has how far the legs are out, how high the ground is
under each and which way it faces, the ramp, the door, the fans and what the pilot does with the flaps. `vela::solid::words(&parts)` is how far every place is from the nearest fixed part, for shadows and dark corners. What the materials look like is the business
of whoever draws: `planet/shaders/ship.frag`.

## Where it differs from the design

- **More triangles:** about 590,000 where the design has 120,000 to 135,000. The round edges, the legs and the cabin's cushions and seams took them. It is drawn once a frame.
- **Gear doors** shut again round each leg that is out, and the slots they leave are as wide as the leg needs; the main legs' carriage travels 0.60 m, and their folded length is 0.24 m.
- **The lounge's windows** have four straight sides and round corners instead of the design's row of points, which bulged at the corners.
- **Left out:** the sunshade of the roof light, the locker's inside, the pivoting pads under the ramp, and the sliding doors' track.
