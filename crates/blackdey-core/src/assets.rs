use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../assets/"]
pub struct Assets;

impl Assets {
    pub fn read_utf8(path: &str) -> Option<String> {
        Self::get(path).and_then(|f| String::from_utf8(f.data.into_owned()).ok())
    }

    pub fn read_bytes(path: &str) -> Option<Vec<u8>> {
        Self::get(path).map(|f| f.data.into_owned())
    }

    pub fn list_prefix(prefix: &str) -> Vec<String> {
        Self::iter()
            .filter(|p| p.starts_with(prefix))
            .map(|p| p.to_string())
            .collect()
    }
}
