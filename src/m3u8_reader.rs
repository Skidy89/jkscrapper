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
    };

    const TEMP_DIR: &str = "temp";
    const DOWNLOAD_DIR: &str = "downloads";
    const WORKERS: usize = 4;
    // https://stackoverflow.com/questions/63810977/strange-behavior-when-adding-the-send-trait-to-a-boxed-trait-object
    type BoxErr = Box<dyn Error + Send + Sync>;

    pub struct M3u8Reader {
        client: Client,
    }
    pub struct DownloadOptions {
        pub name: String,
        pub urls: Vec<String>,
    }

    impl M3u8Reader {
        pub fn new() -> Result<Self, BoxErr> {
            let mut headers = HeaderMap::new();
            headers.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0"));
            headers.insert(REFERER, HeaderValue::from_static("https://jkanime.net/"));

            let client = Client::builder().default_headers(headers).build()?;
            Ok(Self { client })
        }

        pub fn read_m3u8(&self, url: &str) -> Result<Vec<String>, BoxErr> {
            let text = self.client.get(url).send()?.error_for_status()?.text()?;
            let base = Url::parse(url)?;
            let lines: Vec<&str> = text.lines().map(str::trim).collect();

            if text.contains("#EXT-X-STREAM-INF") {
                let mut best: Option<(u64, &str)> = None;
                for (n, line) in lines.iter().enumerate() {
                    let Some(attrs) = line.strip_prefix("#EXT-X-STREAM-INF:") else {
                        continue;
                    };
                    let bw: u64 = attrs
                        .split(',')
                        .find_map(|a| a.strip_prefix("BANDWIDTH="))
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                    let uri = lines
                        .get(n + 1)
                        .copied()
                        .filter(|l| !l.is_empty() && !l.starts_with('#'));
                    if let Some(uri) = uri
                        && best.is_none_or(|(b, _)| bw > b)
                    {
                        best = Some((bw, uri));
                    }
                }
                let (_, uri) = best.ok_or("no var found")?;
                return self.read_m3u8(base.join(uri)?.as_str());
            }

            lines
                .iter()
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|l| Ok(base.join(l)?.to_string()))
                .collect()
        }

        pub fn download(&self, urls: &[String], path: &str, epi_name: &str) -> Result<(), BoxErr> {
            fs::create_dir_all(TEMP_DIR)?;
            fs::create_dir_all(DOWNLOAD_DIR)?;
            fs::create_dir_all(format!("{DOWNLOAD_DIR}/{epi_name}"))?;

            let result = self
                .fetch_all(urls)
                .and_then(|_| self.merge(urls.len(), path, epi_name));
            let _ = fs::remove_dir_all(TEMP_DIR);
            result
        }

        fn fetch_all(&self, urls: &[String]) -> Result<(), BoxErr> {
            let next = AtomicUsize::new(0);
            let failed = AtomicBool::new(false);
            let workers = WORKERS.min(urls.len());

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
                                let bytes =
                                    self.client.get(url).send()?.error_for_status()?.bytes()?;
                                let part = format!("{TEMP_DIR}/{i}.ts.part");
                                fs::write(&part, &bytes)?;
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
                    let r = h
                        .join()
                        .unwrap_or_else(|_| Err("un hilo hizo panic".into()));
                    if let Err(e) = r {
                        err.get_or_insert(e);
                    }
                }
                match err {
                    Some(e) => Err(e),
                    None => Ok(()),
                }
            })
        }

        fn merge(&self, total: usize, path: &str, epi_name: &str) -> Result<(), BoxErr> {
            let o = format!("{DOWNLOAD_DIR}/{epi_name}/{path}");
            if Path::new(&o).exists() {
                return Err(format!("file {o} already exists").into());
            }
            let f = Path::new(DOWNLOAD_DIR).join(epi_name).join(path);
            if f.exists() {
                return Err(format!("file {} already exists", f.display()).into());
            }
            let part = f.with_extension("part");
            let mut out = BufWriter::new(File::create(&part)?);

            for i in 0..total {
                let seg = format!("{TEMP_DIR}/{i}.ts");
                let mut file = File::open(&seg).map_err(|e| format!("missing {seg}: {e}"))?;
                io::copy(&mut file, &mut out)?;
            }
            out.flush()?;
            drop(out);

            fs::rename(&part, &f)?;
            Ok(())
        }
    }
}
