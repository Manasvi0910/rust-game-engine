//! macOS-friendly visual equivalent of `tests::test_sprite_rendering`.
//! Run with: cargo run --example test_sprite_rendering
use my_game_engine::{ffi, spawn_sprite, start_window_and_game_loop};
use std::cell::Cell;

fn main() {
    let sprite = Cell::new(std::ptr::null_mut());
    start_window_and_game_loop!(
        title: "Sprite Rendering Test",
        width: 800,
        height: 600,
        on_start: {
            sprite.set(spawn_sprite!(350.0, 275.0, 100, 50, 255, 0, 0));
            assert_ne!(sprite.get(), std::ptr::null_mut());
        },
        on_update: {
            unsafe { ffi::draw_sprite(sprite.get()) };
        },
        on_exit: {},
    );
}
