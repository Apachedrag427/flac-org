# flac-org

## Purpose

flag-org is intended to allow automatically resolving music files into a consistent directory structure, primarily for MP3 players.

## Process

Options: unsorted folder, sorted folder, normalize sorted folder

## Other Info

- `albumartist` should be used to obtain the individual artist, as `artist` may contain multiple and create inconsistencies
- If `tracknumber` is only 1 character, add a leading 0

### .toml Config File Format

The config file should be located at `$(sorted_folder)/flac-org.toml`

It should be a table array, each element following this format:
```toml
[[replace]]
tag = "albumartist"
from = ["Unformatted"]
to = "Formatted"
```

### Folder Normalize Procedure

Run single file normalize procedure on all children of type AudioFile

### Single File Normalize Procedure

1. Every replace in the config should be processed, and all metadata changes should be performed on the file in-place
2. The file should be moved to `$(sorted_folder)/$(artist)/$(album)/$(title) - $(tracknumber).$(extension)`
3. If `$(sorted_folder)/$(artist)/.artist` doesn't exist then create it
4. If `$(sorted_folder)/$(artist)/$(album)/.album` doesn't exist then create it