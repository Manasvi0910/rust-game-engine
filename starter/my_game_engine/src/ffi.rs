use std::ffi::{CString, c_char, c_int};

pub const GLFW_PRESS: c_int = 1;
pub const GLFW_KEY_SPACE: c_int = 32;
pub const GLFW_KEY_RIGHT: c_int = 262;
pub const GLFW_KEY_LEFT: c_int = 263;
pub const GLFW_KEY_DOWN: c_int = 264;
pub const GLFW_KEY_UP: c_int = 265;

#[repr(C)]
pub struct GlfwWindow {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Debug)]
pub struct Sprite {
    pub width: c_int,
    pub height: c_int,
    pub color: [c_int; 3],
    pub x: f32,
    pub y: f32,
}

unsafe extern "C" {
    fn create_game_window(title: *const c_char, width: c_int, height: c_int);
    fn create_sprite(
        x: f32,
        y: f32,
        width: c_int,
        height: c_int,
        r: c_int,
        g: c_int,
        b: c_int,
    ) -> *mut Sprite;
    fn render_sprite(sprite: *mut Sprite);
    fn update_sprite_position(sprite: *mut Sprite, x: f32, y: f32);
    fn update_game_window();
    fn clear_screen();
    fn window_should_close() -> c_int;
    fn get_key(window: *mut GlfwWindow, key: c_int) -> c_int;
    fn get_window() -> *mut GlfwWindow;
}

pub fn create_window(title: &str, width: i32, height: i32) {
    let c_title = CString::new(title).expect("window title contains a null byte");
    unsafe {
        create_game_window(c_title.as_ptr(), width, height);
    }
}

pub fn spawn_sprite(
    x: f32,
    y: f32,
    width: i32,
    height: i32,
    r: i32,
    g: i32,
    b: i32,
) -> *mut Sprite {
    unsafe { create_sprite(x, y, width, height, r, g, b) }
}

/// # Safety
/// `sprite` must be a valid, non-null pointer previously returned by [`spawn_sprite`].
pub unsafe fn draw_sprite(sprite: *mut Sprite) {
    unsafe {
        render_sprite(sprite);
    }
}

/// # Safety
/// `sprite` must be a valid, non-null pointer previously returned by [`spawn_sprite`].
pub unsafe fn update_sprite_pos(sprite: *mut Sprite, x: f32, y: f32) {
    unsafe {
        update_sprite_position(sprite, x, y);
    }
}

pub fn tick_window() {
    unsafe {
        update_game_window();
    }
}

pub fn clear() {
    unsafe {
        clear_screen();
    }
}

pub fn should_close() -> bool {
    unsafe { window_should_close() != 0 }
}

pub fn window() -> *mut GlfwWindow {
    unsafe { get_window() }
}

pub fn is_key_pressed(key: c_int) -> bool {
    unsafe { get_key(get_window(), key) == GLFW_PRESS }
}
