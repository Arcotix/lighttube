mod history;
mod youtube;

use gtk::{gdk, gdk_pixbuf, glib, pango, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{mpsc, Arc},
    thread,
    time::Duration,
};

const APP_ID: &str = "local.lighttube.App";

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
    app.run_with_args(&["lighttube"])
}

fn build_window(app: &gtk::Application, fullscreen: bool) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("LightTube")
        .default_width(1056)
        .default_height(680)
        .build();
    window.set_size_request(600, 420);
    window.set_icon_name(Some(APP_ID));
    let css = gtk::CssProvider::new();
    css.load_from_data(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.add_css_class("surface");
    window.set_child(Some(&root));

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    header.add_css_class("toolbar");
    root.append(&header);
    let logo = gdk_pixbuf::Pixbuf::from_read(std::io::Cursor::new(include_bytes!(
        "../packaging/local.lighttube.App.png"
    )))
    .expect("embedded LightTube icon is a valid PNG");
    let mark = gtk::Image::from_paintable(Some(&gdk::Texture::for_pixbuf(&logo)));
    mark.set_pixel_size(36);
    header.append(&mark);
    let brand = gtk::Label::new(Some("LightTube"));
    brand.add_css_class("brand");
    header.append(&brand);
    let panes = gtk::Stack::new();
    panes.set_vexpand(true);
    let tabs = gtk::StackSwitcher::builder().stack(&panes).build();
    tabs.add_css_class("pane-tabs");
    header.append(&tabs);
    let quality = gtk::ComboBoxText::new();
    for (id, label) in [("480", "480p"), ("720", "720p"), ("1080", "1080p")] {
        quality.append(Some(id), label);
    }
    quality.set_active_id(Some("720"));
    quality.set_tooltip_text(Some("Playback resolution limit"));
    let quality_label = gtk::Label::new(Some("Quality limit"));
    quality_label.add_css_class("muted");
    quality_label.set_hexpand(true);
    quality_label.set_halign(gtk::Align::End);
    header.append(&quality_label);
    header.append(&quality);

    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.add_css_class("content");
    root.append(&panes);
    panes.add_titled(&body, Some("search"), "Search");
    let title = gtk::Label::new(Some("Search YouTube"));
    title.set_xalign(0.0);
    title.add_css_class("heading");
    body.append(&title);

    let search_bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    body.append(&search_bar);
    let entry = gtk::Entry::builder()
        .placeholder_text("Search videos or paste a YouTube link")
        .max_length(2048)
        .build();
    entry.set_hexpand(true);
    search_bar.append(&entry);
    let submit = gtk::Button::with_label("Search");
    submit.add_css_class("submit");
    search_bar.append(&submit);

    let search_feedback = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    body.append(&search_feedback);
    let spinner = gtk::Spinner::new();
    spinner.hide();
    search_feedback.append(&spinner);
    let summary = gtk::Label::new(None);
    summary.set_xalign(0.0);
    summary.set_wrap(true);
    summary.add_css_class("muted");
    search_feedback.append(&summary);

    let stack = gtk::Stack::new();
    stack.set_vexpand(true);
    body.append(&stack);
    let empty = gtk::Label::new(Some("Paste a video link to start playback immediately."));
    empty.add_css_class("muted");
    stack.add_named(&empty, Some("empty"));
    let results = gtk::ListBox::new();
    results.set_activate_on_single_click(true);
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_child(Some(&results));
    results.set_adjustment(Some(&scroll.vadjustment()));
    stack.add_named(&scroll, Some("results"));

    let history_pane = gtk::Box::new(gtk::Orientation::Vertical, 12);
    history_pane.add_css_class("content");
    panes.add_titled(&history_pane, Some("history"), "History");
    let history_title = gtk::Label::new(Some("Watch history"));
    history_title.set_xalign(0.0);
    history_title.add_css_class("heading");
    history_pane.append(&history_title);
    let history_rows = gtk::ListBox::new();
    history_rows.set_activate_on_single_click(true);
    let history_empty = gtk::Label::new(Some("Videos you watch will appear here."));
    history_empty.add_css_class("muted");
    history_rows.set_placeholder(Some(&history_empty));
    let history_scroll = gtk::ScrolledWindow::new();
    history_scroll.set_vexpand(true);
    history_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    history_scroll.set_child(Some(&history_rows));
    history_rows.set_adjustment(Some(&history_scroll.vadjustment()));
    history_pane.append(&history_scroll);
    let (history, history_warning) = history::History::load();
    for video in &history.videos {
        append_history_row(&history_rows, video, -1);
    }
    let history = Rc::new(RefCell::new(history));

    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    footer.add_css_class("footer");
    root.append(&footer);
    let playback = gtk::Label::new(None);
    playback.set_xalign(0.0);
    playback.set_ellipsize(pango::EllipsizeMode::End);
    playback.set_hexpand(true);
    footer.append(&playback);
    if let Some(warning) = history_warning {
        playback.set_text(&warning);
        playback.set_tooltip_text(Some(&warning));
    }
    let keys = gtk::Label::new(Some(
        "↑ ↓ Navigate    Enter Select    Esc Search    F11 Fullscreen",
    ));
    keys.add_css_class("muted");
    footer.append(&keys);

    let playing = Rc::new(Cell::new(false));
    let playback_history = history.clone();
    let history_list = history_rows.downgrade();
    let play = Rc::new(move |mut video: youtube::Video| {
        if playing.replace(true) {
            return;
        }
        let height = quality
            .active_id()
            .and_then(|id| id.parse().ok())
            .unwrap_or(720);
        playback.set_text("Press Esc or Q in mpv to return.");
        playback.set_tooltip_text(None);
        let playback = playback.clone();
        let playing = playing.clone();
        let history = playback_history.clone();
        let history_list = history_list.clone();
        let id = video.id.clone();
        run_background(
            move || youtube::play(&id, height),
            move |(media_title, result)| {
                playing.set(false);
                let mut errors: Vec<_> = result.err().into_iter().collect();
                if let Some(media_title) = media_title {
                    let media_title = media_title.trim();
                    if video.title.starts_with("https://www.youtube.com/watch?v=")
                        && !media_title.is_empty()
                        && !media_title.starts_with("ytdl://")
                    {
                        video.title = media_title.to_owned();
                    }
                    let (previous, saved) = history.borrow_mut().record(video.clone());
                    if let Some(list) = history_list.upgrade() {
                        let old_row = previous.and_then(|index| list.row_at_index(index as i32));
                        let had_focus = old_row.as_ref().is_some_and(|row| row.has_focus());
                        if let Some(row) = old_row {
                            list.remove(&row);
                        }
                        append_history_row(&list, &video, 0);
                        if had_focus {
                            focus_result(&list, 0);
                        }
                    }
                    if let Err(error) = saved {
                        errors.push(format!("Could not save watch history. ({error})"));
                    }
                }
                let message = errors.join(" ");
                playback.set_text(&message);
                playback.set_tooltip_text((!message.is_empty()).then_some(message.as_str()));
            },
        );
    });

    let videos = Rc::new(RefCell::new(Vec::<youtube::Video>::new()));
    let playback_action = play.clone();
    let row_videos = videos.clone();
    results.connect_row_activated(move |_, row| {
        if let Some(video) = row_videos.borrow().get(row.index() as usize) {
            playback_action(video.clone());
        }
    });
    let history_action = play.clone();
    let row_history = history.clone();
    history_rows.connect_row_activated(move |_, row| {
        if let Some(video) = row_history.borrow().videos.get(row.index() as usize) {
            history_action(video.clone());
        }
    });

    let generation = Rc::new(Cell::new(0_u64));
    let searching = Rc::new(Cell::new(false));
    let submit_search = {
        let (entry, results, stack, summary, empty, spinner) = (
            entry.downgrade(),
            results.clone(),
            stack.clone(),
            summary.clone(),
            empty.clone(),
            spinner.clone(),
        );
        move || {
            let Some(entry) = entry.upgrade() else { return };
            let text = entry.text();
            let query = text.trim();
            if query.is_empty() {
                entry.grab_focus();
                return;
            }
            if let Some(id) = youtube::video_id(query) {
                let video = videos
                    .borrow()
                    .iter()
                    .find(|video| video.id == id)
                    .cloned()
                    .or_else(|| {
                        history
                            .borrow()
                            .videos
                            .iter()
                            .find(|video| video.id == id)
                            .cloned()
                    })
                    .unwrap_or_else(|| youtube::Video::from_id(id));
                play(video);
                return;
            }
            if query.starts_with("https://") || query.starts_with("http://") {
                summary.set_text("Paste a YouTube video link or enter a search term.");
                return;
            }
            if searching.replace(true) {
                return;
            }
            let request = generation.get().wrapping_add(1);
            generation.set(request);
            entry.set_editable(false);
            spinner.show();
            spinner.start();
            summary.set_text("Searching…");
            stack.set_visible_child_name("empty");
            empty.set_text("");
            let query = query.to_owned();
            let (entry, results, stack, summary, empty, spinner) = (
                entry,
                results.clone(),
                stack.clone(),
                summary.clone(),
                empty.clone(),
                spinner.clone(),
            );
            let (videos, generation, searching) =
                (videos.clone(), generation.clone(), searching.clone());
            run_background(
                move || youtube::search(&query),
                move |outcome| {
                    searching.set(false);
                    entry.set_editable(true);
                    spinner.stop();
                    spinner.hide();
                    summary.set_text("");
                    match outcome {
                        Ok(found) if !found.is_empty() => {
                            summary.set_text(&format!("{} results", found.len()));
                            let thumbnails = populate_results(&results, &found);
                            *videos.borrow_mut() = found;
                            stack.set_visible_child_name("results");
                            if entry.state_flags().contains(gtk::StateFlags::FOCUS_WITHIN) {
                                focus_result(&results, 0);
                            }
                            load_thumbnails(thumbnails, generation, request);
                        }
                        Ok(_) => empty.set_text("No videos found. Try a different search."),
                        Err(error) => {
                            empty.set_text("Try the search again.");
                            summary.set_text(&error);
                        }
                    }
                },
            );
        }
    };
    let activate = submit_search.clone();
    entry.connect_activate(move |_| activate());
    submit.connect_clicked(move |_| submit_search());

    let first_entry = entry.downgrade();
    let key_results = results.clone();
    let key_stack = stack.clone();
    let key_panes = panes.downgrade();
    let key_window = window.downgrade();
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, _| {
        let (Some(entry), Some(window), Some(panes)) = (
            first_entry.upgrade(),
            key_window.upgrade(),
            key_panes.upgrade(),
        ) else {
            return glib::Propagation::Proceed;
        };
        match key {
            gdk::Key::Escape | gdk::Key::Back => {
                panes.set_visible_child_name("search");
                entry.grab_focus();
            }
            gdk::Key::F11 => {
                if window.is_fullscreen() {
                    window.unfullscreen();
                } else {
                    window.fullscreen();
                }
            }
            gdk::Key::Down | gdk::Key::KP_Down
                if entry.state_flags().contains(gtk::StateFlags::FOCUS_WITHIN)
                    && key_stack.visible_child_name().as_deref() == Some("results") =>
            {
                focus_result(&key_results, 0);
            }
            gdk::Key::Up | gdk::Key::KP_Up
                if key_results
                    .row_at_index(0)
                    .is_some_and(|row| row.has_focus()) =>
            {
                entry.grab_focus();
            }
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    window.add_controller(keys);
    stack.set_visible_child_name("empty");
    entry.grab_focus();
    if fullscreen {
        window.fullscreen();
    }
    window.present();
    if std::env::var_os("LIGHTTUBE_RENDER_INFO").is_some() {
        if let Some(renderer) = window.renderer() {
            eprintln!("LightTube UI renderer: {}", renderer.type_().name());
        }
    }
}

fn focus_result(results: &gtk::ListBox, index: i32) {
    if let Some(row) = results.row_at_index(index) {
        results.select_row(Some(&row));
        row.grab_focus();
    }
}

fn append_history_row(list: &gtk::ListBox, video: &youtube::Video, position: i32) {
    let row = gtk::ListBoxRow::new();
    row.set_child(Some(&video_labels(video)));
    list.insert(&row, position);
}

fn video_labels(video: &youtube::Video) -> gtk::Box {
    let text = gtk::Box::new(gtk::Orientation::Vertical, 4);
    text.set_valign(gtk::Align::Center);
    text.set_hexpand(true);
    let title = gtk::Label::new(Some(&video.title));
    title.set_xalign(0.0);
    title.set_ellipsize(pango::EllipsizeMode::End);
    title.set_tooltip_text(Some(&video.title));
    title.add_css_class("video-title");
    text.append(&title);
    let details = video.details();
    if !details.is_empty() {
        let label = gtk::Label::new(Some(&details));
        label.set_xalign(0.0);
        label.set_ellipsize(pango::EllipsizeMode::End);
        label.add_css_class("muted");
        text.append(&label);
    }
    text
}

fn populate_results(
    results: &gtk::ListBox,
    videos: &[youtube::Video],
) -> Vec<(String, gtk::Picture)> {
    while let Some(child) = results.first_child() {
        results.remove(&child);
    }
    videos
        .iter()
        .map(|video| {
            let row = gtk::ListBoxRow::new();
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 18);
            row.set_child(Some(&content));
            let thumbnail = gtk::Picture::new();
            thumbnail.set_size_request(144, 81);
            thumbnail.add_css_class("thumbnail");
            content.append(&thumbnail);

            content.append(&video_labels(video));
            results.append(&row);
            (video.id.clone(), thumbnail)
        })
        .collect()
}

fn load_thumbnails(
    thumbnails: Vec<(String, gtk::Picture)>,
    generation: Rc<Cell<u64>>,
    request: u64,
) {
    let (ids, images): (Vec<_>, Vec<_>) = thumbnails.into_iter().unzip();
    let (sender, receiver) = mpsc::channel();
    let ids = Arc::new(ids);
    let workers = 3.min(ids.len());
    for worker in 0..workers {
        let ids = ids.clone();
        let sender = sender.clone();
        thread::spawn(move || {
            for (index, id) in ids.iter().enumerate().skip(worker).step_by(workers) {
                if sender.send((index, youtube::thumbnail(id))).is_err() {
                    break;
                }
            }
        });
    }
    drop(sender);
    glib::timeout_add_local(Duration::from_millis(70), move || {
        if generation.get() != request {
            return glib::ControlFlow::Break;
        }
        loop {
            match receiver.try_recv() {
                Ok((index, Some(bytes))) => {
                    let stream =
                        gtk::gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(bytes));
                    if let Ok(image) = gdk_pixbuf::Pixbuf::from_stream_at_scale(
                        &stream,
                        144,
                        81,
                        true,
                        gtk::gio::Cancellable::NONE,
                    ) {
                        let texture = gdk::Texture::for_pixbuf(&image);
                        images[index].set_paintable(Some(&texture));
                    }
                }
                Ok((_, None)) => {}
                Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => return glib::ControlFlow::Break,
            }
        }
    });
}

fn run_background<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    complete: impl FnOnce(T) + 'static,
) {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    let mut complete = Some(complete);
    glib::timeout_add_local(Duration::from_millis(70), move || {
        match receiver.try_recv() {
            Ok(result) => {
                complete.take().expect("completion called once")(result);
                glib::ControlFlow::Break
            }
            Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
        }
    });
}
