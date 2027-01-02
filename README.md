# FangPlanet

A tiny planet to fly round, land on and walk about on. It is a ball of 6 km radius, made out of one number while you fly, from orbit down to between the blades of grass without a loading screen. It is the moon of a gas giant you can dive into, and there is a second,
airless moon to land on.

![The ship between the gas giant and the planet](docs/giant.jpg)

No game engine, no asset files: every mountain, tree, cloud and seam of the ship is made by code, in Rust, on top of [FangEngine](https://github.com/Amir-BK/FangEngine)'s Vulkan renderer. There is nothing to win. It is a place to look at.

| | |
|---|---|
| ![A lake in an old crater](docs/crater.jpg) | ![A waterfall](docs/fall.jpg) |
| Craters, old and worn or young and sharp, some with lakes | Rivers that run to the sea, and fall where the land does |
| ![Out on the grass](docs/walk.jpg) | ![The ship's lounge](docs/aboard.jpg) |
| Get up, go down the ramp and take a walk | The ship has an inside, also in flight |
| ![A mountain worn by water](docs/mount.jpg) | ![A thunderstorm from afar](docs/storm.jpg) |
| Mountains that rain has worn down | Storms you can see from orbit and get wet in |
| ![Surf on a beach](docs/surf.jpg) | ![The second moon](docs/moon.jpg) |
| A sea with swell and surf | The second moon, with the giant over its horizon |

## Build it

You need [Rust through rustup](https://rustup.rs), a graphics card with Vulkan and its current driver. There is no cargo project and nothing else is downloaded: the script calls `rustc` for each folder. It takes a minute or two.

**Windows**

```
git clone https://github.com/Amir-BK/FangPlanet
cd FangPlanet
rustup toolchain install nightly-2026-08-15-x86_64-pc-windows-gnu --profile minimal
build.cmd
build\planet.exe
```

That toolchain brings its own linker, so Visual Studio is not needed.

**Linux**

```
sudo apt install gcc libvulkan1 libxcb1
git clone https://github.com/Amir-BK/FangPlanet
cd FangPlanet
./build.sh
build/planet
```

It opens an X11 window (XWayland will do). rustup fetches the right compiler by itself, from `rust-toolchain.toml`. From Linux or WSL you can also make the Windows program: `sudo apt install mingw-w64`, then `./build.sh --windows`.

It was made and played on Windows with an NVIDIA RTX 5080. The Linux program is built and its rules are checked, but nobody has played it in a window yet. There is no macOS or browser version.

## Fly it

Click into the window first, so that the mouse steers. `planet --seed 2`, or any other number, is another planet.

| Key | |
|---|---|
| W S | ahead and back |
| A D, mouse | turn |
| Q E | roll; let go near the ground and it comes level again |
| Space, Ctrl | up, down |
| Shift | fast |
| F | get up from the chair, sit down again, lower or raise the ramp |
| C | camera; on foot, through your own eyes or from behind |
| T | the ship flies by itself |
| 1 to 9, R, B | places on the planet, a river, wheat |
| G | the gas giant, its clouds, the second moon, in turn |
| V, O | the next kind of weather; the sun goes on |
| F2 | frames a second; again: what is being streamed; again: neither |
| Tab, F11 | the keys; the whole screen |
| Esc | let go of the mouse, and again to end |
| F8 | say what is wrong |

Let go of everything close to the ground and the ship lands by itself. On foot: W A S D, Shift to run, Space to jump, Ctrl or X to crouch. In deep water you swim.

F8 stops the picture so that you can point at a fault and write a line. That is kept in the folder `FangReports` in your home folder and sent nowhere.

## Pictures and checks without a window

```
build\planet.exe --view waterfall --picture waterfall.png --size 1920 1080
build\planet.exe --pictures some-folder
build\planet.exe --check 3
```

`--help` lists more. What the Windows program prints is seen only after `build.cmd -Console`. `--check` looks at three planets (their land, that rivers arrive, that no lake hangs over a cliff, that deserts are dry), flies the ship at full speed past every place and sets it down, and sends somebody out of the ramp, round the ship and back.

## Where things are

| | |
|---|---|
| [`planet/`](planet) | the planet, the giant, the moons, their shaders and the program |
| [`vela/`](vela/README.md) | the ship, a model made by code |
| [`starship/`](starship/README.md) | the person who walks about in it |
| [`engine/`](engine/README.md) | the parts of FangEngine it is built on |
| [`docs/HOW-IT-WORKS.md`](docs/HOW-IT-WORKS.md) | how the ground, the rivers, the clouds and the rest are made |

After a change to a shader run `bash tools/shaders.sh` on Linux or in WSL (package `glslang-tools`).

## What it does not do

There is no sound and there are no animals. You walk through trees and boulders. Rivers do not carry a swimmer along, and one cannot dive. There are no caves or overhangs. Close to the clouds of the giant their walls are still soft.

## Licence

MIT, see [LICENSE](LICENSE). Some parts are adapted from other open source projects: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
