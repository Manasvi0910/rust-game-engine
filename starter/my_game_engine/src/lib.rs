pub mod ffi;
mod macros;

#[cfg(test)]
mod tests {
    use crate::ffi;
    use std::cell::Cell;
    use std::time::{Duration, Instant};

    #[test]
    #[ignore]
    fn test_simple_game_loop() {
        crate::start_window_and_game_loop!(
            title: "Simple Game Loop Test",
            width: 800,
            height: 600,
            on_start: {},
            on_update: {},
            on_exit: {},
        );
    }

    #[test]
    #[ignore]
    fn test_sprite_rendering() {
        let sprite = Cell::new(std::ptr::null_mut());
        crate::start_window_and_game_loop!(
            title: "Sprite Rendering Test",
            width: 800,
            height: 600,
            on_start: {
                sprite.set(crate::spawn_sprite!(350.0, 275.0, 100, 50, 255, 0, 0));
                assert_ne!(sprite.get(), std::ptr::null_mut());
            },
            on_update: {
                unsafe { ffi::draw_sprite(sprite.get()) };
            },
            on_exit: {},
        );
    }

    #[test]
    #[ignore]
    fn test_screen_clearing() {
        ffi::create_window("Screen Clearing Test", 800, 600);
        let red_sprite = crate::spawn_sprite!(350.0, 275.0, 100, 50, 255, 0, 0);
        assert_ne!(red_sprite, std::ptr::null_mut());

        let start = Instant::now();
        while !ffi::should_close() && start.elapsed() < Duration::from_secs(5) {
            unsafe { ffi::draw_sprite(red_sprite) };
            crate::tick!();
        }

        ffi::clear();
        let green_sprite = crate::spawn_sprite!(350.0, 275.0, 100, 50, 0, 255, 0);
        assert_ne!(green_sprite, std::ptr::null_mut());

        while !ffi::should_close() {
            unsafe { ffi::draw_sprite(green_sprite) };
            crate::tick!();
        }
    }

    #[test]
    #[ignore]
    fn test_key_presses() {
        let up_pressed = Cell::new(false);
        let down_pressed = Cell::new(false);
        let left_pressed = Cell::new(false);
        let right_pressed = Cell::new(false);
        let space_pressed = Cell::new(false);

        crate::start_window_and_game_loop!(
            title: "Key Press Test",
            width: 800,
            height: 600,
            on_start: {},
            on_update: {
                crate::on_key_press!(ffi::GLFW_KEY_UP, { up_pressed.set(true); });
                crate::on_key_press!(ffi::GLFW_KEY_DOWN, { down_pressed.set(true); });
                crate::on_key_press!(ffi::GLFW_KEY_LEFT, { left_pressed.set(true); });
                crate::on_key_press!(ffi::GLFW_KEY_RIGHT, { right_pressed.set(true); });
                crate::on_key_press!(ffi::GLFW_KEY_SPACE, { space_pressed.set(true); });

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

    #[test]
    #[ignore]
    fn test_sprite_position_update() {
        let sprite = Cell::new(std::ptr::null_mut());
        let x = Cell::new(0.0_f32);

        crate::start_window_and_game_loop!(
            title: "Sprite Position Update Test",
            width: 800,
            height: 600,
            on_start: {
                sprite.set(crate::spawn_sprite!(0.0, 275.0, 50, 50, 0, 0, 255));
                assert_ne!(sprite.get(), std::ptr::null_mut());
            },
            on_update: {
                crate::move_sprite!(sprite.get(), x.get(), 275.0, clear);
                x.set(if x.get() > 800.0 { 0.0 } else { x.get() + 2.0 });
            },
            on_exit: {},
        );
    }
}
