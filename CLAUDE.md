# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

`witchy` is a small side-scrolling game (a flying witch chased by an ape) built to learn Rust, using the Piston engine (glutin window, opengl_graphics, sprite) and `piston-music` for audio. Rust edition is 2018.

## Commands

- Build: `cargo build`
- Run: `cargo run` (must be run from the repo root: music is loaded from `./assets/sound/rise.wav`)
- Test: `cargo test`; single test: `cargo test keys_move_the_player_in_their_direction` (a name filter that matches nothing still succeeds with `running 0 tests`, so check the count); unit tests live in the `tests` module of each of `controller.rs`, `player.rs`, `opponent.rs`, `projectile.rs`, `background.rs` and `sprite.rs` under `src/game/`
- Lint: `cargo clippy` (CI runs clippy, build, and test on macOS)

System requirements: SDL2 and SDL2_mixer (e.g. `brew install sdl2 sdl2_mixer`), needed by the audio crate. On Apple Silicon, Homebrew libs live in `/opt/homebrew/lib`, which `.cargo/config.toml` adds to the linker search path (without it, linking fails with `library 'SDL2' not found`).

## Architecture

- `src/main.rs`: starts the `music` thread, creates the window (tries OpenGL 3.1, then 3.2), and runs the event loop. It forwards render/update/press/button events to `Canvas`. Every key press goes to `Canvas::toggle_pause`, which reacts only to `P`.
- `src/game/canvas.rs`: `Canvas` owns rendering and wires the pieces together: `Background` and a `Controller`. `Canvas::new` only names the specs (`PlayerSpec::witch()`, `OpponentSpec::ape()`) and the background size; the player and the opponent load their own images and draw themselves (`Controller::draw_player` / `draw_opponent`). The pause state `paused` is private and read through `is_paused()`. `toggle_pause` flips it and also changes the music volume (loud while paused, quiet while playing). Input is ignored while paused; the opponent is only drawn when unpaused, and pausing resets it.
- `src/game/controller.rs`: brings the `Player` and the `Opponent` together. It owns the key handling (press/release state and the key-to-`Direction` mapping, then tells the player), updates the player and then the opponent with the player's location in `time_event`, and forwards drawing (`draw_player`, `draw_opponent`). It has no game rules of its own and holds a few unit tests.
- `src/game/opponent.rs`: everything about how an opponent attacks. `OpponentSpec` is the data which describes one kind of opponent: image names (opponent and projectile), speed, where the hand is (`hand_offset`) and how the projectile is shifted (`projectile_offset`), throw timing (first pause, hold time, and a random pause of 0.5 to 1.5 s between a throw and the next projectile appearing in the hand; that pause does not run while a projectile is held) and the `Trajectory` of its projectiles. `OpponentSpec::ape()` is the only one so far; a different opponent is a different spec, chosen in `Canvas::new`. `Opponent` is the state: it moves in from the right, follows the player vertically, shows a projectile in its hand (`held_projectile_position`) before throwing it at the player's position at the moment of release, and removes projectiles that left the screen (`rand` for the pauses). `Opponent::new` loads its own image and the projectile image; `Opponent::draw` paints the projectiles first and then the opponent, so the opponent covers the end of the projectile in its hand. `Opponent::headless` (tests only) works without OpenGL. It holds unit tests.
- `src/game/player.rs`: like `opponent.rs`, a spec plus a state. `PlayerSpec` is the data which describes one kind of player: its image name and its movement values (speed, momentum limits, deceleration); `PlayerSpec::witch()` is the only one so far. `Player` is the state (location, direction, momentum, edge clamping). It loads its own `Sprite` in `Player::new`, draws itself in `draw`, and takes plain commands (`set_direction`, `set_accelerating`) instead of keys. `Player::headless` (tests only) uses an image-less sprite, so unit tests need no OpenGL context. More player behaviour is meant to be added here later.
- `src/game/projectile.rs`: `Projectile` and `Trajectory` (gravity, flight time, spin speed), the physics of a thrown projectile: a parabola with constant horizontal speed and gravity, aimed at the player's position at the moment of the throw and never corrected, plus a spin angle. It has no rendering dependencies and holds unit tests.
- `src/game/background.rs`: parallax layers scrolled each update. The scrolling arithmetic lives in the private `Scroller` struct, which has no textures and therefore holds unit tests. Two copies of each layer are drawn to give continuous scrolling.
- `src/game/sprite.rs`: `Sprite` is a struct (wraps the Piston sprite, imported as `PistonSprite`, plus the image size) owned by `Player` and `Opponent` (image names come from their specs; the ape uses `ape-44564.png` and `banana.png`). `Sprite::headless` (tests only) has a size but no image and draws nothing; `draw_rotated_at` spins it around its center.
- `src/game/assets.rs`: a module of free functions, not a type: `path`, `texture` (from `assets/layers/`) and `icon` (from `assets/icons/`). The `assets/` folder is found once with `find_folder` (searching parents and kids) and cached.

The `Player` and `Opponent` read their sprite sizes themselves, so a `Controller` is simply built from a finished `Player` and `Opponent`. They load textures, so they need an OpenGL context: unit tests use the `headless` constructors.
