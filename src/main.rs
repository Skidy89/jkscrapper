pub mod console;
pub mod gui;
pub mod jkanime;
pub mod m3u8_reader;
pub mod settings;
pub mod utils;

use crate::console::console::Console;

fn main() {
    let flags = std::env::args().collect::<Vec<String>>();
    if flags.contains(&"--console".into()) {
        let mut console = Console::new();
        console.start();
    } else {
        let ui = crate::gui::gui::Gui::run();
        if let Err(e) = ui {
            eprintln!("Error running GUI: {}", e);
        }
    }
}
