use crate::youtube::Video;
use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter, Write},
    path::PathBuf,
};

pub struct History {
    path: PathBuf,
    pub videos: Vec<Video>,
}

impl History {
    pub fn load() -> (Self, Option<String>) {
        let path = gtk::glib::user_data_dir().join("lighttube/history.json");
        let saved = match File::open(&path) {
            Ok(file) => serde_json::from_reader(BufReader::new(file)).map_err(io::Error::from),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        };
        let warning = saved
            .as_ref()
            .err()
            .map(|error| format!("Could not load watch history. ({error})"));
        (
            Self {
                path,
                videos: saved.unwrap_or_default(),
            },
            warning,
        )
    }

    pub fn record(&mut self, video: Video) -> (Option<usize>, io::Result<()>) {
        let previous = self.videos.iter().position(|item| item.id == video.id);
        if let Some(index) = previous {
            self.videos.remove(index);
        }
        self.videos.insert(0, video);
        (previous, self.save())
    }

    fn save(&self) -> io::Result<()> {
        let directory = self.path.parent().expect("history path has a parent");
        fs::create_dir_all(directory)?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        let mut writer = BufWriter::new(file.as_file_mut());
        serde_json::to_writer(&mut writer, &self.videos)?;
        writer.flush()?;
        drop(writer);
        file.persist(&self.path)?;
        Ok(())
    }
}
