pub mod console;
pub mod jkanime;
pub mod m3u8_reader;
pub mod utils;
use crate::console::console::Console;

fn main() {
    let mut console = Console::new();
    console.start();
}
