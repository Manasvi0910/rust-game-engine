/// Spawns a sprite at the given position/size/color and renders its first frame.
/// Wraps `ffi::spawn_sprite` + `ffi::draw_sprite`. Evaluates to the `*mut Sprite`.
#[macro_export]
macro_rules! spawn_sprite {
    ($x:expr, $y:expr, $width:expr, $height:expr, $r:expr, $g:expr, $b:expr) => {{
        let sprite = $crate::ffi::spawn_sprite($x, $y, $width, $height, $r, $g, $b);
        unsafe { $crate::ffi::draw_sprite(sprite) };
        sprite
    }};
}

/// Spawns a new sprite with the same position/size as `$other` but a different color.
/// Wraps `spawn_sprite!` around an existing sprite's dimensions.
#[macro_export]
macro_rules! change_sprite_color {
    ($other:expr, $r:expr, $g:expr, $b:expr) => {{
        let other_ref: &$crate::ffi::Sprite = unsafe { &*$other };
        $crate::spawn_sprite!(
            other_ref.x,
            other_ref.y,
            other_ref.width,
            other_ref.height,
            $r,
            $g,
            $b
        )
    }};
}

/// Moves a sprite to a new position and re-renders it.
/// Pass the `clear` keyword to clear the screen first (removing the previous frame's render);
/// omit it when the caller already clears once per loop iteration.
#[macro_export]
macro_rules! move_sprite {
    ($sprite:expr, $x:expr, $y:expr, clear) => {{
        $crate::ffi::clear();
        let sprite = $sprite;
        let x = $x;
        let y = $y;
        unsafe {
            $crate::ffi::update_sprite_pos(sprite, x, y);
            $crate::ffi::draw_sprite(sprite);
        }
    }};
    ($sprite:expr, $x:expr, $y:expr) => {{
        let sprite = $sprite;
        let x = $x;
        let y = $y;
        unsafe {
            $crate::ffi::update_sprite_pos(sprite, x, y);
            $crate::ffi::draw_sprite(sprite);
        }
    }};
}

/// Swaps buffers/polls events and sleeps for the given frame delay (default 16ms, ~60fps).
/// Meant to be invoked at the end of each game loop iteration.
#[macro_export]
macro_rules! tick {
    () => {{ $crate::tick!(16) }};
    ($millis:expr) => {{
        $crate::ffi::tick_window();
        std::thread::sleep(std::time::Duration::from_millis($millis));
    }};
}

/// Runs `$action` when `$key` is currently pressed.
#[macro_export]
macro_rules! on_key_press {
    ($key:expr, $action:block) => {
        if $crate::ffi::is_key_pressed($key) {
            $action
        }
    };
}

/// Creates a window and runs the main game loop: an `on_start` block runs once, then
/// `on_update` runs every iteration until the window should close (ticking at the end
/// of each iteration), then `on_exit` runs once.
#[macro_export]
macro_rules! start_window_and_game_loop {
    (
        title: $title:expr,
        width: $width:expr,
        height: $height:expr,
        on_start: $on_start:block,
        on_update: $on_update:block,
        on_exit: $on_exit:block $(,)?
    ) => {{
        $crate::ffi::create_window($title, $width, $height);
        $on_start
        while !$crate::ffi::should_close() {
            $on_update
            $crate::tick!();
        }
        $on_exit
    }};
}
