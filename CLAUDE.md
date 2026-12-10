# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

`witchy` is a small side-scrolling game (a flying witch chased by an ape) built to learn Rust, using the Piston engine (glutin window, opengl_graphics, sprite) and `piston-music` for audio. Rust edition is 2015, so modules are imported as `use game::...` (no `crate::` prefix) and `extern crate` declarations are required.

## Commands

- Build: `cargo build`
- Run: `cargo run` (must be run from the repo root: music is loaded from `./assets/sound/rise.wav`)
- Test: `cargo test`; single test: `cargo test move_up` (tests live in `src/game/controller.rs`)
- Lint: `cargo clippy` (CI runs clippy, build, and test on macOS)

System requirements: SDL2 and SDL2_mixer (e.g. `brew install sdl2 sdl2_mixer`), needed by the audio crate. On Apple Silicon, Homebrew libs live in `/opt/homebrew/lib`, which `.cargo/config.toml` adds to the linker search path (without it, linking fails with `library 'SDL2' not found`).

## Architecture

- `src/main.rs`: starts the `music` thread, creates the window (tries OpenGL 3.1, then 3.2), and runs the event loop. It forwards render/update/press/button events to `Canvas`. Any key press goes through `Canvas::toggle`, and main also sets music volume from `canvas.pause` (`P` toggles pause).
- `src/game/canvas.rs`: `Canvas` owns rendering and wires the pieces together: `Background`, `Controller`, and the two `Player` figures (`figures[0]` is the witch, `figures[1]` is the ape). Input is ignored while paused; the opponent is only drawn when unpaused, and pausing resets it.
- `src/game/controller.rs`: all movement logic and game state (player/opponent locations, direction, edge clamping, velocity decay). It has no rendering dependencies and holds the unit tests.
- `src/game/background.rs`: parallax layers with per-layer x-shifts, scrolled each update. Two copies of each layer are drawn to give continuous scrolling.
- `src/game/figures.rs` and `assets.rs`: the `Figure` trait and `Player` sprite wrapper. `Assets` finds the `assets/` folder with `find_folder` (searching parents and kids) and loads textures from `assets/layers/` and `assets/icons/`.

`Controller` is created from the sprite and background dimensions, so `Canvas::new` has to load the textures before the controller exists.
