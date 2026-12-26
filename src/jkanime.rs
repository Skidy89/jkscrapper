pub mod jkanime {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use regex::Regex;
    use reqwest::{
        Url,
        header::{HeaderMap, HeaderValue},
    };
    use scraper::{ElementRef, Html, Selector};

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
        // change to Vec<string>
        pub episodes_list: Vec<String>,
    }
    fn text(el: ElementRef) -> String {
        el.text().collect::<String>().trim().to_string()
    }
    fn f_text(scope: ElementRef, css: &str) -> Option<String> {
        scope
            .select(&Selector::parse(css).unwrap())
            .next()
            .map(|e| e.text().collect::<String>().trim().to_string())
    }
    fn f_attr(scope: ElementRef, css: &str, attr: &str) -> Option<String> {
        scope
            .select(&Selector::parse(css).unwrap())
            .next()
            .and_then(|e| e.value().attr(attr))
            .map(str::to_string)
    }
    impl JkAnime {
        pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
            let mut headers = HeaderMap::new();
            headers.insert("User-Agent", HeaderValue::from_static("Mozilla/5.0"));
            headers.insert("Accept", HeaderValue::from_static("text/html"));
            let client = reqwest::blocking::Client::builder()
                .default_headers(headers)
                .cookie_store(true)
                .build()?;
            Ok(Self { client })
        }
        fn make_request(&self, url: &str) -> Result<String, Box<dyn std::error::Error>> {
            let response = self.client.get(url).send()?;
            let status = response.status();
            let html = response.text()?;
            if status.is_success() {
                Ok(html)
            } else {
                Err(format!("Request failed with status: {}", status).into())
            }
        }
        pub fn fetch_image(&self, url: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
            let response = self
                .client
                .get(url)
                .header("Referer", "https://jkanime.net/")
                .header("Accept", "image/avif,image/webp,image/*,*/*;q=0.8")
                .send()?
                .error_for_status()?;
            let status = response.status();
            if !status.is_success() {
                return Err(format!("Request failed with status: {}", status).into());
            }
            Ok(response.bytes()?.to_vec())
        }

        pub fn search(&self, query: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            let url = format!("https://jkanime.net/buscar/{}", query);
            let response = self.make_request(&url)?;
            let document = Html::parse_document(&response);
            let selector = Selector::parse(".anime__item h5 a").unwrap();
            Ok(document
                .select(&selector)
                .map(|element| element.value().attr("href").unwrap().to_string())
                .collect())
        }

        pub fn get_details(&self, url: &str) -> Result<Anime, Box<dyn std::error::Error>> {
            let response = self.make_request(url)?;
            let document = Html::parse_document(&response);
            let r = document.root_element();
            let id = f_attr(r, "#guardar-anime", "data-anime").unwrap_or_default();
            let csrf = f_attr(r, r#"meta[name="csrf-token"]"#, "content");
            let selector = Selector::parse(".anime_data").unwrap();
            let data = r.select(&selector).next().ok_or("couldnt find data")?;
            let li = |label: &str| -> Option<String> {
                let sel = Selector::parse("li").unwrap();
                data.select(&sel).find_map(|li| {
                    let t = li.text().collect::<String>().trim().to_string();
                    t.strip_prefix(label)
                        .map(|rest| rest.trim_start_matches(':').trim().to_string())
                })
            };
            let image =
                f_attr(r, ".anime_pic img", "src").or_else(|| f_attr(r, ".movpic img", "src"));
            let kind = f_text(data, r#"li[rel="tipo"]"#)
                .map(|t| t.replace("Tipo:", "").trim().to_string())
                .filter(|t| !t.is_empty());
            let genres = data
                .select(&Selector::parse(r#"a[href*="/genero/"]"#).unwrap())
                .map(text)
                .collect();
            let episodes_list = match csrf {
                Some(_) if !id.is_empty() => self.fetch_episodes(&id, &csrf.unwrap(), url)?,
                _ => Vec::new(),
            };
            Ok(Anime {
                id,
                title: f_text(r, ".anime_info h3").unwrap_or_default(),
                image,
                synopsis: f_text(r, ".anime_info .scroll"),
                kind,
                genres,
                studio: f_text(data, r#"a[href*="/studio/"]"#),
                season: f_text(data, r#"a[href*="/temporada/"]"#),
                language: f_text(data, r#"a[href*="/idioma/"]"#),
                episodes: li("Episodios:").and_then(|s| s.parse().ok()),
                duration: li("Duracion:"),
                status: f_text(data, ".enemision"),
                score: li("Puntuación:").and_then(|s| s.parse().ok()),
                episodes_list,
            })
        }
        fn fetch_episodes(
            &self,
            anime_id: &str,
            token: &str,
            page_url: &str,
        ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            let page_url = Url::parse(page_url)?;
            let anime_path = page_url.path().trim_end_matches('/').to_string();
            let origin = page_url.origin().ascii_serialization();
            /*println!(
                "Using Token: {} for anime_id: {} at page_url: {}",
                token, anime_id, page_url
            );*/

            let mut episodes: Vec<String> = Vec::new();
            let mut total = u64::MAX;
            let mut page = 1;

            while (episodes.len() as u64) < total {
                let endpoint = format!("{origin}/ajax/episodes/{anime_id}/{page}");

                let response = self
                    .client
                    .post(&endpoint)
                    .header("X-Requested-With", "XMLHttpRequest")
                    .header("Referer", page_url.as_str())
                    .form(&[("_token", token)])
                    .send()?;

                if !response.status().is_success() {
                    return Err(format!("HTTP {}: {endpoint}", response.status()).into());
                }

                let payload: serde_json::Value = serde_json::from_str(&response.text()?)?;
                let data = payload["data"]
                    .as_array()
                    .ok_or_else(|| format!("invalid response from episodes: {endpoint}"))?;

                if let Some(t) = payload["total"].as_u64() {
                    total = t;
                }

                for item in data {
                    let number = match &item["number"] {
                        serde_json::Value::Number(n) => Some(n.to_string()),
                        serde_json::Value::String(s) => Some(s.clone()),
                        _ => None,
                    };
                    if let Some(n) = number {
                        episodes.push(format!("{origin}{anime_path}/{}/", urlencoding::encode(&n)));
                    }
                }

                if data.is_empty() {
                    break;
                }
                page += 1;
            }

            Ok(episodes)
        }
        pub fn request_download(
            &self,
            episode: &str,
        ) -> Result<String, Box<dyn std::error::Error>> {
            let html = self
                .client
                .get(episode)
                .send()?
                .error_for_status()?
                .text()?;

            let mut errors = Vec::new();
            for (name, player) in [("desu", "um"), ("magi", "umv")] {
                let re = Regex::new(&format!(r#"src="?([^"\s>]*/jkplayer/{player}\?[^"\s>]+)"#))?;
                let Some(caps) = re.captures(&html) else {
                    errors.push(format!("{name}: iframe not found"));
                    continue;
                };
                match self.player_m3u8(&caps[1]) {
                    Ok(url) => return Ok(url),
                    Err(e) => errors.push(format!("{name}: {e}")),
                }
            }
            Err(errors.join("; ").into())
        }
        fn player_m3u8(&self, src: &str) -> Result<String, Box<dyn std::error::Error>> {
            let player_url = Url::parse("https://jkanime.net")?.join(src)?;
            let html = self.make_request(player_url.as_str())?;

            let re = Regex::new(r#"url:\s*atob\(['"]([^'"]+)['"]\)"#)?;
            if let Some(caps) = re.captures(&html) {
                return Ok(String::from_utf8(STANDARD.decode(&caps[1])?)?);
            }
            let doc = Html::parse_document(&html);
            f_attr(doc.root_element(), r#"source[src*=".m3u8"]"#, "src")
                .ok_or_else(|| "couldnt find m3u8 url".into())
        }
    }
}
