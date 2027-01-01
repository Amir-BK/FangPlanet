# How the planet works

Everything is made when the program starts or while one flies: there is no file of terrain, trees, rocks or pictures.

## What of FangWorld is in it

| | From FangWorld | Its own |
|---|---|---|
| Trees | the shapes, bark and leaves of all eight species (`worldlib`'s `eztree.rs`), their colours, the outlines of the far ones, and the engine's lists of trees (`grove_load`) | which grows where; the shader, because up is another way at each place |
| Plants | flowers, ferns, reeds, shrubs, dry tufts (`groundcover.rs`) | likewise |
| Stones and pebbles | nothing | made for here (`rocks.rs`, `rock_thing.*`) |
| Grass and wheat | nothing | made for here (`fields.rs`, `blade.vert`): 960 blades to a patch of 1.5 m, each a curve that its weight, the gusts and the ship over it bend; with the distance fewer and wider ones, out to 240 m, where the ground goes on in the same colour; who walks through leaves a trail that rises again over four minutes (`trail.rs`) |
| Weather | its spells, winds, gusts, wetness, lying snow, lightning and the storm's dark (`worldgen`'s `weather.rs`) | where it is: a map of clouds, storms and rain over the whole ball (`planet/src/clouds.rs`); drops and flakes |
| Rivers and lakes | the method, the heap and how wide a river gets (`islerivers.rs`) | the same worked out over the six faces of a cube (`planet/src/waters.rs`), the ledges they fall over, and the water itself (`planet/src/rivers.rs`) |
| The person | FangWorld's player (`character.rs`, `motion.rs`: its clothes, paces, weight, leaning and turning, feet on the ground, jump, seat) and its spring arm behind it, through `starship`'s `pilot.rs` | the flat frame that goes along with them over the ball, and what is ground and wall there (`planet/src/person.rs`); `planet --walk DIR` keeps pictures of a scripted walk |
| Renderer, window, text, maths | `fangvk`, `rattlib`, `fang` | the painters' shaders |
| The sea's glint and mirror | nothing: the sums of `planet/shaders/shine.glsl` are adapted from [Swash](../THIRD-PARTY-NOTICES.md) | the waves, the surf and the foam |
| Mountains, clouds, air, shadows | nothing: FangWorld's are made for flat ground and for one sun and one up | all of it, and simpler: a tree's shade is a dark patch on the ground |

## Part by part

- **The ground is a function** (`planet/src/ground.rs`): seed and direction in, height and kind of land out, with nothing kept but what water did to it, the worn land and the rivers and lakes, which is worked out once at the start (1.5 seconds on a fast processor). It goes through the planet's history in order: continents,
  hills, ranges and tablelands; old craters; the wearing down of all that, and the smallest gullies and crags in it; young craters, which cover the gullies; dunes; rivers. That order is why an old crater looks old.
- **The land is worn down** (`planet/src/worn.rs`): over the whole ball the rain runs together, and where much of it runs steeply it cuts deep, while the land rises; 60 steps on a map with 37 m to a cell, then 16 on one with 18 m. That gives
  ridges that branch and valleys that lead into each other down to the sea. All threads work on it, and the result does not depend on how many there are. What is kept is how much lower each cell got, and whether it is a hollow or a ridge: `ground.frag` puts
  scree and green into the hollows and bare rock on the ridges, and snow lies on ledges and not on walls.
- **The gullies** finer than that map are not a simulation of water. Waves that run down the slope are added to the slope, cell by cell, in finer and finer steps, so each spot can be worked out alone.
- **Squares** (`planet/src/stream.rs`, `planet/src/patch.rs`): each face of a cube, blown up to a ball, is halved again and again where the eye is near, 7 times at most: 74 m squares with a corner every 2.3 m.
  Threads make them, at most 10 a frame go to the card, and a square stays until its four quarters are there; then it gives way to them dot by dot.
- **Trees** stand as FangWorld's in the two finest levels, up to some 400 m from the eye, with fewer leaves the further off they are; beyond that squares carry the outlines of their crowns.
- **Clouds** (`planet/src/clouds.rs`, `planet/shaders/clouds.glsl`) have a body: a ray walks through them, from orbit as from among them, so one flies round them, between them and into them. One map made at the start says where they are, how high they tower,
  where it storms and where it rains, and it turns with the winds. Shaders and program read the same one: the storm one sees from space, dark below and lit by its lightning, is the one one gets wet in. Nothing is switched on the way in. From outside one sees the rain fall as streaks on a few upright cylinders round the eye (`clouds.glsl` `falling`);
  on the ship the drops burst where they strike it, in flight on what is ahead (`planet/src/splash.rs`).
- **Rivers** have water of their own over a bed of stones that one sees through it. Where the land drops away the water does not slide down it: it runs on nearly level, falls over a lip of rock in two curtains, and goes on below in a gorge. Foam lies where it is
  steep or shallow. The place `waterfall` is one of them. The rock under the lip asks the land how high it is above and below the step, and so
  ends in it on both sides. Where two rivers meet, the smaller one swings round into the other's course, or falls into its valley, and a line of foam runs down between them.
  Nobody walks up a fall, and who goes over the edge falls.
- **The sea and the lakes** are a skin of their own over their bed (`planet/src/sea.rs`, `planet/shaders/sea.*`), as level as water is, so a shore is where the two meet and not where a triangle ends. The bed shows through it as dim and as blue as the
  water over it makes it (`planet/shaders/under.glsl`), and so do the person and the ship. The waves (`planet/src/waves.rs`, `planet/shaders/waves.glsl`: one sum in both, so what floats rides what one sees) come from the wind and from a swell, die out in the shallows, and
  come ashore as surf that runs up the beach and leaves foam. A lake runs out over a sill of rock, and up to it the river is as high as the lake. A river ends where it comes into that water (`rivers.rs` `mouth`), though its course is kept to the middle of that water.
- **Swimming**: where it is deeper than about 1.4 m `planet/src/person.rs` has the feet so far under the still water instead of on the bed, and the figure swims as FangWorld's does.
- **The giant** (`planet/shaders/giants.glsl`, `planet/src/giant.rs`, `planet/src/heavens.rs`) is drawn by the sky's shader alone. One map of its cloud tops, colour and height, is read at every distance, so the bands seen from the planet are the very clouds one comes down to.
  9 km below the tops the ship is held.
- **Stones** (`planet/src/rocks.rs`, `planet/shaders/rock_thing.*`): twelve shapes made at the start (blocks, slabs, weathered boulders, ejecta, split rocks), each a ball or box cut by planes and roughened, at three levels of 2352, 588 and 108 triangles.
  They lie in groups of a large one and smaller ones, by cells of a lattice over each face, thicker on crater rims, at the foot of slopes and where something was thrown out; on the planet in the desert and on bare land.
  Their cracks, pits and grain are worked out dot by dot in each stone's own space, and at the foot they take the ground's colour. The place `boulder` is one of them close up, for pictures without the ship (`--view boulder --alone`): under the ship it would go into the ground.
- **The second moon** has a ground of its own (`planet/src/moon.rs`), 3 km in radius: craters of eight sizes and boulders, streamed as the planet's is; no air, no weather, and nothing grows or lives there. From more than 16 km away it is a picture
  in the sky, made from the same craters (`planet/shaders/rock.glsl`; change both together), and gives way to the ground dot by dot. The giant lights what the sun does not.
- **The ship** flies by `planet/src/ship.rs`; `planet/src/vessel.rs` hands the model of `vela` to the card once, and each frame says how its eighty or so moving parts stand. Each leg finds the ground under its own pad and bends as far as it must, and the pad lies as the ground does.
  `ship.frag` has the materials, the lamps, the sun through the windows, and the instruments: a compass rose, a horizon with speed and height, thrust and legs, all of them true. How one walks aboard, and what one bumps into, is `starship`'s.
- **Far from zero:** places are in `f64`, and what goes to the card is relative to the camera.
- **The look** (`planet/shaders/`) is the program's own, handed to `fangvk` as painters ([Meshes with your own shaders](../engine/fangvk/README.md)): air, clouds, sea, sand ripples and layers of rock are worked
  out dot by dot. After a change to a shader run `bash tools/shaders.sh`.
