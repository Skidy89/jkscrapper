pub mod jkanime {
    use reqwest::header::{HeaderMap, HeaderValue};
    use scraper::{Html, Selector};

    pub struct JkAnime {
        client: reqwest::blocking::Client,
    }
    #[derive(Debug)]
    pub struct Anime {
        pub id: String,
        pub title: String,
        pub image: Option<String>,
        pub synopsis: Option<String>,
        pub kind: Option<String>,
        pub genres: Vec<String>,
        pub studio: Option<String>,
        pub season: Option<String>,
        pub language: Option<String>,
        pub episodes: Option<u32>,
        pub duration: Option<String>,
        pub status: Option<String>,
        pub score: Option<f64>,
        pub episodes_list: Vec<String>,
    }

    impl JkAnime {
        pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
            let mut headers = HeaderMap::new();
            headers.insert("User-Agent", HeaderValue::from_static("Mozilla/5.0"));
            headers.insert("Accept", HeaderValue::from_static("text/html"));
            let client = reqwest::blocking::Client::builder()
                .default_headers(headers)
                .build()?;
            Ok(Self { client })
        }
        pub fn search(&self, query: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            let url = format!("https://jkanime.net/buscar/{}", query);
            let response = self.client.get(&url).send()?;
            let status = response.status();
            let html = response.text()?;
            let document = Html::parse_document(&html);
            eprintln!("{status} - {} bytes - {url}", html.len());
            let selector = Selector::parse(".anime__item h5 a").unwrap();
            Ok(document
                .select(&selector)
                .map(|element| element.value().attr("href").unwrap().to_string())
                .collect())
        }
    }
}
