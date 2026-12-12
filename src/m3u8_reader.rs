pub mod m3u8_reader {
    use reqwest::{
        Url,
        blocking::Client,
        header::{HeaderMap, HeaderValue, REFERER, USER_AGENT},
    };
    use std::{
        error::Error,
        fs::{self, File},
        io::{self, BufWriter, Write},
        path::Path,
        sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
        thread,
        time::Duration,
    };

    const TEMP_DIR: &str = "temp";
    const DOWNLOAD_DIR: &str = "downloads";
    const WORKERS: usize = 7;
    // https://stackoverflow.com/questions/63810977/strange-behavior-when-adding-the-send-trait-to-a-boxed-trait-object
    type BoxErr = Box<dyn Error + Send + Sync>;

    pub struct M3u8Reader {
        client: Client,
        download_path: String,
        workers: usize,
    }
    pub struct DownloadOptions {
        pub name: String,
        pub urls: Vec<String>,
    }
    fn sanitize(name: &str) -> String {
        let s: String = name
            .chars()
            .map(|c| match c {
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
                c if c.is_control() => '_',
                c => c,
            })
            .collect();
        s.trim().trim_end_matches('.').to_string()
    }

    impl M3u8Reader {
        pub fn new() -> Result<Self, BoxErr> {
            let mut headers = HeaderMap::new();
            headers.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0"));
            headers.insert(REFERER, HeaderValue::from_static("https://jkanime.net/"));

            let client = Client::builder()
                .default_headers(headers)
                .pool_max_idle_per_host(WORKERS)
                .pool_idle_timeout(Duration::from_secs(90))
                .tcp_keepalive(Duration::from_secs(30))
                .timeout(Duration::from_secs(30))
                .build()?;

            Ok(Self {
                client,
                download_path: String::new(),
                workers: WORKERS,
            })
        }

        pub fn set_download_path(&mut self, path: &str) -> Result<(), BoxErr> {
            if !Path::new(path).exists() {
                return Err(format!("download path {path} does not exist").into());
            }
            self.download_path = path.to_string();
            Ok(())
        }
        pub fn set_workers(&mut self, workers: usize) {
            self.workers = workers;
        }
        pub fn get_workers(&mut self) -> usize {
            if self.workers == 0 {
                println!("Workers is set to 0, using default value: {WORKERS}");
                self.workers = WORKERS;
            }
            self.workers
        }
        pub fn get_download_path(&mut self) -> &str {
            if self.download_path.is_empty() {
                print!("Download path is not set. Using default path: {DOWNLOAD_DIR}\n");
                self.download_path = DOWNLOAD_DIR.to_string();
            }
            &self.download_path
        }
        pub fn get_stuff(&self) -> (&Client, &str, usize) {
            (&self.client, &self.download_path, self.workers)
        }
        pub fn set_stuff(&mut self) -> (&Client, &str, usize) {
            self.get_download_path();
            self.get_workers();
            (&self.client, &self.download_path, self.workers)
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
        pub fn read_m3u8(&self, url: &str) -> Result<Vec<String>, BoxErr> {
            let d = self.make_request(url);
            if d.is_err() {
                return Err(format!("Failed to fetch m3u8 file: {}", d.unwrap_err()).into());
            }
            let text = d.unwrap();
            let base = Url::parse(url)?;

            if text.contains("#EXT-X-STREAM-INF") {
                let mut best: Option<(u64, String)> = None;
                let mut lines = text.lines().map(str::trim);
                while let Some(line) = lines.next() {
                    let Some(attrs) = line.strip_prefix("#EXT-X-STREAM-INF:") else {
                        continue;
                    };
                    let bw = attrs
                        .split(',')
                        .find_map(|a| a.trim().strip_prefix("BANDWIDTH="))
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(0);
                    if let Some(uri) = lines
                        .by_ref()
                        .find(|l| !l.is_empty() && !l.starts_with('#'))
                    {
                        let full = base.join(uri)?.to_string();
                        if best.as_ref().map_or(true, |(b, _)| bw > *b) {
                            best = Some((bw, full));
                        }
                    }
                }
                let (_, variant) = best.ok_or("no variants found")?;
                return self.read_m3u8(&variant);
            }

            if text.contains("#EXT-X-KEY") && !text.contains("METHOD=NONE") {
                return Err("unknown encryption method".into());
            }

            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|l| Ok(base.join(l)?.to_string()))
                .collect()
        }

        pub fn download(
            &self,
            urls: &[String],
            title: &str,
            ep_number: &str,
        ) -> Result<(), BoxErr> {
            let base = if self.download_path.is_empty() {
                DOWNLOAD_DIR
            } else {
                &self.download_path
            };

            let title = sanitize(title);
            let dir = Path::new(base).join(&title);
            fs::create_dir_all(&dir)?;
            fs::create_dir_all(TEMP_DIR)?;

            let final_path = dir.join(format!("{}-{}.ts", title, sanitize(ep_number)));
            let path = final_path.to_str().ok_or("invalid path")?;
            if final_path.exists() {
                return Err(format!("file already exists: {}", final_path.display()).into());
            }

            let result = self.fetch_all(urls);
            if result.is_err() {
                let _ = fs::remove_dir_all(TEMP_DIR);
                return result;
            }
            let result = self.merge(urls.len(), path);
            let _ = fs::remove_dir_all(TEMP_DIR);
            result
        }

        pub fn fetch_all(&self, urls: &[String]) -> Result<(), BoxErr> {
            let next = AtomicUsize::new(0);
            let failed = AtomicBool::new(false);
            let workers = self.workers.min(urls.len());

            thread::scope(|s| {
                let mut handles = Vec::new();
                for _ in 0..workers {
                    handles.push(s.spawn(|| -> Result<(), BoxErr> {
                        while !failed.load(SeqCst) {
                            let i = next.fetch_add(1, SeqCst);
                            let Some(url) = urls.get(i) else {
                                return Ok(());
                            };

                            let run = || -> Result<(), BoxErr> {
                                let mut response =
                                    self.client.get(url).send()?.error_for_status()?;
                                let part = format!("{TEMP_DIR}/{i}.ts.part");
                                let mut file = File::create(&part)?;

                                io::copy(&mut response, &mut file)?;

                                drop(file);

                                fs::rename(&part, format!("{TEMP_DIR}/{i}.ts"))?;
                                Ok(())
                            };
                            if let Err(e) = run() {
                                failed.store(true, SeqCst);
                                return Err(format!("segment {i} ({url}): {e}").into());
                            }
                        }
                        Ok(())
                    }));
                }

                let mut err: Option<BoxErr> = None;
                for h in handles {
                    let r = h.join();
                    if r.is_err() {
                        failed.store(true, SeqCst);
                    }
                    if let Err(e) =
                        r.unwrap_or_else(|e| Err(format!("thread panicked: {e:?}").into()))
                    {
                        err = Some(e);
                    }
                }
                match err {
                    Some(e) => Err(e),
                    None => Ok(()),
                }
            })
        }
        pub fn merge(&self, count: usize, path: &str) -> Result<(), BoxErr> {
            let file = File::create(path)?;
            let mut writer = BufWriter::new(file);
            for i in 0..count {
                let part_path = format!("{TEMP_DIR}/{i}.ts");
                let bytes = fs::read(&part_path)?;
                writer.write_all(&bytes)?;
            }
            writer.flush()?;
            Ok(())
        }
    }
}
