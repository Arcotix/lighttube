use gtk::{gdk, gdk_pixbuf, glib, prelude::*};
use url::Url;
use webkit6::{prelude::*, NetworkSession, WebView};

const APP_ID: &str = "local.lighttube.WebView";
const HOME: &str = "https://www.youtube.com/";

fn main() -> glib::ExitCode {
    let fullscreen = std::env::args().any(|arg| arg == "--fullscreen");
    let app = gtk::Application::new(Some(APP_ID), Default::default());
    app.connect_activate(move |app| {
        if let Some(window) = app.active_window() {
            window.present();
        } else {
            build_window(app, fullscreen);
        }
    });
    app.run_with_args(&["lighttube-webview"])
}

fn build_window(app: &gtk::Application, fullscreen: bool) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("LightTube WebView")
        .icon_name(APP_ID)
        .default_width(1056)
        .default_height(680)
        .build();

    let css = gtk::CssProvider::new();
    css.load_from_data(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gtk::prelude::WidgetExt::display(&window),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let data_dir = glib::user_data_dir().join("lighttube-webview");
    let cache_dir = glib::user_cache_dir().join("lighttube-webview");
    let session = NetworkSession::new(
        Some(&data_dir.to_string_lossy()),
        Some(&cache_dir.to_string_lossy()),
    );
    let view = WebView::builder()
        .network_session(&session)
        .vexpand(true)
        .build();

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    toolbar.add_css_class("toolbar");
    window.set_child(Some(&root));
    root.append(&toolbar);
    root.append(&view);

    let logo = gdk_pixbuf::Pixbuf::from_read(std::io::Cursor::new(include_bytes!(
        "../packaging/local.lighttube.App.png"
    )))
    .expect("embedded LightTube icon is a valid PNG");
    let mark = gtk::Image::from_paintable(Some(&gdk::Texture::for_pixbuf(&logo)));
    mark.set_pixel_size(30);
    toolbar.append(&mark);

    let back = gtk::Button::with_label("Back");
    back.set_tooltip_text(Some("Go back (Alt+Left)"));
    back.connect_clicked(glib::clone!(@weak view => move |_| view.go_back()));
    toolbar.append(&back);

    let home = gtk::Button::with_label("Home");
    home.connect_clicked(glib::clone!(@weak view => move |_| view.load_uri(HOME)));
    toolbar.append(&home);

    let entry = gtk::Entry::builder()
        .placeholder_text("Search YouTube or paste a link")
        .hexpand(true)
        .build();
    entry.connect_activate(glib::clone!(@weak view => move |entry| {
        if let Some(url) = destination(entry.text().as_str()) {
            view.load_uri(url.as_str());
            view.grab_focus();
        }
    }));
    toolbar.append(&entry);

    let search = gtk::Button::with_label("Go");
    search.connect_clicked(glib::clone!(@weak entry => move |_| entry.emit_activate()));
    toolbar.append(&search);

    window.connect_fullscreened_notify(glib::clone!(@weak toolbar => move |window| {
        toolbar.set_visible(!window.is_fullscreen());
    }));
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(glib::clone!(
        @weak window, @weak toolbar, @weak entry, @weak view => @default-return glib::Propagation::Proceed,
        move |_, key, _, modifiers| {
            match key {
                gdk::Key::F11 => {
                    if window.is_fullscreen() {
                        window.unfullscreen();
                    } else {
                        window.fullscreen();
                    }
                }
                gdk::Key::Left if modifiers.contains(gdk::ModifierType::ALT_MASK) => view.go_back(),
                gdk::Key::l if modifiers.contains(gdk::ModifierType::CONTROL_MASK) => {
                    if window.is_fullscreen() {
                        window.unfullscreen();
                        toolbar.set_visible(true);
                    }
                    entry.grab_focus();
                    entry.select_region(0, -1);
                }
                gdk::Key::r if modifiers.contains(gdk::ModifierType::CONTROL_MASK) => view.reload(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        }
    ));
    window.add_controller(keys);

    view.load_uri(HOME);
    if fullscreen {
        window.fullscreen();
    }
    window.present();
}

fn destination(input: &str) -> Option<Url> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    if let Ok(mut url) = Url::parse(input) {
        if matches!(url.scheme(), "https" | "http")
            && matches!(
                url.host_str(),
                Some(
                    "youtube.com"
                        | "www.youtube.com"
                        | "m.youtube.com"
                        | "music.youtube.com"
                        | "youtu.be"
                        | "www.youtu.be"
                )
            )
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
        {
            url.set_scheme("https")
                .expect("HTTP can be upgraded to HTTPS");
            return Some(url);
        }
    }

    let mut url = Url::parse("https://www.youtube.com/results").expect("valid search URL");
    url.query_pairs_mut().append_pair("search_query", input);
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_search_terms() {
        let url = destination("  Rust & GTK  ").unwrap();
        assert_eq!(url.path(), "/results");
        assert_eq!(url.query(), Some("search_query=Rust+%26+GTK"));
        assert!(destination(" ").is_none());
    }

    #[test]
    fn opens_youtube_links_without_losing_parameters() {
        let url = destination("http://youtu.be/dQw4w9WgXcQ?t=30").unwrap();
        assert_eq!(url.as_str(), "https://youtu.be/dQw4w9WgXcQ?t=30");
        let other = destination("https://youtube.com.example.org/watch?v=dQw4w9WgXcQ").unwrap();
        assert_eq!(other.host_str(), Some("www.youtube.com"));
        assert_eq!(other.path(), "/results");
    }
}
