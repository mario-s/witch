# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

`witchy` is a small side-scrolling game (a flying witch chased by an ape) built to learn Rust, using the Piston engine (glutin window, opengl_graphics, sprite) and `piston-music` for audio. Rust edition is 2018.

## Commands

- Build: `cargo build`
- Run: `cargo run` (must be run from the repo root: music is loaded from `./assets/sound/rise.wav`)
- Test: `cargo test`; single test: `cargo test move_up` (unit tests live in `src/game/controller.rs`, `src/game/background.rs` and `src/game/projectile.rs`)
- Lint: `cargo clippy` (CI runs clippy, build, and test on macOS)

System requirements: SDL2 and SDL2_mixer (e.g. `brew install sdl2 sdl2_mixer`), needed by the audio crate. On Apple Silicon, Homebrew libs live in `/opt/homebrew/lib`, which `.cargo/config.toml` adds to the linker search path (without it, linking fails with `library 'SDL2' not found`).

## Architecture

- `src/main.rs`: starts the `music` thread, creates the window (tries OpenGL 3.1, then 3.2), and runs the event loop. It forwards render/update/press/button events to `Canvas`. Every key press goes to `Canvas::toggle_pause`, which reacts only to `P`.
- `src/game/canvas.rs`: `Canvas` owns rendering and wires the pieces together: `Background`, `Controller`, and the sprites `player_sprite` (witch), `opponent_sprite` (ape) and `projectile_sprite`, all of type `Sprite`. The pause state `paused` is private and read through `is_paused()`. `toggle_pause` flips it and also changes the music volume (loud while paused, quiet while playing). Input is ignored while paused; the opponent is only drawn when unpaused, and pausing resets it.
- `src/game/controller.rs`: brings the `Player` and the `Opponent` together. It passes key events to the player and, in `time_event`, updates the player and then the opponent with the player's location. It has no rendering dependencies and holds a few unit tests.
- `src/game/opponent.rs`: everything about how an opponent attacks. `OpponentSpec` is the data which describes one kind of opponent: image names (opponent and projectile), speed, where the hand is (`hand_offset`) and how the projectile is shifted (`projectile_offset`), throw timing (first pause, random gap of 0.5 to 1.5 s, hold time) and the `Trajectory` of its projectiles. `OpponentSpec::ape()` is the only one so far; a different opponent is a different spec, chosen in `Canvas::new`. `Opponent` is the state: it moves in from the right, follows the player vertically, shows a projectile in its hand (`held_projectile_position`) before throwing it at the player's position at the moment of release, and removes projectiles that left the screen (`rand` for the gaps). It holds unit tests.
- `src/game/player.rs`: like `opponent.rs`, a spec plus a state. `PlayerSpec` is the data which describes one kind of player: its image name and its movement values (speed, momentum limits, deceleration); `PlayerSpec::witch()` is the only one so far. `Player` is the state (location, direction, momentum, edge clamping) and holds the movement logic and its unit tests. Both are chosen and created in `Canvas::new`. More player behaviour is meant to be added here later.
- `src/game/projectile.rs`: `Projectile` and `Trajectory` (gravity, flight time, spin speed), the physics of a thrown projectile: a parabola with constant horizontal speed and gravity, aimed at the player's position at the moment of the throw and never corrected, plus a spin angle. It has no rendering dependencies and holds unit tests.
- `src/game/background.rs`: parallax layers scrolled each update. The scrolling arithmetic lives in the private `Scroller` struct, which has no textures and therefore holds unit tests. Two copies of each layer are drawn to give continuous scrolling.
- `src/game/sprite.rs`: `Sprite` is a struct (wraps the Piston sprite, imported as `PistonSprite`, plus the image size) used for the witch, the opponent and the projectile (image names come from the `OpponentSpec`; the ape uses `ape-44564.png` and `banana.png`); `draw_rotated_at` spins it around its center.
- `src/game/assets.rs`: a module of free functions, not a type: `path`, `texture` (from `assets/layers/`) and `icon` (from `assets/icons/`). The `assets/` folder is found once with `find_folder` (searching parents and kids) and cached.

`Controller` is created from the sprite and background dimensions, so `Canvas::new` has to load the textures before the controller exists.
