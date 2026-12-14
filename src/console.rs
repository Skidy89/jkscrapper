pub mod console {
    use std::io::{self, Write};
    use std::time::{Duration, Instant};

    use crate::jkanime::jkanime::JkAnime;
    use crate::m3u8_reader::m3u8_reader::M3u8Reader;

    fn question(prompt: &str) -> String {
        print!("{}", prompt);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim().to_string()
    }

    pub struct Console {
        jkanime: JkAnime,
        m3u8: M3u8Reader,
    }

    impl Console {
        pub fn new() -> Self {
            let jk_anime = JkAnime::new();
            let m3u8_reader = M3u8Reader::new();
            if jk_anime.is_err() || m3u8_reader.is_err() {
                panic!("Failed to initialize");
            }
            let mut m3u8_reader = m3u8_reader.unwrap();
            m3u8_reader.set_stuff();
            Self {
                jkanime: jk_anime.unwrap(),
                m3u8: m3u8_reader,
            }
        }
        fn ask_choice(&self) -> String {
            question("Enter your choice: ")
        }
        fn with_sleep(&self, seconds: u64) {
            std::thread::sleep(Duration::from_secs(seconds));
        }
        pub fn start(&mut self) {
            println!(
                "Welcome to the jkAnime Scrapper!
    What would you like to do?
    1. Search
    2. Settings
    3. Current Settings
    4. Exit"
            );
            let choice = self.ask_choice();
            match choice.as_str() {
                "1" => self.search(),
                "2" => self.settings(),
                "3" => self.current_settings(),
                "4" => {
                    println!("Exiting...");
                    std::process::exit(0);
                }
                _ => {
                    println!("thats not a valid choice!!");
                    self.with_sleep(2);
                    self.start();
                }
            }
        }
        fn current_settings(&mut self) {
            let d = self.m3u8.get_stuff();
            println!(
                "Current Settings:
Download Path: {}
Download Threads: {}
Retry Attempts: {}
",
                d.1, d.2, d.3
            );
            self.with_sleep(5);
            self.start();
        }
        fn settings(&mut self) {
            print!(
                "Settings Menu:
1. Set download path
2. Set download threads
3. Set retry attempts
4. Back to main menu
"
            );
            let choice = self.ask_choice();
            match choice.as_str() {
                "1" => {
                    let p = question("Enter your download path: ");
                    let r = self.m3u8.set_download_path(&p);
                    if r.is_err() {
                        println!("Error setting download path: {}", r.unwrap_err());
                        self.with_sleep(2);
                        self.settings();
                        return;
                    }
                    print!("Download path set to: {}\n", self.m3u8.get_download_path());
                    self.with_sleep(2);
                    self.settings();
                }
                "2" => {
                    let t = question("Enter number of download threads: ");
                    let t = t.parse::<usize>();
                    if t.is_err() {
                        println!("Invalid number of threads!");
                        self.with_sleep(2);
                        self.settings();
                        return;
                    }
                    let f = t.unwrap();
                    if f == 0 {
                        println!("Number of threads cannot be 0!");
                        self.with_sleep(2);
                        self.settings();
                        return;
                    }
                    if f >= 10 {
                        print!(
                            "Warning: Setting threads to 10 may cause issues with some servers. Proceed? (y/n): "
                        );
                        let proceed = self.ask_choice();
                        if proceed.to_lowercase() != "n" {
                            println!("Aborting setting threads to 10.");
                            self.with_sleep(2);
                            self.settings();
                        }
                    }
                    self.m3u8.set_workers(f);
                    print!("Download threads set to: {}\n", self.m3u8.get_workers());
                    self.with_sleep(2);
                    self.settings();
                }
                "3" => {
                    let r = question("Enter number of retry attempts: ");
                    let r = r.parse::<usize>();
                    if r.is_err() {
                        println!("Invalid number of retry attempts!");
                        self.with_sleep(2);
                        self.settings();
                        return;
                    }
                    let f = r.unwrap();
                    if f == 0 {
                        println!("Number of retry attempts cannot be 0!");
                        self.with_sleep(2);
                        self.settings();
                        return;
                    }
                    if f >= 10 {
                        print!(
                            "Warning: Please avoid putting more than 10 retry attempts, as it may lead to slow requests each time. Proceed? (y/n): "
                        );
                        let proceed = self.ask_choice();
                        if proceed.to_lowercase() != "n" {
                            println!("Aborting setting retry attempts to 10.");
                            self.with_sleep(2);
                            self.settings();
                        }
                    }
                    self.m3u8.set_retry_attempts(f);
                    print!(
                        "Retry attempts set to: {}\n",
                        self.m3u8.get_retry_attempts()
                    );
                    self.with_sleep(2);
                    self.settings();
                }
                "4" => self.start(),
                _ => {
                    println!("thats not a valid choice!!");
                    self.with_sleep(2);
                    self.settings();
                }
            }
        }
        fn search(&mut self) {
            let query = question("Enter your search query: ");
            if query.trim().is_empty() {
                println!("invalid search query!");
                self.with_sleep(2);
                self.search();
            }
            let s = self.jkanime.search(&query);
            if s.is_err() {
                println!("Error searching: {}", s.unwrap_err());
                self.with_sleep(2);
                self.search();
                return;
            } else {
                let results = s.unwrap();
                if results.is_empty() {
                    println!("No results found for your query.");
                    self.with_sleep(2);
                    self.search();
                    return;
                }
                print!("Search results for '{}':\n", query);
                for (i, result) in results.iter().enumerate() {
                    println!("{}. {}", i + 1, result);
                }
                self.fetch_anime(&results);
            }
        }
        fn fetch_anime(&mut self, anime: &Vec<String>) {
            let selection = question("Enter the number of the anime you want to fetch: ");
            if selection.trim().is_empty() {
                println!("empty selection!");
                self.with_sleep(2);
                self.fetch_anime(anime);
            }
            let selection: usize = selection.parse().unwrap();
            if selection == 0 || selection > anime.len() {
                println!("Invalid selection!");
                self.with_sleep(2);
                self.fetch_anime(anime);
            } else {
                let selected_anime = &anime[selection - 1];
                if selected_anime.trim().is_empty() {
                    println!("Invalid selection!");
                    self.with_sleep(2);
                    self.fetch_anime(anime);
                    return;
                }
                let episodes = self.jkanime.get_details(selected_anime);
                if episodes.is_err() {
                    println!("Error fetching episodes: {}", episodes.unwrap_err());
                    self.with_sleep(2);
                    self.fetch_anime(anime);
                    return;
                }
                let info = episodes.unwrap();
                let episodes_list: String = info
                    .episodes_list
                    .iter()
                    .enumerate()
                    .map(|(i, e)| format!("{}. {}", i + 1, e))
                    .collect::<Vec<String>>()
                    .join("\n");
                print!(
                    "Fetched Successfully!
Image: {:?}
Title: {}
Episodes: {:?}
Duration: {:?}
Status: {:?}
Score: {:?}
Episodes List: {}
",
                    info.image,
                    info.title,
                    info.episodes,
                    info.duration,
                    info.status,
                    info.score,
                    episodes_list
                );
                self.select_episodes(&info.episodes_list, &info.title);
            }
        }
        fn select_episodes(&mut self, episodes: &Vec<String>, name: &str) {
            let selection = question(
                "Enter the numbers of the episodes you want to select (comma separated): ",
            );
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
                    self.with_sleep(2);
                    self.select_episodes(episodes, name);
                    return;
                }
            }
            if selected_episodes.is_empty() {
                println!("No episodes selected!");
                self.with_sleep(2);
                self.select_episodes(episodes, name);
                return;
            }
            let d = self.m3u8.get_stuff();
            let q = question(&format!(
                "
You have selected the following episodes: {:?}
On path: {}
With {} download threads.
Do you want to proceed with the download? (y/n): ",
                selected_episodes, d.1, d.2
            ));
            match q.as_str() {
                "y" => {
                    self.start_download(&selected_episodes, name);
                }
                "n" => {
                    println!("Aborting download.");
                    self.with_sleep(2);
                    self.start();
                }
                _ => {
                    println!("Invalid choice. Aborting download.");
                    self.with_sleep(2);
                    self.select_episodes(episodes, name);
                }
            }
        }
        fn start_download(&mut self, episodes: &Vec<String>, name: &str) {
            for episode in episodes {
                let r = self.jkanime.request_download(episode);
                if r.is_err() {
                    println!("Error fetching episode URL: {}", r.unwrap_err());
                    self.with_sleep(2);
                    self.start();
                    return;
                }
                let url = r.unwrap();
                let f = self.m3u8.read_m3u8(&url);
                if f.is_err() {
                    println!("Error reading m3u8 file: {}", f.unwrap_err());
                    self.with_sleep(2);
                    self.start();
                    return;
                }
                let urls = f.unwrap();
                let start = Instant::now();
                let ep = crate::utils::get_ep_from_url(episode);
                let r = self.m3u8.download(&urls, name, &ep);
                if r.is_err() {
                    println!("Error downloading episode: {}", r.unwrap_err());
                    self.with_sleep(2);
                    self.start();
                    return;
                }
                let duration = start.elapsed();
                println!("Downloaded episode: {} in {:?}", episode, duration);
            }
            print!("Downloaded all selected episodes successfully!");
            self.with_sleep(2);
            let f = question("Do you want to go to main menu? (y/n)");
            match f.as_str() {
                "y" => {
                    self.start();
                }
                "n" => {
                    println!("Exiting...");
                    self.with_sleep(2);
                    std::process::exit(0);
                }
                _ => {
                    println!("Invalid choice. Exiting...");
                    std::process::exit(0);
                }
            }
        }
    }
}
