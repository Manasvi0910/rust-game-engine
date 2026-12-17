//! macOS-friendly visual equivalent of `tests::test_simple_game_loop`.
//! Run with: cargo run --example test_simple_game_loop
use my_game_engine::start_window_and_game_loop;

fn main() {
    start_window_and_game_loop!(
        title: "Simple Game Loop Test",
        width: 800,
        height: 600,
        on_start: {},
        on_update: {},
        on_exit: { println!("window closed cleanly") },
    );
}
