//! macOS-friendly visual equivalent of `tests::test_screen_clearing`.
//! Run with: cargo run --example test_screen_clearing
use my_game_engine::{ffi, spawn_sprite, tick};
use std::time::{Duration, Instant};

fn main() {
    ffi::create_window("Screen Clearing Test", 800, 600);
    let red_sprite = spawn_sprite!(350.0, 275.0, 100, 50, 255, 0, 0);
    assert_ne!(red_sprite, std::ptr::null_mut());

    let start = Instant::now();
    while !ffi::should_close() && start.elapsed() < Duration::from_secs(5) {
        unsafe { ffi::draw_sprite(red_sprite) };
        tick!();
    }

    ffi::clear();
    let green_sprite = spawn_sprite!(350.0, 275.0, 100, 50, 0, 255, 0);
    assert_ne!(green_sprite, std::ptr::null_mut());

    while !ffi::should_close() {
        unsafe { ffi::draw_sprite(green_sprite) };
        tick!();
    }
}
