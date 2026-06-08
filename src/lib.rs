use audex::{DynamicFileType, File};
use std::{error::Error, fs, path::Path};

#[derive(Debug)]
pub enum FileKind {
	ArtistFolder,
	AlbumFolder,
	AudioFile(DynamicFileType),
	Unknown,
}

pub fn get_file_kind<T: AsRef<Path>>(path: T) -> Result<FileKind, Box<dyn Error>> {
	if fs::exists(path.as_ref().join(".artist"))? {
		Ok(FileKind::ArtistFolder)
	} else if fs::exists(path.as_ref().join(".album"))? {
		Ok(FileKind::AlbumFolder)
	} else {
		match File::load(path) {
			Ok(info) => Ok(FileKind::AudioFile(info)),
			Err(_) => Ok(FileKind::Unknown),
		}
	}
}

pub mod config;
