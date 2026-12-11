use crate::utils::question;
pub mod jkanime;
pub mod m3u8_reader;
pub mod utils;
use crate::jkanime::jkanime::JkAnime;

fn ask_search_query(n: &JkAnime) -> Vec<String> {
    let query = question("Enter your search query: ");
    let results = n.search(&query);
    if results.is_err() {
        println!("Error searching: {}", results.unwrap_err());
        return ask_search_query(n);
    } else {
        let results = results.unwrap();
        if results.is_empty() {
            println!("No results found for '{}'", query);
            return ask_search_query(n);
        } else {
            print!("Search results for '{}':\n", query);
            for (i, result) in results.iter().enumerate() {
                println!("{}. {}", i + 1, result);
            }
            return results;
        }
    }

}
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
            let jk_anime = JkAnime::new().unwrap();
            let query = ask_search_query(&jk_anime);
            
            let selection = question("Enter the number of the result you want to select: ");
            let selection: usize = selection.parse().unwrap();
            if selection == 0 || selection > query.len() {
                println!("Invalid selection!");
                return;
            }
            let rst = &query[selection - 1];
            print!("Selected result: {}\n", rst);
            let info = jk_anime.get_details(rst);
            if info.is_err() {
                println!("Error fetching details: {}", info.unwrap_err());
                return;
            }
            let info = info.unwrap();
            println!("Title: {}", info.title);
            println!("Episodes: {:?}", info.episodes);
            println!("Duration: {:?}", info.duration);
            println!("Status: {:?}", info.status);
            println!("Score: {:?}", info.score);
            println!("Episodes List: {:?}", info.episodes_list);
            let download_choice = question("Do you want to download the episodes? (y/n): ");
            if download_choice.to_lowercase() == "y" {
                for episode_url in info.episodes_list {
                    println!("Downloading episode: {}", episode_url);
                    // tpdo
                } 
            } else {
                println!()
            }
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
