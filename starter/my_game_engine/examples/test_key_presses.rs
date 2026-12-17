//! macOS-friendly visual equivalent of `tests::test_key_presses`.
//! Run with: cargo run --example test_key_presses
//! Press Up, Down, Left, Right and Space (in any order) to close the window.
use my_game_engine::{ffi, on_key_press, start_window_and_game_loop};
use std::cell::Cell;

fn main() {
    let up_pressed = Cell::new(false);
    let down_pressed = Cell::new(false);
    let left_pressed = Cell::new(false);
    let right_pressed = Cell::new(false);
    let space_pressed = Cell::new(false);

    start_window_and_game_loop!(
        title: "Key Press Test",
        width: 800,
        height: 600,
        on_start: {},
        on_update: {
            on_key_press!(ffi::GLFW_KEY_UP, { up_pressed.set(true); });
            on_key_press!(ffi::GLFW_KEY_DOWN, { down_pressed.set(true); });
            on_key_press!(ffi::GLFW_KEY_LEFT, { left_pressed.set(true); });
            on_key_press!(ffi::GLFW_KEY_RIGHT, { right_pressed.set(true); });
            on_key_press!(ffi::GLFW_KEY_SPACE, { space_pressed.set(true); });

            if up_pressed.get()
                && down_pressed.get()
                && left_pressed.get()
                && right_pressed.get()
                && space_pressed.get()
            {
                break;
            }
        },
        on_exit: {},
    );
}
