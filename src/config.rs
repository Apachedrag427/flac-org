use serde_derive::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Replace {
	pub tag: String,
	pub from: Vec<String>,
	pub to: String,
}

#[derive(Deserialize, Debug, Default)]
pub struct Config {
	pub replace: Vec<Replace>,
}
