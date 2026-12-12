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
- `src/game/canvas.rs`: `Canvas` owns rendering and wires the pieces together: `Background`, `Controller`, and the separate `player` (witch) and `opponent` (ape) fields, both of type `Figure`. The pause state `paused` is private and read through `is_paused()`. `toggle_pause` flips it and also changes the music volume (loud while paused, quiet while playing). Input is ignored while paused; the opponent is only drawn when unpaused, and pausing resets it.
- `src/game/controller.rs`: all movement logic and game state (player/opponent locations, direction, edge clamping, momentum). It also schedules the opponent's throws: once the opponent has reached its final position it waits 1 s, then shows a projectile in its hand (`held_projectile_position`) for 0.5 s before throwing it as a `Projectile` (aimed at the player at the moment of release). New projectiles appear at random gaps of 0.5 to 1.5 s (using `rand`). Projectiles that left the screen are removed. It has no rendering dependencies and holds unit tests.
- `src/game/projectile.rs`: `Projectile`, the physics of a thrown projectile: a parabola with constant horizontal speed and gravity, aimed at the player's position at the moment of the throw and never corrected, plus a spin angle. It has no rendering dependencies and holds unit tests.
- `src/game/background.rs`: parallax layers scrolled each update. The scrolling arithmetic lives in the private `Scroller` struct, which has no textures and therefore holds unit tests. Two copies of each layer are drawn to give continuous scrolling.
- `src/game/figures.rs`: `Figure` is a struct (sprite plus image size) used for the witch, the ape and the projectile (`assets/icons/banana.png`); `draw_rotated_at` spins it around its center. There is no trait or `Player` wrapper.
- `src/game/assets.rs`: a module of free functions, not a type: `path`, `texture` (from `assets/layers/`) and `icon` (from `assets/icons/`). The `assets/` folder is found once with `find_folder` (searching parents and kids) and cached.

`Controller` is created from the figure and background dimensions, so `Canvas::new` has to load the textures before the controller exists.
