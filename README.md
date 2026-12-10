# LightTube

<p align="center">
  <img src="packaging/local.lighttube.App.svg" width="144" alt="LightTube logo">
  <br>
  A front end for YT-DLP written in rust <img src="https://www.rustacean.net/assets/rustacean-orig-noshadow.png" width="18" alt="Ferris the Rustacean">, made to be a blazing fast and light on memory alternative to YouTube
</p>

Tested on Linux x64 and ARM64 (QEMU). Video playback uses mpv with hardware-accelerated GPU decoding. [Download binaries](https://github.com/Arcotix/lighttube/releases)

## Dependencies

```sh
# Arch Linux
sudo pacman -S gtk4 mpv yt-dlp curl coreutils
```

```sh
# Debian
sudo apt install libgtk-4-1 mpv yt-dlp curl coreutils ca-certificates
```

On Debian, YouTube playback may require a newer yt-dlp with JavaScript support. [yt-dlp setup guide](https://github.com/yt-dlp/yt-dlp/wiki/EJS)

## Benchmarks

| Metric | Result |
| --- | ---: |
| Startup to window appearing | 0.138 s |
| Startup RAM | 31 MB |

Startup time benchmarked on a Ryzen 5 5500U.
