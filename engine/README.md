# engine

Copies of the crates of [FangEngine](https://github.com/Amir-BK/FangEngine) that the planet is built from, so that this repository builds by itself. From commit `8dc8f038`, with these additions:

- `fangvk`: a program can draw its own meshes with its own shaders (`painter_create`, `painter_create_skin`, `paint_mesh`, `paint_now`), and exact typing for the F8 form;
- `worldlib`: what the person aboard and on a round ground needed of `character.rs`, `motion.rs` and `vault.rs`;
- `fang`: reports of other programs than the game.

`worldlib`, `worldgen`, `flightlib`, `survival` and `gamerules_rs` are the open world game's. The planet uses its trees, plants, weather, river method and figure; the rest is here because those crates are not divided further.
Changes that are not about the planet belong in FangEngine.
