pub mod console;
pub mod gui;
pub mod jkanime;
pub mod m3u8_reader;
pub mod settings;
pub mod utils;
use crate::console::console::Console;

fn main() {
    let mut console = Console::new();
    console.start();
}
