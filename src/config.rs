use std::fs;
use std::path::PathBuf;

/// Aspecto visual disponible para la mascota.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatSkin {
    Black,
    White,
}

impl CatSkin {
    pub fn toggle(self) -> Self {
        match self {
            CatSkin::Black => CatSkin::White,
            CatSkin::White => CatSkin::Black,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CatSkin::Black => "black",
            CatSkin::White => "white",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "black" | "negro" | "milu negro" => Some(CatSkin::Black),
            "white" | "blanco" | "milu blanco" => Some(CatSkin::White),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            CatSkin::Black => "Milu Negro",
            CatSkin::White => "Milu Blanco",
        }
    }
}

/// Escala entera sobre el lienzo base de 20x20 píxeles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetScale {
    Small,
    Normal,
    Large,
}

impl PetScale {
    pub fn factor(self) -> i32 {
        match self {
            PetScale::Small => 2,  // 40x40 px
            PetScale::Normal => 3, // 60x60 px
            PetScale::Large => 4,  // 80x80 px
        }
    }

    pub fn pixel_size(self) -> i32 {
        20 * self.factor()
    }

    pub fn prop_size(self) -> (i32, i32) {
        (24 * self.factor(), 20 * self.factor())
    }

    pub fn scratcher_size(self) -> (i32, i32) {
        (20 * self.factor(), 24 * self.factor())
    }

    pub fn as_str(self) -> &'static str {
        match self {
            PetScale::Small => "small",
            PetScale::Normal => "normal",
            PetScale::Large => "large",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "small" | "pequeno" => Some(PetScale::Small),
            "normal" | "medium" => Some(PetScale::Normal),
            "large" | "grande" => Some(PetScale::Large),
            _ => None,
        }
    }
}

/// Preferencias persistentes en `config.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub skin: CatSkin,
    pub scale: PetScale,
    pub follow_mouse: bool,
    pub climb_windows: bool,
    pub bed_x: Option<i32>,
    pub bowls_x: Option<i32>,
    pub scratcher_x: Option<i32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            skin: CatSkin::Black,
            scale: PetScale::Normal,
            follow_mouse: false,
            climb_windows: true,
            bed_x: None,
            bowls_x: None,
            scratcher_x: None,
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("config.json");
            }
        }
        PathBuf::from("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(&path) {
            Ok(content) => Self::from_json_str(&content),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        fs::write(path, self.to_json_string())
    }

    pub fn to_json_string(&self) -> String {
        let bed = self
            .bed_x
            .map(|v| v.to_string())
            .unwrap_or_else(|| "null".to_string());
        let bowls = self
            .bowls_x
            .map(|v| v.to_string())
            .unwrap_or_else(|| "null".to_string());
        let scratcher = self
            .scratcher_x
            .map(|v| v.to_string())
            .unwrap_or_else(|| "null".to_string());
        format!(
            "{{\n  \"skin\": \"{}\",\n  \"scale\": \"{}\",\n  \"follow_mouse\": {},\n  \"climb_windows\": {},\n  \"bed_x\": {},\n  \"bowls_x\": {},\n  \"scratcher_x\": {}\n}}\n",
            self.skin.as_str(),
            self.scale.as_str(),
            self.follow_mouse,
            self.climb_windows,
            bed,
            bowls,
            scratcher
        )
    }

    pub fn from_json_str(input: &str) -> Self {
        let mut cfg = Self::default();
        if let Some(skin_raw) = extract_json_string(input, "skin") {
            if let Some(skin) = CatSkin::from_str(&skin_raw) {
                cfg.skin = skin;
            }
        }
        if let Some(scale_raw) = extract_json_string(input, "scale") {
            if let Some(scale) = PetScale::from_str(&scale_raw) {
                cfg.scale = scale;
            }
        }
        if let Some(follow) = extract_json_bool(input, "follow_mouse") {
            cfg.follow_mouse = follow;
        }
        if let Some(climb) = extract_json_bool(input, "climb_windows") {
            cfg.climb_windows = climb;
        }
        cfg.bed_x = extract_json_int(input, "bed_x");
        cfg.bowls_x = extract_json_int(input, "bowls_x");
        cfg.scratcher_x = extract_json_int(input, "scratcher_x");
        cfg
    }
}

fn find_json_value<'a>(input: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let pos = input.find(&needle)?;
    let rest = &input[pos + needle.len()..];
    let colon = rest.find(':')?;
    Some(rest[colon + 1..].trim_start())
}

fn extract_json_string(input: &str, key: &str) -> Option<String> {
    let rest = find_json_value(input, key)?;
    let after_open = rest.strip_prefix('"')?;
    let close = after_open.find('"')?;
    Some(after_open[..close].to_string())
}

fn extract_json_bool(input: &str, key: &str) -> Option<bool> {
    let rest = find_json_value(input, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn extract_json_int(input: &str, key: &str) -> Option<i32> {
    let rest = find_json_value(input, key)?;
    if rest.starts_with("null") {
        return None;
    }
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '-'))
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse::<i32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_serialization() {
        let original = Config {
            skin: CatSkin::White,
            scale: PetScale::Large,
            follow_mouse: true,
            climb_windows: false,
            bed_x: Some(1420),
            bowls_x: Some(1610),
            scratcher_x: Some(1290),
        };
        let json = original.to_json_string();
        let parsed = Config::from_json_str(&json);
        assert_eq!(parsed, original);
    }

    #[test]
    fn malformed_or_partial_json_falls_back_to_defaults() {
        let parsed = Config::from_json_str("{\"skin\": \"white\", \"bed_x\": null, \"unknown\": 123}");
        assert_eq!(parsed.skin, CatSkin::White);
        assert_eq!(parsed.scale, PetScale::Normal);
        assert!(!parsed.follow_mouse);
        assert!(parsed.climb_windows);
        assert_eq!(parsed.bed_x, None);
        assert_eq!(parsed.bowls_x, None);
        assert_eq!(parsed.scratcher_x, None);

        let empty = Config::from_json_str("not valid json");
        assert_eq!(empty, Config::default());
    }

    #[test]
    fn skin_toggle_switches_between_black_and_white() {
        assert_eq!(CatSkin::Black.toggle(), CatSkin::White);
        assert_eq!(CatSkin::White.toggle(), CatSkin::Black);
    }
}
