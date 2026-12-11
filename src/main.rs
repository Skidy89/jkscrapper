use crate::m3u8_reader::m3u8_reader::M3u8Reader;
use crate::utils::{question, sanitize_name};
pub mod jkanime;
pub mod m3u8_reader;
pub mod utils;
use crate::jkanime::jkanime::JkAnime;

fn ask_search_query(n: &JkAnime) -> Vec<String> {
    let query = question("Enter your search query: ");
    let results = n.search(&query);
    if results.is_err() {
        println!("Error searching: {}", results.unwrap_err());
        ask_search_query(n)
    } else {
        let results = results.unwrap();
        if results.is_empty() {
            println!("No results found for '{}'", query);
            ask_search_query(n)
        } else {
            println!("Search results for '{}':\n", query);
            for (i, result) in results.iter().enumerate() {
                println!("{}. {}", i + 1, result);
            }
            results
        }
    }
}

fn ask_episode_selection(episodes: &[String]) -> Vec<String> {
    println!("Available episodes:");
    for (i, episode) in episodes.iter().enumerate() {
        println!("{}. {}", i + 1, episode);
    }
    let selection =
        question("Enter the numbers of the episodes you want to download (comma separated): ");
    let selections: Vec<usize> = selection
        .split(',')
        .filter_map(|s| s.trim().parse::<usize>().ok())
        .collect();
    let mut selected_episodes = Vec::new();
    for s in selections {
        if s > 0 && s <= episodes.len() {
            selected_episodes.push(episodes[s - 1].clone());
        } else {
            println!("Invalid selection: {}", s);
        }
    }
    selected_episodes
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
            println!("Selected result: {}\n", rst);
            let info = jk_anime.get_details(rst);
            if info.is_err() {
                println!("Error fetching details: {}", info.unwrap_err());
                return;
            }
            let info = info.unwrap();
            let episodes_list: String = info
                .episodes_list
                .iter()
                .enumerate()
                .map(|(i, e)| format!("{}. {}", i + 1, e))
                .collect::<Vec<String>>()
                .join("\n");

            print!(
                "Fetched Successfully!
Title: {}
Episodes: {:?}
Duration: {:?}
Status: {:?}
Score: {:?}
Episodes List: {}
",
                info.title, info.episodes, info.duration, info.status, info.score, episodes_list
            );
            let selected_episodes = ask_episode_selection(&info.episodes_list);
            let download_choice = question("Do you want to download the episodes? (y/n): ");
            if download_choice.to_lowercase() == "y" {
                for episode_url in selected_episodes {
                    let m_link = jk_anime.request_download(&episode_url);
                    if m_link.is_err() {
                        println!("Error fetching download link: {}", m_link.unwrap_err());
                        continue;
                    }
                    let m_link = m_link.unwrap();
                    println!("Fetched download link: {}\n", m_link);
                    let m3u8_reader = M3u8Reader::new().unwrap();
                    let urls = m3u8_reader.read_m3u8(&m_link);
                    if urls.is_err() {
                        println!("Error reading m3u8: {}", urls.unwrap_err());
                        continue;
                    }
                    let urls = urls.unwrap();
                    println!("Fetched {} segment URLs\n", urls.len());
                    let episode = episode_url
                        .trim_end_matches('/')
                        .rsplit('/')
                        .next()
                        .unwrap_or("episode");

                    let folder = sanitize_name(&info.title);
                    let file_name = format!(
                        "{}.ts",
                        sanitize_name(&format!("{} - {}", info.title, episode))
                    );

                    println!("Downloading episode: {}\n", episode);
                    let d = m3u8_reader.download(&urls, &file_name, &folder);
                    if d.is_err() {
                        println!("Error downloading: {}", d.unwrap_err());
                        continue;
                    }
                    println!("Downloaded {} successfully!", episode);
                }
            } else {
                println!("Exiting...");
                std::process::exit(0);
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
