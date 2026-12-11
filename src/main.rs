use crate::utils::question;
pub mod jkanime;
pub mod m3u8_reader;
pub mod utils;
use crate::jkanime::jkanime::JkAnime;
fn main() {
    println!(
        "Welcome to the jkAnime Scrapper!
    What would you like to do?
    1. Search
    2. Exit"
    );
    let choice = question("Enter your choice: ");
    match choice.as_str() {
        "1" => {
            let query = question("Enter your search query: ");
            let jk_anime = JkAnime::new().unwrap();
            let results = jk_anime.search(&query).unwrap();
            print!("Search results for '{}':\n", query);
            for (i, result) in results.iter().enumerate() {
                println!("{}. {}", i + 1, result);
            }
            let selection = question("Enter the number of the result you want to select: ");
            let selection: usize = selection.parse().unwrap();
            if selection == 0 || selection > results.len() {
                println!("Invalid selection!");
                return;
            }
            let rst = &results[selection - 1];
            print!("Selected result: {}\n", rst);
            // TODO: WAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
        }
        "2" => {
            println!("Exiting...");
            std::process::exit(0);
        }
        _ => {
            println!("thats not a choice!");
        }
    }
}
