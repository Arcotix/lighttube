use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    ffi::OsString,
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};
use url::Url;

const SEARCH_LIMIT: usize = 12;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Video {
    pub id: String,
    pub title: String,
    pub channel: Option<String>,
    pub uploader: Option<String>,
    pub duration: Option<f64>,
}

impl Video {
    pub fn from_id(id: String) -> Self {
        Self {
            title: format!("https://www.youtube.com/watch?v={id}"),
            id,
            channel: None,
            uploader: None,
            duration: None,
        }
    }

    pub fn details(&self) -> String {
        let channel = self.channel.as_deref().or(self.uploader.as_deref());
        let duration = self
            .duration
            .filter(|seconds| *seconds >= 0.0)
            .map(|seconds| {
                let seconds = seconds as u64;
                let minutes = seconds / 60;
                if minutes >= 60 {
                    format!("{}:{:02}:{:02}", minutes / 60, minutes % 60, seconds % 60)
                } else {
                    format!("{}:{:02}", minutes, seconds % 60)
                }
            });

        match (channel, duration) {
            (Some(channel), Some(duration)) => format!("{channel}  ·  {duration}"),
            (Some(channel), None) => channel.into(),
            (None, Some(duration)) => duration,
            (None, None) => String::new(),
        }
    }
}

#[derive(Deserialize)]
struct SearchResponse {
    entries: Vec<Option<Video>>,
}

fn valid_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub fn video_id(input: &str) -> Option<String> {
    let url = Url::parse(input).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }

    let mut path = url.path_segments()?;
    let first = path.next()?;
    let id = match (url.host_str()?, first) {
        ("youtu.be" | "www.youtu.be", id) => id.to_owned(),
        ("youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com", "watch") => url
            .query_pairs()
            .find(|(key, _)| key == "v")?
            .1
            .into_owned(),
        ("youtube.com" | "www.youtube.com" | "m.youtube.com", "shorts" | "live" | "embed") => {
            path.next()?.to_owned()
        }
        _ => return None,
    };
    valid_id(&id).then_some(id)
}

struct CachedSearch {
    query: String,
    videos: Vec<Video>,
    fetched: Instant,
}

static SEARCH_CACHE: Mutex<VecDeque<CachedSearch>> = Mutex::new(VecDeque::new());

pub fn search(query: &str) -> Result<Vec<Video>, String> {
    if let Ok(mut cache) = SEARCH_CACHE.lock() {
        cache.retain(|entry| entry.fetched.elapsed() < Duration::from_secs(180));
        if let Some(entry) = cache.iter().find(|entry| entry.query == query) {
            return Ok(entry.videos.clone());
        }
    }

    let videos = search_with_yt_dlp(query)?;
    if !videos.is_empty() {
        if let Ok(mut cache) = SEARCH_CACHE.lock() {
            cache.retain(|entry| entry.query != query);
            cache.push_front(CachedSearch {
                query: query.to_owned(),
                videos: videos.clone(),
                fetched: Instant::now(),
            });
            cache.truncate(12);
        }
    }
    Ok(videos)
}

fn search_with_yt_dlp(query: &str) -> Result<Vec<Video>, String> {
    let output = Command::new("timeout")
        .args([
            "--kill-after=2s",
            "24s",
            "yt-dlp",
            "--ignore-config",
            "--no-warnings",
            "--socket-timeout",
            "8",
            "--retries",
            "0",
            "--extractor-retries",
            "0",
            "--flat-playlist",
            "--dump-single-json",
            "--",
        ])
        .arg(format!("ytsearch{SEARCH_LIMIT}:{query}"))
        .output()
        .map_err(|error| {
            format!("Could not start search. Check that coreutils is installed. ({error})")
        })?;
    match output.status.code() {
        Some(124 | 137) => return Err("Search timed out. Try again.".into()),
        Some(127) => return Err("yt-dlp is missing. Install it and try again.".into()),
        _ => check_output(&output, "Search failed")?,
    }

    let response: SearchResponse = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("Could not read search results. ({error})"))?;
    Ok(response
        .entries
        .into_iter()
        .flatten()
        .filter(|video| valid_id(&video.id))
        .collect())
}

pub fn thumbnail(id: &str) -> Option<Vec<u8>> {
    let output = Command::new("curl")
        .args([
            "-q",
            "--fail",
            "--silent",
            "--max-time",
            "4",
            "--max-filesize",
            "200000",
            "--",
            &format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"),
        ])
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}

pub fn play(id: &str, height: u32) -> (Option<String>, Result<(), String>) {
    let directory = match tempfile::tempdir() {
        Ok(directory) => directory,
        Err(error) => {
            return (
                None,
                Err(format!("Could not prepare mpv controls. ({error})")),
            )
        }
    };
    let record = directory.path().join("played");
    let result = run_player(id, height, &record);
    (fs::read_to_string(record).ok(), result)
}

fn run_player(id: &str, height: u32, record: &Path) -> Result<(), String> {
    if !valid_id(id) {
        return Err("Invalid YouTube video ID.".into());
    }
    let mut bindings = tempfile::Builder::new()
        .suffix(".lua")
        .tempfile()
        .map_err(|error| format!("Could not prepare mpv controls. ({error})"))?;
    bindings
        .write_all(
            br#"
mp.add_key_binding("ESC", "lighttube-return", function() mp.commandv("quit") end)
mp.add_key_binding("GO_BACK", "lighttube-back", function() mp.commandv("quit") end)
mp.add_key_binding("ENTER", "lighttube-pause", function() mp.commandv("cycle", "pause") end)

local function record_playback()
    local file = io.open(os.getenv("LIGHTTUBE_PLAYBACK_RECORD"), "w")
    if file then
        file:write(mp.get_property("media-title", ""))
        file:close()
        mp.unregister_event(record_playback)
    end
end
mp.register_event("playback-restart", record_playback)
"#,
        )
        .map_err(|error| format!("Could not prepare mpv controls. ({error})"))?;

    let mut script = OsString::from("--script=");
    script.push(bindings.path());

    let cap = format!("[height<={height}][fps<=?30]");
    let format = format!(
        "bestvideo{cap}[vcodec^=avc1]+bestaudio[ext=m4a]/best{cap}[vcodec^=avc1]/bestvideo{cap}+bestaudio/best{cap}"
    );
    let url = format!("ytdl://https://www.youtube.com/watch?v={id}");
    let mut mpv = Command::new("mpv");
    mpv.args([
        "--fullscreen=no",
        "--ontop=no",
        "--border=yes",
        "--keepaspect-window=no",
        "--x11-name=lighttube-player",
        "--no-msg-color",
        "--msg-level=all=warn",
        "--input-terminal=no",
        "--ytdl=yes",
        "--script-opts-append=ytdl_hook-ytdl_path=yt-dlp",
    ]);
    if let Some(driver_dir) = std::env::var_os("LIGHTTUBE_VAAPI_DRIVER_DIR") {
        mpv.env("LIBVA_DRIVERS_PATH", driver_dir)
            .env("LIBVA_DRIVER_NAME", "v4l2_request")
            .arg("--hwdec=vaapi-copy");
    } else {
        mpv.arg("--hwdec=auto-safe");
    }
    let output = mpv
        .env("LIGHTTUBE_PLAYBACK_RECORD", record)
        .arg(script)
        .arg(format!("--ytdl-format={format}"))
        .args(["--", &url])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("Could not start mpv. ({error})"))?;
    check_output(&output, "Playback failed")
}

fn check_output(output: &Output, summary: &str) -> Result<(), String> {
    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let detail = stderr
        .lines()
        .rev()
        .chain(stdout.lines().rev())
        .map(str::trim)
        .find(|line| !line.is_empty());
    Err(match detail {
        Some(detail) => format!(
            "{summary}. {}",
            detail.chars().take(240).collect::<String>()
        ),
        None => format!("{summary}. ({})", output.status),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_video_link_forms() {
        for link in [
            "https://www.youtube.com/watch?list=PL123&v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ?t=30",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/live/dQw4w9WgXcQ",
        ] {
            assert_eq!(video_id(link).as_deref(), Some("dQw4w9WgXcQ"));
        }
    }

    #[test]
    fn rejects_other_hosts_and_nonvideo_links() {
        for link in [
            "https://youtube.com.example.org/watch?v=dQw4w9WgXcQ",
            "https://youtube.com/playlist?list=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXc!",
            "file:///tmp/video",
        ] {
            assert_eq!(video_id(link), None);
        }
    }
}
