# JKS

JKS (JKanime Scrapper) is a fully command line to download episodes from [Jkanime](https://jkanime.net/) while being fully written in rust being fast and efficient

## Why does this project exists?

While making my scrapper for my whatsapp bot, i used the same scrapper to download and send the episodes with ffmpeg
at first it seems to be a clever idea, but jkanime distributes the urls into 3 (as far i know) different servers, wich makes ffmpeg extremely slow
this made me make this project as an excuse for a new project (im putting native binding after i finish)

## Features

- Choose download Path
- Choose download threads
- search and download episodes
- multi downloading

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

## Fun stuff

This command-based-cli actually uses 12mb (idle) of ram. being 24mb peak

## Benchmarks

while my javascript impl downloaded around 160mb on almost 2 minutes. this rust impl improves the speed in 3x almost 4x

Real downloads (160mb around)

```bash
Downloaded episode: https://jkanime.net/umayuru-full-gate/6/ in 8.505194s
Downloaded episode: https://jkanime.net/umayuru-full-gate/7/ in 8.5921101s
Downloaded episode: https://jkanime.net/umayuru-full-gate/8/ in 7.5074196s
```

this download was on **15** download threads, going further might cause a 429 http error.

## IMPORTANT

use this project **locally**, jkanime blocks **datacenters** so, if you planning into putting it as a scrapper, use a reverse proxy instead!

## TODO

- use [egui](https://www.egui.rs/)
- tests on edge cases
- make a setup wizard
- napi-rs binding
