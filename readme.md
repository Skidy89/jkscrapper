# JKS

JKS (JKanime Scrapper) is a fully command line to download episodes from [Jkanime](https://jkanime.net/) while being fully written in rust being fast and efficient

## Why does this project exists?

While making my scrapper for my whatsapp bot, i used the same scrapper to download and send the episodes with ffmpeg
at first it seems to be a clever idea, but jkanime distributes the urls into 3 (as far i know) different servers, wich makes ffmpeg extremely slow
this made me make this project as an excuse for a new project (im putting native binding after i finish)

## How do i use it

Requeriments:

1. [Rust](https://www.rust-lang.org/tools/install) (cargo)
2. Git
3. Stable wifi connection

### Clone the repo

```bash
git clone https://github.com/Skidy89/jkscrapper
cd JKS
cargo build --release
```

## Usage

Run it with cargo:

```bash
cargo run --release
```

or simply run the compiled binary directly, The program is interactive:

## fun stuff

This command-based-cli actually uses 12mb (idle) of ram. being 24mb peak

## TODO

- use [egui](https://www.egui.rs/)
- tests on edge cases
- make a setup wizard
- try to patch all panics and clean up the mess of code
- napi-rs binding
- choose another download PATH

