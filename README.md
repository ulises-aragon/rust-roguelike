# Roguelike in Rust

[![CI](https://github.com/ulises-aragon/rust-roguelike/actions/workflows/ci.yml/badge.svg)](https://github.com/ulises-aragon/rust-roguelike/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/ulises-aragon/rust-roguelike)](https://github.com/ulises-aragon/rust-roguelike/releases/latest)

A classic turn-based dungeon crawler written in Rust with [libtcod](https://github.com/libtcod/libtcod).
Explore procedurally generated floors, fight orcs and trolls, read scrolls, find gear, and see how deep you can go.


| Main menu | In game |
| --- | --- |
| ![Main menu](assets/main-menu.png) | ![In game](assets/screenshot.png) |

**Exploring the dungeon**
![Exploring the dungeon](assets/exploring.gif)

**Combat and leveling up**

![Combat and leveling up](assets/combat-levelup.gif)

**Inventory and stairs**

![Inventory and stairs](assets/inventory-stairs.gif)

Built by following Tomas Sedovic's [Roguelike Tutorial in Rust + tcod](https://tomassedovic.github.io/roguelike-tutorial/)
as a way to learn and practice Rust, then reorganized into modules.

## Features

- **Procedural dungeons**: random rooms and tunnels on every floor, with stairs leading deeper
- **Field of view**: explored areas are remembered; items and stairs stay visible once seen
- **Monsters with AI**: orcs and trolls chase and attack you; confused monsters stumble around
- **Spells and items**: healing potions, plus lightning bolt, fireball and confusion scrolls with mouse targeting
- **Equipment**: swords and shields with slots, auto-equipping and stat bonuses
- **Leveling**: earn XP from kills and choose a stat to upgrade (HP, attack or defense)
- **Difficulty scaling**: deeper floors spawn more monsters, tougher enemies and better loot
- **Save and continue**: the game saves when you quit, and you can pick it up from the main menu

## Controls

| Key | Action |
| --- | --- |
| Arrow keys / Numpad | Move or attack (Home, PgUp, End, PgDn or numpad 7/9/1/3 for diagonals) |
| Numpad 5 | Wait a turn |
| `e` | Pick up an item |
| `w` | Use or equip an item from the inventory |
| `q` | Drop an item |
| `c` | Show your character stats |
| `<` | Go down the stairs (when standing on them) |
| Mouse hover | Show the names of what's under the cursor |
| Left click / Right click | Choose a spell target / cancel |
| Alt + Enter | Toggle fullscreen |
| Esc | Save and return to the main menu |

## Download

Prebuilt binaries are on the [Releases page](https://github.com/ulises-aragon/rust-roguelike/releases/latest):

- **Windows**: download the `.zip`, extract it and run `rust-roguelike.exe`. The DLLs it needs are included.
- **Linux**: download the `.tar.gz`, extract it and run `./rust-roguelike` from inside the folder. It needs SDL2
  installed (`sudo apt install libsdl2-2.0-0` on Debian/Ubuntu).

## Building and running

You need **Rust 1.88 or newer** ([rustup](https://rustup.rs/)), a C compiler, `pkg-config` and the SDL2 development
libraries, because `tcod-sys` compiles libtcod from source.

On Debian, Ubuntu or WSL:

```bash
sudo apt install build-essential pkg-config libsdl2-dev
git clone https://github.com/ulises-aragon/rust-roguelike.git
cd rust-roguelike
cargo run --release
```

Run it from the repository root: the font and menu background are loaded from `assets/` relative to the current
directory, and that's also where the `savegame` file is written.

> Developed and tested on Linux (WSL2). Other platforms supported by `tcod-sys` should work, but haven't been tested.

## About the vendored `tcod` crate

The game depends on [`tcod`](https://crates.io/crates/tcod) 0.15, which hasn't been updated since 2019 and **panics on
modern Rust** as soon as it reads input. This repo carries a patched copy in [`vendor/tcod`](vendor/tcod), wired in
through `[patch.crates-io]` in `Cargo.toml`.

What happens is that `tcod::input::check_for_event` creates its C key and mouse structs with `std::mem::uninitialized()`.
That function has been deprecated since **Rust 1.39**, and newer compilers insert a runtime check that panics with
*"attempted to leave type `TCOD_key_t` uninitialized, which is invalid"*. Leaving a struct that contains `bool` or
enum fields uninitialized is undefined behavior.

To fix it I use `std::mem::zeroed()` instead. An all-zero value is valid for both structs: `false` for the flags and
`TCODK_NONE` for the key code. libtcod overwrites them right away anyway.

```diff
 // vendor/tcod/src/input.rs
-let mut c_key_state: ffi::TCOD_key_t = unsafe { mem::uninitialized() };
-let mut c_mouse_state: ffi::TCOD_mouse_t = unsafe { mem::uninitialized() };
+let mut c_key_state: ffi::TCOD_key_t = unsafe { mem::zeroed() };
+let mut c_mouse_state: ffi::TCOD_mouse_t = unsafe { mem::zeroed() };
```

And there are also two smaller changes that come with it for convenience purposes:

- `vendor/tcod/src/lib.rs` adds `#![allow(warnings)]`. Cargo shows lint output for path dependencies, and the 2019 code
  produces a lot of it.
- [`.cargo/config.toml`](.cargo/config.toml) sets `CFLAGS = "-std=gnu89"` so the bundled libtcod C sources still
  compile with modern GCC.

**`cc` is pinned to 1.4.7 in `Cargo.lock`.** On Windows (MSVC), `tcod-sys` builds `tcod.dll` by passing
`/link ... /DLL` to the compiler command it gets from the `cc` crate. Starting with `cc` 1.5.0, those `/link` flags are
ignored, and the build fails with `LNK1181: cannot open input file 'SDL2.lib'`. If `cargo update` pushes `cc` again,
restore the pin with:

```bash
cargo update -p cc --precise 1.4.7
```

## Project structure

```
src/
├── main.rs          # game loop, main menu, entry point
├── constants.rs     # screen, map, spell and UI tuning values
├── game.rs          # Game state, message log, new game, save/load
├── object.rs        # Object (player, monsters, items), combat, movement
├── items.rs         # items, equipment and spell effects
├── ai.rs            # monster AI (basic and confused)
├── player.rs        # keyboard handling, player actions, leveling up
├── map/
│   ├── mod.rs       # tiles, dungeon generation, FOV setup
│   ├── rect.rs      # rooms and tunnels
│   └── spawn.rs     # monster and item spawn tables per floor
└── ui/
    ├── mod.rs       # rendering the map, objects and side panel
    ├── menu.rs      # menus and message boxes
    └── targeting.rs # mouse targeting for spells
```

## Credits

- [Tomas Sedovic](https://github.com/tomassedovic) for the [tutorial](https://tomassedovic.github.io/roguelike-tutorial/) and the `tcod` crate
- [libtcod](https://github.com/libtcod/libtcod), the Doryen Library

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The vendored `tcod` crate in [`vendor/tcod`](vendor/tcod) keeps its own license (WTFPL, see [`vendor/tcod/COPYING.txt`](vendor/tcod/COPYING.txt)).
