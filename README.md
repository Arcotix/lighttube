# LightTube

<p align="center">
  <img src="packaging/local.lighttube.App.svg" width="144" alt="LightTube logo">
  <br>
  A front end for YT-DLP written in Rust <img src="https://rust-lang.org/static/images/rust-logo-blk.svg" width="18" alt="Rust logo">, made to be a blazing fast and light on memory alternative to YouTube
</p>

## 📦 Dependencies

```sh
# Arch Linux
sudo pacman -S gtk4 mpv yt-dlp curl coreutils
```

```sh
# Debian
sudo apt install libgtk-4-1 mpv yt-dlp curl coreutils ca-certificates
```

On Debian, YouTube playback may require a newer yt-dlp with JavaScript support. [yt-dlp setup guide](https://github.com/yt-dlp/yt-dlp/wiki/EJS)

## ⏱️ Benchmarks

| Metric | Result |
| --- | ---: |
| Startup to window appearing | 0.138 s |
| Startup RAM | 31 MB |

Startup time benchmarked on a Ryzen 5 5500U.

## 🖼️ Gallery

![LightTube search results for FloatHeadPhysics, with video thumbnails and durations](docs/images/floatheadphysics-search.png)

![LightTube watch history with sample videos from Veritasium and FloatHeadPhysics](docs/images/physics-watch-history.png)
