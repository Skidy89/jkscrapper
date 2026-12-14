pub mod gui {
    use crate::jkanime::jkanime::{self, JkAnime};
    use crate::m3u8_reader::m3u8_reader;
    use eframe::egui;
    use std::time::Instant;
    use std::{
        sync::{
            Arc, Mutex,
            mpsc::{Receiver, Sender, channel},
        },
        thread,
    };

    #[derive(Clone, Copy, PartialEq)]
    enum Tab {
        Search,
        Settings,
    }

    #[derive(Clone)]
    struct Details {
        title: String,
        image: Option<String>,
        episodes: String,
        duration: String,
        status: String,
        score: String,
        episodes_list: Vec<String>,
    }

    enum Msg {
        Search(Result<Vec<String>, String>),
        Details(Result<Details, String>),
        Log(String),
        DownloadDone,
        Cover(Result<egui::ColorImage, String>),
    }

    fn clean(s: String) -> String {
        let s = s.trim();
        if s == "None" {
            return "—".to_string();
        }
        let s = s
            .strip_prefix("Some(")
            .and_then(|x| x.strip_suffix(')'))
            .unwrap_or(s);
        s.trim_matches('"').to_string()
    }

    pub struct Gui {
        pub jk: Arc<Mutex<JkAnime>>,
        pub m3u8: Arc<Mutex<m3u8_reader::M3u8Reader>>,
        m: Sender<Msg>,
        r: Receiver<Msg>,
        log: Vec<String>,
        path: String,
        threads: String,
        retries: String,
        busy: Option<String>,
        check: Vec<bool>,
        query: String,
        tab: Tab,
        details: Option<Details>,
        results: Vec<String>,
        selected_result: Option<usize>,
        path_in: String,
        threads_in: String,
        retries_in: String,
        image: Option<egui::TextureHandle>,
        loading_image: bool,
    }

    impl Gui {
        fn new() -> Result<Self, String> {
            let jk =
                jkanime::JkAnime::new().map_err(|_| "Error initializing JkAnime".to_string())?;
            let mut m3u8 = m3u8_reader::M3u8Reader::new()
                .map_err(|_| "Error initializing M3u8Reader".to_string())?;
            m3u8.set_stuff();
            let (m, r) = channel();

            let mut gui = Self {
                jk: Arc::new(Mutex::new(jk)),
                m3u8: Arc::new(Mutex::new(m3u8)),
                log: Vec::new(),
                path: String::new(),
                threads: String::new(),
                retries: String::new(),
                path_in: String::new(),
                threads_in: String::new(),
                retries_in: String::new(),
                busy: None,
                query: String::new(),
                tab: Tab::Search,
                details: None,
                results: Vec::new(),
                selected_result: None,
                m,
                r,
                check: Vec::new(),
                image: None,
                loading_image: false,
            };
            gui.refresh_settings();
            Ok(gui)
        }

        pub fn run() -> Result<(), eframe::Error> {
            let opts = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([720.0, 780.0])
                    .with_min_inner_size([480.0, 420.0]),
                ..Default::default()
            };
            eframe::run_native(
                "JKScrapper",
                opts,
                Box::new(|cc| {
                    egui_extras::install_image_loaders(&cc.egui_ctx);
                    let app = Gui::new()?;
                    Ok(Box::new(app))
                }),
            )
        }

        pub fn log(&mut self, message: String) {
            self.log.push(message);
        }

        fn poll_messages(&mut self, ctx: &egui::Context) {
            while let Ok(msg) = self.r.try_recv() {
                match msg {
                    Msg::Search(result) => {
                        self.busy = None;
                        match result {
                            Ok(results) => {
                                if results.is_empty() {
                                    self.log("No results found.".to_string());
                                } else {
                                    self.log(format!("Found {} results.", results.len()));
                                }
                                self.results = results;
                                self.selected_result = None;
                                self.details = None;
                                self.image = None;
                                self.loading_image = false;
                            }
                            Err(e) => self.log(format!("Error searching: {}", e)),
                        }
                    }
                    Msg::Cover(result) => {
                        self.loading_image = false;
                        match result {
                            Ok(img) => {
                                self.image = Some(ctx.load_texture(
                                    "cover",
                                    img,
                                    egui::TextureOptions::default(),
                                ));
                            }
                            Err(e) => self.log(format!("Error loading cover: {e}")),
                        }
                    }
                    Msg::Details(result) => {
                        self.busy = None;
                        match result {
                            Ok(details) => {
                                self.check = vec![false; details.episodes_list.len()];
                                self.log(format!("Fetched: {}", details.title));
                                if let Some(url) = details.image.clone() {
                                    self.get_image(ctx, url);
                                }
                                self.details = Some(details);
                                self.image = None;
                                self.loading_image = false;
                            }
                            Err(e) => self.log(format!("Error fetching details: {}", e)),
                        }
                    }
                    Msg::Log(message) => self.log(message),
                    Msg::DownloadDone => self.busy = None,
                }
            }
        }

        fn refresh_settings(&mut self) {
            let (d, w, r) = {
                let q = self.m3u8.lock().unwrap();
                let w = q.get_stuff();
                (format!("{}", w.1), format!("{}", w.2), format!("{}", w.3))
            };
            self.path_in = d.clone();
            self.threads_in = w.clone();
            self.retries_in = r.clone();
            self.path = d;
            self.threads = w;
            self.retries = r;
        }

        fn get_search(&mut self, ctx: &egui::Context) {
            let query = self.query.trim().to_string();
            if query.is_empty() {
                self.log("Invalid search query!".to_string());
                return;
            }
            self.busy = Some(format!("Searching '{query}'..."));
            self.results.clear();
            self.selected_result = None;
            self.details = None;

            let (jk, tx, ctx) = (self.jk.clone(), self.m.clone(), ctx.clone());
            thread::spawn(move || {
                let res = jk.lock().unwrap().search(&query).map_err(|e| e.to_string());
                let _ = tx.send(Msg::Search(res));
                ctx.request_repaint();
            });
        }

        fn get_details(&mut self, ctx: &egui::Context, index: usize) {
            let Some(anime) = self.results.get(index).cloned() else {
                return;
            };
            self.selected_result = Some(index);
            self.busy = Some("Fetching episodes...".into());
            let (jk, tx, ctx) = (self.jk.clone(), self.m.clone(), ctx.clone());
            thread::spawn(move || {
                let res = jk
                    .lock()
                    .unwrap()
                    .get_details(&anime)
                    .map(|info| {
                        let image = clean(format!("{:?}", info.image));
                        Details {
                            title: format!("{}", info.title),
                            image: if image.is_empty() || image == "—" {
                                None
                            } else {
                                Some(image)
                            },
                            episodes: clean(format!("{:?}", info.episodes)),
                            duration: clean(format!("{:?}", info.duration)),
                            status: clean(format!("{:?}", info.status)),
                            score: clean(format!("{:?}", info.score)),
                            episodes_list: info
                                .episodes_list
                                .iter()
                                .map(|e| e.to_string())
                                .collect(),
                        }
                    })
                    .map_err(|e| e.to_string());
                let _ = tx.send(Msg::Details(res));
                ctx.request_repaint();
            });
        }
        fn get_image(&mut self, ctx: &egui::Context, url: String) {
            self.loading_image = true;
            let (jk, tx, ctx) = (self.jk.clone(), self.m.clone(), ctx.clone());
            thread::spawn(move || {
                let res = (|| -> Result<egui::ColorImage, String> {
                    let bytes = jk
                        .lock()
                        .unwrap()
                        .fetch_image(&url)
                        .map_err(|e| e.to_string())?;
                    let img = image::load_from_memory(&bytes)
                        .map_err(|e| e.to_string())?
                        .to_rgba8();
                    let size = [img.width() as usize, img.height() as usize];
                    Ok(egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
                })();
                let _ = tx.send(Msg::Cover(res));
                ctx.request_repaint();
            });
        }

        fn start_download(&mut self, ctx: &egui::Context, eps: Vec<String>, name: String) {
            self.busy = Some("Downloading...".into());
            self.log(format!("Starting download of {} episodes...", eps.len()));
            let (jk, m3u8, tx, ctx) = (
                self.jk.clone(),
                self.m3u8.clone(),
                self.m.clone(),
                ctx.clone(),
            );
            thread::spawn(move || {
                let log = |s: String| {
                    let _ = tx.send(Msg::Log(s));
                    ctx.request_repaint();
                };

                for episode in &eps {
                    log(format!("Fetching stream for {episode}..."));

                    let url = match jk.lock().unwrap().request_download(episode) {
                        Ok(u) => u,
                        Err(e) => {
                            log(format!("Error fetching episode URL: {e}"));
                            break;
                        }
                    };

                    let reader = m3u8.lock().unwrap();
                    let urls = match reader.read_m3u8(&url) {
                        Ok(u) => u,
                        Err(e) => {
                            log(format!("Error reading m3u8 file: {e}"));
                            break;
                        }
                    };

                    let start = Instant::now();
                    let ep_num = crate::utils::get_ep_from_url(episode);
                    match reader.download(&urls, &name, &ep_num) {
                        Ok(_) => log(format!(
                            "Downloaded episode: {episode} in {:?}",
                            start.elapsed()
                        )),
                        Err(e) => {
                            log(format!("Error downloading episode: {e}"));
                            break;
                        }
                    }
                }

                log("Download finished.".into());
                let _ = tx.send(Msg::DownloadDone);
                ctx.request_repaint();
            });
        }

        fn t_search(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 80.0).max(120.0);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Search anime...")
                        .desired_width(w),
                );
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Search").clicked() || enter {
                    self.get_search(ctx);
                }
            });

            let mut on_click = None;
            if !self.results.is_empty() {
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Results").strong());
                egui::ScrollArea::vertical()
                    .id_salt("results_scroll")
                    .max_height(140.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (i, result) in self.results.iter().enumerate() {
                            let selected = self.selected_result == Some(i);
                            if ui.selectable_label(selected, result).clicked() {
                                on_click = Some(i);
                            }
                        }
                    });
            }
            if let Some(i) = on_click {
                self.get_details(ctx, i);
            }

            let Some(d) = self.details.clone() else {
                return;
            };
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            ui.horizontal_top(|ui| {
                if let Some(tex) = &self.image {
                    ui.add(
                        egui::Image::new(tex)
                            .max_size(egui::vec2(140.0, 200.0))
                            .corner_radius(6.0),
                    );
                    ui.add_space(8.0);
                } else if self.loading_image {
                    ui.add_sized([140.0, 200.0], egui::Spinner::new());
                    ui.add_space(8.0);
                }
                ui.vertical(|ui| {
                    ui.heading(&d.title);
                    ui.add_space(4.0);
                    egui::Grid::new("info_grid")
                        .num_columns(2)
                        .spacing([14.0, 4.0])
                        .show(ui, |ui| {
                            for (k, v) in [
                                ("Episodes", &d.episodes),
                                ("Duration", &d.duration),
                                ("Status", &d.status),
                                ("Score", &d.score),
                            ] {
                                ui.label(egui::RichText::new(k).strong());
                                ui.label(v);
                                ui.end_row();
                            }
                        });
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Episodes").strong());
                if ui.small_button("Select all").clicked() {
                    self.check.iter_mut().for_each(|c| *c = true);
                }
                if ui.small_button("Select none").clicked() {
                    self.check.iter_mut().for_each(|c| *c = false);
                }
            });

            egui::ScrollArea::vertical()
                .id_salt("episodes")
                .max_height(200.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (i, ep) in d.episodes_list.iter().enumerate() {
                        if let Some(c) = self.check.get_mut(i) {
                            ui.checkbox(c, format!("{}. {}", i + 1, ep));
                        }
                    }
                });

            let selected: Vec<String> = d
                .episodes_list
                .iter()
                .zip(&self.check)
                .filter(|(_, c)| **c)
                .map(|(e, _)| e.clone())
                .collect();

            ui.add_space(8.0);
            ui.separator();
            ui.label(format!(
                "Saving to: {}   |   {} download threads",
                self.path, self.threads
            ));
            ui.add_space(4.0);
            if ui
                .add_enabled(
                    !selected.is_empty(),
                    egui::Button::new(format!("Download {} selected", selected.len()))
                        .min_size(egui::vec2(200.0, 30.0)),
                )
                .clicked()
            {
                self.start_download(ctx, selected, d.title.clone());
            }
        }

        fn t_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
            ui.heading("Settings");
            ui.add_space(8.0);

            egui::Grid::new("settings_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    let w = (ui.available_width() - 20.0).clamp(120.0, 420.0);
                    ui.label("Download path:");
                    ui.add(egui::TextEdit::singleline(&mut self.path_in).desired_width(w));
                    ui.end_row();

                    ui.label("Download threads:");
                    ui.add(egui::TextEdit::singleline(&mut self.threads_in).desired_width(80.0));
                    ui.end_row();

                    ui.label("Retries:");
                    ui.add(egui::TextEdit::singleline(&mut self.retries_in).desired_width(80.0));
                    ui.end_row();
                });

            ui.add_space(10.0);
            if ui
                .add(egui::Button::new("Save settings").min_size(egui::vec2(140.0, 28.0)))
                .clicked()
            {
                let threads = self.threads_in.trim().parse::<usize>();
                let retries = self.retries_in.trim().parse::<usize>();

                match (threads, retries) {
                    (Ok(t), Ok(r)) if t > 0 && r > 0 => {
                        let res = {
                            let mut m3u8 = self.m3u8.lock().unwrap();
                            let res = m3u8.set_download_path(self.path_in.trim());
                            if res.is_ok() {
                                m3u8.set_workers(t);
                                m3u8.set_retry_attempts(r);
                            }
                            res.map_err(|e| e.to_string())
                        };
                        match res {
                            Ok(_) => self.log("Settings saved.".to_string()),
                            Err(e) => self.log(format!("Error setting download path: {e}")),
                        }
                    }
                    _ => {
                        self.log("Threads and retries must be numbers greater than 0.".to_string())
                    }
                }

                self.refresh_settings();
                ctx.request_repaint();
            }
        }
    }

    impl eframe::App for Gui {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            let ctx = ui.ctx().clone();
            self.poll_messages(&ctx);
            ctx.set_theme(egui::ThemePreference::Dark);

            egui::Panel::top("top_panel").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.tab, Tab::Search, "Search");
                    ui.selectable_value(&mut self.tab, Tab::Settings, "Settings");
                    if let Some(busy) = &self.busy {
                        ui.separator();
                        ui.spinner();
                        ui.label(busy);
                    }
                });
            });

            egui::Panel::bottom("log").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Log").strong());
                    if ui.small_button("Clear").clicked() {
                        self.log.clear();
                    }
                });
                egui::ScrollArea::vertical()
                    .id_salt("log_scroll")
                    .max_height(120.0)
                    .stick_to_bottom(true)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for line in &self.log {
                            ui.label(line);
                        }
                    });
            });

            egui::CentralPanel::default().show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("main_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_enabled_ui(self.busy.is_none(), |ui| match self.tab {
                            Tab::Search => self.t_search(ui, &ctx),
                            Tab::Settings => self.t_settings(ui, &ctx),
                        });
                    });
            });
        }
    }
}
