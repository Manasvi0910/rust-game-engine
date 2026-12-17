//! macOS-friendly visual equivalent of `tests::test_sprite_position_update`.
//! Run with: cargo run --example test_sprite_position_update
use my_game_engine::{move_sprite, spawn_sprite, start_window_and_game_loop};
use std::cell::Cell;

fn main() {
    let sprite = Cell::new(std::ptr::null_mut());
    let x = Cell::new(0.0_f32);

    start_window_and_game_loop!(
        title: "Sprite Position Update Test",
        width: 800,
        height: 600,
        on_start: {
            sprite.set(spawn_sprite!(0.0, 275.0, 50, 50, 0, 0, 255));
            assert_ne!(sprite.get(), std::ptr::null_mut());
        },
        on_update: {
            move_sprite!(sprite.get(), x.get(), 275.0, clear);
            x.set(if x.get() > 800.0 { 0.0 } else { x.get() + 2.0 });
        },
        on_exit: {},
    );
}
