mod networking;

use my_game_engine::ffi::{self, Sprite};
use my_game_engine::{on_key_press, spawn_sprite, start_window_and_game_loop};
use networking::NetworkCommand;

fn main() {
    let (command_sender, sprite_receiver, network_thread) = networking::spawn();
    let mut sprites: Vec<*mut Sprite> = Vec::new();

    start_window_and_game_loop!(
        title: "Rust Test Game",
        width: 800,
        height: 600,
        on_start: {
            println!("Press Space to fetch a new sprite from the network.");
        },
        on_update: {
            on_key_press!(ffi::GLFW_KEY_SPACE, {
                if let Err(err) = command_sender.send(NetworkCommand::FetchSprite) {
                    eprintln!("failed to request sprite data: {err}");
                }
            });

            if let Some(data) = sprite_receiver.try_recv() {
                let sprite = spawn_sprite!(
                    data.x,
                    data.y,
                    data.width,
                    data.height,
                    data.r,
                    data.g,
                    data.b
                );
                sprites.push(sprite);
            }

            for &sprite in &sprites {
                unsafe { ffi::draw_sprite(sprite) };
            }
        },
        on_exit: {
            if command_sender.send(NetworkCommand::Quit).is_err() {
                eprintln!("networking thread already stopped");
            }
            if network_thread.join().is_err() {
                eprintln!("networking thread panicked");
            }
        },
    );
}
