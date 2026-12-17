use serde::Deserialize;
use std::error::Error;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

const SPRITE_DATA_URL: &str =
    "https://get-random-sprite-data-dan-chiarlones-projects.vercel.app/api/handler";

#[derive(Debug, Deserialize)]
pub struct SpriteData {
    pub x: f32,
    pub y: f32,
    pub width: i32,
    pub height: i32,
    pub r: i32,
    pub g: i32,
    pub b: i32,
}

/// Messages the main thread sends to the networking thread.
pub enum NetworkCommand {
    FetchSprite,
    Quit,
}

/// Wraps the `Sender` used by the main thread to issue commands to the networking thread.
pub struct CommandSender(Sender<NetworkCommand>);

impl CommandSender {
    pub fn send(&self, command: NetworkCommand) -> Result<(), Box<dyn Error>> {
        self.0.send(command)?;
        Ok(())
    }
}

/// Wraps the `Receiver` the networking thread uses to listen for commands.
struct CommandReceiver(Receiver<NetworkCommand>);

/// Wraps the `Sender` the networking thread uses to report fetched sprite data back.
struct SpriteDataSender(Sender<SpriteData>);

/// Wraps the `Receiver` the main thread polls each game loop iteration for new sprite data.
pub struct SpriteDataReceiver(Receiver<SpriteData>);

impl SpriteDataReceiver {
    pub fn try_recv(&self) -> Option<SpriteData> {
        self.0.try_recv().ok()
    }
}

fn fetch_sprite_data() -> Result<SpriteData, Box<dyn Error>> {
    let response = reqwest::blocking::get(SPRITE_DATA_URL)?;
    let data = response.json::<SpriteData>()?;
    Ok(data)
}

fn run(commands: CommandReceiver, sprites: SpriteDataSender) {
    while let Ok(NetworkCommand::FetchSprite) = commands.0.recv() {
        match fetch_sprite_data() {
            Ok(data) => {
                if sprites.0.send(data).is_err() {
                    break;
                }
            }
            Err(err) => eprintln!("networking thread: failed to fetch sprite data: {err}"),
        }
    }
}

/// Spawns the networking thread and returns the handles the main thread uses to talk to it:
/// a command sender, a sprite data receiver, and the thread's `JoinHandle`.
pub fn spawn() -> (CommandSender, SpriteDataReceiver, JoinHandle<()>) {
    let (command_tx, command_rx) = mpsc::channel();
    let (sprite_tx, sprite_rx) = mpsc::channel();

    let handle =
        thread::spawn(move || run(CommandReceiver(command_rx), SpriteDataSender(sprite_tx)));

    (
        CommandSender(command_tx),
        SpriteDataReceiver(sprite_rx),
        handle,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    #[ignore]
    fn fetches_real_sprite_data_without_blocking_the_caller() {
        let (commands, sprites, handle) = spawn();
        commands.send(NetworkCommand::FetchSprite).unwrap();

        let start = Instant::now();
        let mut received = None;
        while received.is_none() && start.elapsed() < Duration::from_secs(10) {
            received = sprites.try_recv();
            std::thread::sleep(Duration::from_millis(50));
        }

        let data = received.expect("expected sprite data within 10s");
        assert!(data.width > 0);
        assert!(data.height > 0);

        commands.send(NetworkCommand::Quit).unwrap();
        handle.join().unwrap();
    }
}
