use std::{collections::HashMap, error::Error, fs, path::Path};

use audex::DynamicFileType;
use clap::Parser;
use flac_org::{FileKind, config::Config, get_file_kind};

#[derive(Parser, Debug)]
#[command(about, long_about = None)]
struct Args {
	#[arg(short, long, help = "Folder containing audio files to sort")]
	unsorted_folder: Option<String>,

	#[arg(
		short,
		long,
		help = "Folder containing directory tree to sort audio files into"
	)]
	sorted_folder: String,

	#[arg(
		short,
		long,
		default_value_t = false,
		help = "If specified, rerun normalization on all descendants of the sorted folder (WARNING: THIS MAY TAKE A WHILE)"
	)]
	normalize_sorted: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
	let args = Args::parse();
	let sorted_folder = AsRef::<Path>::as_ref(&args.sorted_folder);
	if !fs::exists(&sorted_folder)? {
		panic!("Invalid sorted folder: no such folder exists");
	}
	if !fs::metadata(&sorted_folder)?.is_dir() {
		panic!("Invalid sorted folder: path is not a folder");
	}

	let config_path = sorted_folder.join("flac-org.toml");
	let config: Config = match fs::read_to_string(&config_path) {
		Ok(contents) => match toml::from_str(contents.as_str()) {
			Ok(config) => config,
			Err(e) => {
				println!(
					"[WARNING]: Error parsing config at {}: {e}",
					config_path.display()
				);
				println!("Falling back to default config");
				Config::default()
			}
		},
		Err(e) => {
			println!(
				"[WARNING]: Error reading config at {}: {e}",
				config_path.display()
			);
			println!("Falling back to default config");
			Config::default()
		}
	};

	if args.normalize_sorted {
		println!("Normalizing the sorted folder");
		for file in fs::read_dir(&sorted_folder)? {
			let file = file?;
			match normalize(file.path(), &config, &sorted_folder) {
				Ok(_) =>
				/*println!("Normalized '{}'", file.path().display())*/
				{
					()
				}
				Err(e) => {
					println!(
						"[WARNING]: Failed to normalize '{}': {}",
						file.path().display(),
						e
					);
				}
			};
		}
	}

	match args.unsorted_folder {
		Some(unsorted_folder) => {
			println!("Normalizing the unsorted folder");
			for file in fs::read_dir(&unsorted_folder)? {
				let file = file?;
				if fs::metadata(&file.path())?.is_dir() {
					for file in fs::read_dir(&file.path())? {
						let file = file?;
						match normalize(
							file.path(),
							&config,
							&AsRef::<Path>::as_ref(&sorted_folder),
						) {
							Ok(_) =>
							/*println!("Normalized '{}'", file.path().display())*/
							{
								()
							}
							Err(e) => {
								println!(
									"[WARNING]: Failed to normalize '{}': {}",
									file.path().display(),
									e
								);
							}
						};
					}
				} else {
					match normalize(file.path(), &config, &AsRef::<Path>::as_ref(&sorted_folder)) {
						Ok(_) =>
						/*println!("Normalized '{}'", file.path().display())*/
						{
							()
						}
						Err(e) => {
							println!(
								"[WARNING]: Failed to normalize '{}': {}",
								file.path().display(),
								e
							);
						}
					};
				}
			}
		}
		None => (),
	}

	// let audio = File::load("testaudio.flac")?;
	// let keys = audio.keys();

	// for key in &keys {
	// 	println!("{key}");
	// }

	// println!("Tags: ({})", keys.len());
	// for key in &keys {
	// 	if let Some(values) = audio.get(key) {
	// 		println!("\t{key} = {values:?}")
	// 	}
	// }

	Ok(())
}

fn normalize<T: AsRef<Path>>(
	path: T,
	conf: &Config,
	sorted_path: &Path,
) -> Result<bool, Box<dyn Error>> {
	let kind = get_file_kind(&path)?;

	match kind {
		FileKind::ArtistFolder | FileKind::AlbumFolder => {
			println!(
				"Found directory at '{}', normalizing children",
				path.as_ref().display()
			);
			for file in fs::read_dir(&path)? {
				let file = file?;
				match normalize(file.path(), conf, &sorted_path) {
					Ok(true) =>
					/*println!("Normalized '{}'", file.path().display())*/
					{
						()
					}
					Err(e) => {
						println!(
							"[WARNING]: Failed to normalize '{}': {}",
							file.path().display(),
							e
						);
					}
					Ok(false) => (),
				};
			}
		}
		FileKind::AudioFile(mut audio) => {
			let map = audio_to_hashmap(&audio);
			let mut file_changed = false;
			for replacement in &conf.replace {
				if !map.contains_key(&replacement.tag) {
					continue;
				}
				let mut new_array: Vec<String> = Vec::new();
				let mut tag_changed = false;
				for original in map.get(&replacement.tag).unwrap() {
					if replacement.from.contains(original) {
						println!(
							"Replacing '{}' with '{}' in file '{:?}'",
							original,
							&replacement.to,
							audio.filename().expect("Unable to obtain audio filename")
						);
						new_array.push(replacement.to.clone());
						tag_changed = true;
					} else {
						new_array.push(original.clone());
					}
				}

				if tag_changed {
					file_changed = true;
					audio.set(&replacement.tag, new_array)?;
				}
			}
			if file_changed {
				audio.save()?;
			}

			let artist = sanitize_string(match get_single_tag(&audio, "albumartist") {
				Ok(artist) => artist,
				Err(e) => {
					println!(
						"Failed to obtain 'albumartist' tag: {e}, falling back to 'artist' tag"
					);
					get_single_tag(&audio, "artist")?
				}
			});
			let album = sanitize_string(get_single_tag(&audio, "album")?);
			let title: String = sanitize_string(get_single_tag(&audio, "title")?);

			let track_number = match get_single_tag(&audio, "tracknumber") {
				Ok(mut track_number) => {
					match track_number.find("/") {
						Some(loc) => track_number.truncate(loc),
						None => (),
					}

					if track_number.len() == 1 {
						let mut new_track_number = String::new();
						new_track_number.push('0');
						new_track_number.push_str(&track_number);
						audio.set("tracknumber", vec![new_track_number.clone()])?;
						audio.save()?;
						track_number = new_track_number;
					}

					Some(track_number)
				}
				Err(e) => {
					println!("[WARNING]: {e}");
					None
				}
			};

			let filepath = audio.filename().expect("Unable to obtain audio filename");

			let artist_path = sorted_path.join(&artist);
			fs::create_dir_all(&artist_path)?;

			let artist_fingerprint_path = artist_path.join(".artist");
			if !fs::exists(&artist_fingerprint_path).unwrap_or(false) {
				fs::write(&artist_fingerprint_path, "")?;
			}

			let album_path = artist_path.join(&album);
			fs::create_dir_all(&album_path)?;

			let album_fingerprint_path = album_path.join(".album");
			if !fs::exists(&album_fingerprint_path).unwrap_or(false) {
				fs::write(&album_fingerprint_path, "")?;
			}

			let ext = filepath
				.extension()
				.ok_or("Unable to obtain audio file extension")?
				.display();
			let file_name = match track_number {
				Some(track_number) => {
					format!("{} - {}.{}", sanitize_string(track_number), title, ext)
				}
				None => format!("{}.{}", title, ext),
			};

			let new_path = album_path.join(file_name);

			if filepath == new_path {
				return Ok(false);
			}

			println!("{} -> {}", filepath.display(), new_path.display());
			fs::rename(filepath, new_path)?;
		}
		FileKind::Unknown => return Ok(false),
	}

	Ok(true)
}

fn audio_to_hashmap(audio: &DynamicFileType) -> HashMap<String, Vec<String>> {
	let mut map = HashMap::new();

	let keys = audio.keys();
	for key in keys {
		if let Some(values) = audio.get(&key) {
			map.insert(key, values);
		}
	}

	map
}

fn get_single_tag(audio: &DynamicFileType, tag: &str) -> Result<String, Box<dyn Error>> {
	let filename = audio
		.filename()
		.expect("Unable to obtain audio filename")
		.display()
		.to_string();

	let tag_vec = audio
		.get(tag)
		.ok_or(format!("File '{filename}' has no '{tag}' tag"))?;
	let tag = tag_vec
		.get(0)
		.ok_or(format!("File '{filename}' has no '{tag}' tag"))?;

	Ok(tag.clone())
}

fn sanitize_string(s: String) -> String {
	s.chars()
		.map(|c| match c {
			'/' | '<' | '>' | ':' | '"' | '\\' | '|' | '?' | '*' => '_',
			_ => c,
		})
		.collect()
}
