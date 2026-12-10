# LightTube

## Technologies used

- <img src="https://rust-lang.org/static/images/rust-logo-blk.svg" width="20" height="20" alt=""> [Rust](https://rust-lang.org/) for the desktop app
- <img src="https://www.gtk.org/assets/img/icons/favicon-32x32.png" width="20" height="20" alt=""> [GTK 4](https://www.gtk.org/) for the interface
- <img src="https://avatars.githubusercontent.com/u/79589310?s=60&amp;v=4" width="20" height="20" alt=""> [yt-dlp](https://github.com/yt-dlp/yt-dlp) for YouTube search and stream resolution
- <img src="https://mpv.io/images/mpv-logo-128-0baae5aa.png" width="20" height="20" alt=""> [mpv](https://mpv.io/) for video playback

## Benchmarks

| Metric | Median |
| --- | ---: |
| Startup to window appearing | 138 ms |
| Idle RAM (process RSS) | 98 MiB |

Release build on a Ryzen 5 5500U running CachyOS (Xvfb, GTK Cairo renderer). Median of 10 warm launches. RAM sampled one second after the window appeared, with no video playing.
