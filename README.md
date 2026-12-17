# Rust Game Engine

A small game engine built from scratch in Rust on top of a hand-rolled C/OpenGL/GLFW
wrapper, plus two games built with it. This started from Udacity's
[`cd13678-intro-to-rust-starter`](https://github.com/udacity/cd13678-intro-to-rust-starter)
and implements the full project: C interop, FFI bindings, declarative macros, and a
networked game using multithreading + message passing.

## Layout

```
starter/
  opengl_wrapper_lib/   C library wrapping GLFW + legacy OpenGL (window, sprites, input)
  c_test_game/          Udacity's sanity-check C game (two squares in a window)
  my_game_engine/       The Rust game engine (library crate)
    build.rs            Compiles opengl_wrapper_lib.c and links GLFW + GL
    src/ffi.rs           extern "C" bindings + safe wrappers + GLFW key constants
    src/macros.rs        Declarative macros (see below)
    src/lib.rs            #[cfg(test)] suite for the engine (see "Testing" below)
    examples/            One binary per test scenario, for visual verification on macOS
  rust_test_game/       Required simple game: networked sprite spawner
  pong/                 Optional extra game: Pong, with a simple AI paddle
  Makefile              Build/test entry points (see below)
```

## Building

Requires Rust (`rustup`) and GLFW (`brew install glfw` on macOS, `apt install
libglfw3-dev` on Debian/Ubuntu).

```bash
cd starter/my_game_engine && cargo build   # the engine
cd starter/rust_test_game && cargo run     # the required game
cd starter/pong && cargo run               # the optional game
```

## The engine

### FFI (`my_game_engine::ffi`)

Safe Rust wrappers around every function in `opengl_wrapper_lib.h`
(`create_window`, `spawn_sprite`, `draw_sprite`, `update_sprite_pos`, `tick_window`,
`clear`, `should_close`, `is_key_pressed`), plus the `GLFW_KEY_*`/`GLFW_PRESS`
constants. `draw_sprite` and `update_sprite_pos` are `unsafe fn` since they dereference
a caller-supplied pointer — the macros below are the safe way to use them.

### Macros (`my_game_engine::{...}`)

- `start_window_and_game_loop!` — creates the window and runs `on_start` once,
  `on_update` every frame until the window should close, then `on_exit`.
- `on_key_press!(key, { ... })` — runs a block when a key is currently down.
- `spawn_sprite!(x, y, w, h, r, g, b)` — spawns a sprite and renders its first frame.
- `move_sprite!(sprite, x, y[, clear])` — moves + re-renders a sprite; add `clear` to
  clear the screen first.
- `tick!([millis])` — swaps buffers/polls events and sleeps (default ~60fps).
- `change_sprite_color!(other, r, g, b)` — spawns a same-size/position sprite in a
  different color.

### Testing

`starter/my_game_engine/src/lib.rs` implements the five required tests
(`test_simple_game_loop`, `test_sprite_rendering`, `test_screen_clearing`,
`test_key_presses`, `test_sprite_position_update`) using the macros above, runnable
with `make test-rust` from `starter/`.

**macOS caveat:** GLFW's Cocoa backend only allows window/GL calls from the process's
real main thread. Rust's test harness runs every `#[test]` on its own worker thread
(confirmed by reproducing the crash directly — calling `ffi::create_window` from a
`std::thread::spawn`'d thread reliably crashes with `SIGTRAP`, while the identical call
from an actual `fn main()` works fine). So on macOS, `make test-rust` will crash even
though the implementation is correct — it's expected to work as-is on Linux (e.g. the
Udacity VM), where GLFW's X11 backend has no such restriction.

For visual verification on macOS, `my_game_engine/examples/` mirrors each test as a
plain binary (so it really does run on the main thread):

```bash
make test-rust-macos-demo   # from starter/, runs all five as `cargo run --example`
```

## `rust_test_game` (required)

Press **Space** to request a random sprite (position/size/color) from a public demo
API. The endpoint intentionally takes 1-5 seconds to respond, so the request runs on a
dedicated `networking` thread — the game loop never blocks on it:

- `networking::spawn()` starts the thread and returns a `CommandSender` (main →
  network: `FetchSprite` / `Quit`) and a `SpriteDataReceiver` (network → main:
  `SpriteData`), both newtype wrappers around `std::sync::mpsc` channels.
- Each game loop iteration, the main thread `try_recv()`s for new sprite data
  (non-blocking) and spawns a sprite when it arrives.
- On exit, the main thread sends `Quit` and `join()`s the networking thread.

`cargo test -- --ignored` in that crate runs an integration test that exercises the
real endpoint through the channels end-to-end (fetch → deliver → verify), independent
of the GUI.

## `pong` (optional)

A Pong clone: Up/Down move the left (green) paddle, the right (blue) paddle is a
simple AI that chases the ball's vertical center, and the ball bounces off walls and
paddles with the serve angle seeded from the system clock. Scores print to the
console (the engine only draws colored rectangles — there's no text rendering).

## License

[License](LICENSE.txt)
