mod game;

use game::{
    AI_SPEED, Ball, LEFT_PADDLE_X, PADDLE_HEIGHT, PLAYER_SPEED, Paddle, RIGHT_PADDLE_X,
    WINDOW_HEIGHT, WINDOW_WIDTH, ball_hits_paddle,
};
use my_game_engine::ffi;
use my_game_engine::{move_sprite, on_key_press, start_window_and_game_loop};

fn main() {
    let mut left_paddle: Paddle;
    let mut right_paddle: Paddle;
    let mut ball: Ball;
    let mut left_score: u32 = 0;
    let mut right_score: u32 = 0;

    start_window_and_game_loop!(
        title: "Pong",
        width: WINDOW_WIDTH as i32,
        height: WINDOW_HEIGHT as i32,
        on_start: {
            let paddle_y = (WINDOW_HEIGHT - PADDLE_HEIGHT as f32) / 2.0;
            left_paddle = Paddle::new(LEFT_PADDLE_X, paddle_y, 0, 200, 0);
            right_paddle = Paddle::new(RIGHT_PADDLE_X, paddle_y, 0, 120, 255);
            ball = Ball::new();
            println!("Pong! Up/Down moves your paddle (green). The blue paddle is AI-controlled.");
        },
        on_update: {
            ffi::clear();

            on_key_press!(ffi::GLFW_KEY_UP, { left_paddle.y -= PLAYER_SPEED; });
            on_key_press!(ffi::GLFW_KEY_DOWN, { left_paddle.y += PLAYER_SPEED; });
            left_paddle.clamp();

            let ball_center = ball.y + game::BALL_SIZE as f32 / 2.0;
            let ai_center = right_paddle.y + PADDLE_HEIGHT as f32 / 2.0;
            if ball_center < ai_center - 4.0 {
                right_paddle.y -= AI_SPEED;
            } else if ball_center > ai_center + 4.0 {
                right_paddle.y += AI_SPEED;
            }
            right_paddle.clamp();

            ball.x += ball.vx;
            ball.y += ball.vy;

            if ball.y <= 0.0 || ball.y + (game::BALL_SIZE as f32) >= WINDOW_HEIGHT {
                ball.vy = -ball.vy;
            }

            if ball.vx < 0.0 && ball_hits_paddle(ball.x, ball.y, LEFT_PADDLE_X, left_paddle.y) {
                ball.vx = -ball.vx;
            }
            if ball.vx > 0.0 && ball_hits_paddle(ball.x, ball.y, RIGHT_PADDLE_X, right_paddle.y) {
                ball.vx = -ball.vx;
            }

            if ball.x + (game::BALL_SIZE as f32) < 0.0 {
                right_score += 1;
                println!("Point for the AI! Score: you {left_score} - {right_score} AI");
                ball.reset(1.0);
            } else if ball.x > WINDOW_WIDTH {
                left_score += 1;
                println!("Point for you! Score: you {left_score} - {right_score} AI");
                ball.reset(-1.0);
            }

            move_sprite!(left_paddle.sprite, LEFT_PADDLE_X, left_paddle.y);
            move_sprite!(right_paddle.sprite, RIGHT_PADDLE_X, right_paddle.y);
            move_sprite!(ball.sprite, ball.x, ball.y);
        },
        on_exit: {
            println!("Final score — you {left_score} - {right_score} AI");
        },
    );
}
