use my_game_engine::ffi::Sprite;
use my_game_engine::spawn_sprite;

pub const WINDOW_WIDTH: f32 = 800.0;
pub const WINDOW_HEIGHT: f32 = 600.0;
pub const PADDLE_WIDTH: i32 = 15;
pub const PADDLE_HEIGHT: i32 = 90;
pub const BALL_SIZE: i32 = 15;
pub const PLAYER_SPEED: f32 = 7.0;
pub const AI_SPEED: f32 = 5.0;
pub const LEFT_PADDLE_X: f32 = 20.0;
pub const RIGHT_PADDLE_X: f32 = WINDOW_WIDTH - 20.0 - PADDLE_WIDTH as f32;

pub struct Paddle {
    pub sprite: *mut Sprite,
    pub y: f32,
}

impl Paddle {
    pub fn new(x: f32, y: f32, r: i32, g: i32, b: i32) -> Self {
        let sprite = spawn_sprite!(x, y, PADDLE_WIDTH, PADDLE_HEIGHT, r, g, b);
        Self { sprite, y }
    }

    pub fn clamp(&mut self) {
        let max_y = WINDOW_HEIGHT - PADDLE_HEIGHT as f32;
        self.y = self.y.clamp(0.0, max_y);
    }
}

pub struct Ball {
    pub sprite: *mut Sprite,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

impl Ball {
    pub fn new() -> Self {
        let (x, y) = Self::center();
        let sprite = spawn_sprite!(x, y, BALL_SIZE, BALL_SIZE, 255, 255, 255);
        let (vx, vy) = serve_velocity(1.0);
        Self {
            sprite,
            x,
            y,
            vx,
            vy,
        }
    }

    fn center() -> (f32, f32) {
        (
            (WINDOW_WIDTH - BALL_SIZE as f32) / 2.0,
            (WINDOW_HEIGHT - BALL_SIZE as f32) / 2.0,
        )
    }

    pub fn reset(&mut self, serve_dir: f32) {
        let (x, y) = Self::center();
        self.x = x;
        self.y = y;
        let (vx, vy) = serve_velocity(serve_dir);
        self.vx = vx;
        self.vy = vy;
    }
}

/// Picks a serve velocity in the given horizontal direction, with a vertical
/// component derived from the current time so successive serves don't all look alike.
fn serve_velocity(dir: f32) -> (f32, f32) {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos())
        .unwrap_or(0);
    let vy_sign = if nanos.is_multiple_of(2) { 1.0 } else { -1.0 };
    let vy_magnitude = 2.0 + (nanos % 3) as f32;
    (5.0 * dir, vy_sign * vy_magnitude)
}

pub fn ball_hits_paddle(ball_x: f32, ball_y: f32, paddle_x: f32, paddle_y: f32) -> bool {
    ball_x < paddle_x + PADDLE_WIDTH as f32
        && ball_x + BALL_SIZE as f32 > paddle_x
        && ball_y < paddle_y + PADDLE_HEIGHT as f32
        && ball_y + BALL_SIZE as f32 > paddle_y
}
