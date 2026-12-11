# LightTube WebView

LightTube WebView opens YouTube in a WebKitGTK view inside the GTK 4 window. The toolbar accepts search terms and YouTube links. YouTube renders the results and plays videos in the same window.

The browser profile lives under `lighttube-webview` in the user's data and cache directories. YouTube handles sign-in through its own page. Google may decline sign-in from an embedded browser. YouTube manages watch history according to the browser session and account settings.

## Build and run

Install Rust 1.88 or newer and the GTK 4 and WebKitGTK 6.0 development packages.

```sh
# Arch Linux
sudo pacman -S --needed base-devel gtk4 webkitgtk-6.0 gst-plugins-good gst-plugins-bad gst-libav

# Debian or Armbian
sudo apt install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev \
  gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav

cargo build --release --locked
./target/release/lighttube-webview
```

Use `--fullscreen` to start in fullscreen. Press **F11** to toggle fullscreen, **Alt+Left** to go back, **Ctrl+L** to focus the search field, or **Ctrl+R** to reload.

To add the app to your desktop menu:

```sh
install -Dm755 target/release/lighttube-webview ~/.local/bin/lighttube-webview
install -Dm644 packaging/local.lighttube.WebView.desktop \
  ~/.local/share/applications/local.lighttube.WebView.desktop
install -Dm644 packaging/local.lighttube.App.svg \
  ~/.local/share/icons/hicolor/scalable/apps/local.lighttube.WebView.svg
```
