use std::fs;
use std::path::PathBuf;

/// Color y patrón de pelaje disponible para Milu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatSkin {
    Black,
    White,
    Orange,
    Gray,
    Calico,
    Siamese,
    Tuxedo,
}

impl CatSkin {
    pub const ALL: [CatSkin; 7] = [
        CatSkin::Black,
        CatSkin::White,
        CatSkin::Orange,
        CatSkin::Gray,
        CatSkin::Calico,
        CatSkin::Siamese,
        CatSkin::Tuxedo,
    ];

    pub fn toggle(self) -> Self {
        match self {
            CatSkin::Black => CatSkin::White,
            CatSkin::White => CatSkin::Orange,
            CatSkin::Orange => CatSkin::Gray,
            CatSkin::Gray => CatSkin::Calico,
            CatSkin::Calico => CatSkin::Siamese,
            CatSkin::Siamese => CatSkin::Tuxedo,
            CatSkin::Tuxedo => CatSkin::Black,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CatSkin::Black => "black",
            CatSkin::White => "white",
            CatSkin::Orange => "orange",
            CatSkin::Gray => "gray",
            CatSkin::Calico => "calico",
            CatSkin::Siamese => "siamese",
            CatSkin::Tuxedo => "tuxedo",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "black" | "negro" | "milu negro" => Some(CatSkin::Black),
            "white" | "blanco" | "milu blanco" => Some(CatSkin::White),
            "orange" | "naranja" | "milu naranja" => Some(CatSkin::Orange),
            "gray" | "grey" | "gris" | "milu gris" => Some(CatSkin::Gray),
            "calico" | "tricolor" | "milu tricolor" => Some(CatSkin::Calico),
            "siamese" | "siames" | "milu siames" => Some(CatSkin::Siamese),
            "tuxedo" | "esmoquin" | "milu esmoquin" => Some(CatSkin::Tuxedo),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub fn display_name(self) -> &'static str {
        match self {
            CatSkin::Black => "Milu Negro",
            CatSkin::White => "Milu Blanco",
            CatSkin::Orange => "Milu Naranja Atigrado",
            CatSkin::Gray => "Milu Gris Azulado",
            CatSkin::Calico => "Milu Tricolor (Calicó)",
            CatSkin::Siamese => "Milu Siamés",
            CatSkin::Tuxedo => "Milu Esmoquin",
        }
    }

    #[allow(dead_code)]
    pub fn short_label(self) -> &'static str {
        match self {
            CatSkin::Black => "Negro",
            CatSkin::White => "Blanco",
            CatSkin::Orange => "Naranja",
            CatSkin::Gray => "Gris",
            CatSkin::Calico => "Tricolor",
            CatSkin::Siamese => "Siamés",
            CatSkin::Tuxedo => "Esmoquin",
        }
    }
}

/// Color de ojos personalizable (o por defecto según el pelaje).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EyeColor {
    Default,
    Amber,
    Blue,
    Green,
    Heterochromia,
}

impl EyeColor {
    pub const ALL: [EyeColor; 5] = [
        EyeColor::Default,
        EyeColor::Amber,
        EyeColor::Blue,
        EyeColor::Green,
        EyeColor::Heterochromia,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            EyeColor::Default => "default",
            EyeColor::Amber => "amber",
            EyeColor::Blue => "blue",
            EyeColor::Green => "green",
            EyeColor::Heterochromia => "heterochromia",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "default" | "por defecto" => Some(EyeColor::Default),
            "amber" | "ambar" => Some(EyeColor::Amber),
            "blue" | "azul" => Some(EyeColor::Blue),
            "green" | "verde" => Some(EyeColor::Green),
            "heterochromia" | "heterocromia" => Some(EyeColor::Heterochromia),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub fn display_name(self) -> &'static str {
        match self {
            EyeColor::Default => "Por defecto del pelaje",
            EyeColor::Amber => "Ámbar Dorado",
            EyeColor::Blue => "Azul Cielo",
            EyeColor::Green => "Verde Esmeralda",
            EyeColor::Heterochromia => "Heterocromía (Azul / Ámbar)",
        }
    }

    #[allow(dead_code)]
    pub fn short_label(self) -> &'static str {
        match self {
            EyeColor::Default => "Natural",
            EyeColor::Amber => "Ámbar",
            EyeColor::Blue => "Azul",
            EyeColor::Green => "Verde",
            EyeColor::Heterochromia => "Heterocromía",
        }
    }
}

/// Forma física / complexión corporal de Milu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyBuild {
    Slim,
    Normal,
    Chubby,
    Fluffy,
}

impl BodyBuild {
    pub const ALL: [BodyBuild; 4] = [
        BodyBuild::Slim,
        BodyBuild::Normal,
        BodyBuild::Chubby,
        BodyBuild::Fluffy,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            BodyBuild::Slim => "slim",
            BodyBuild::Normal => "normal",
            BodyBuild::Chubby => "chubby",
            BodyBuild::Fluffy => "fluffy",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "slim" | "esbelto" | "delgado" => Some(BodyBuild::Slim),
            "normal" => Some(BodyBuild::Normal),
            "chubby" | "gordito" | "chonky" => Some(BodyBuild::Chubby),
            "fluffy" | "peludo" | "esponjoso" => Some(BodyBuild::Fluffy),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub fn display_name(self) -> &'static str {
        match self {
            BodyBuild::Slim => "Esbelto y Ágil",
            BodyBuild::Normal => "Normal",
            BodyBuild::Chubby => "Gordito (Chonky)",
            BodyBuild::Fluffy => "Peludo / Esponjoso",
        }
    }

    #[allow(dead_code)]
    pub fn short_label(self) -> &'static str {
        match self {
            BodyBuild::Slim => "Esbelto",
            BodyBuild::Normal => "Normal",
            BodyBuild::Chubby => "Gordito",
            BodyBuild::Fluffy => "Peludo",
        }
    }
}

/// Gorros y trajes de todas las temporadas del año (incluyendo el Gorro Cóptero).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatAccessory {
    None,
    PropellerHat,
    SpringFlower,
    SummerSunglasses,
    AutumnScarf,
    WinterSanta,
    HalloweenWitch,
    PartyCrown,
}

impl CatAccessory {
    pub const ALL: [CatAccessory; 8] = [
        CatAccessory::None,
        CatAccessory::PropellerHat,
        CatAccessory::SpringFlower,
        CatAccessory::SummerSunglasses,
        CatAccessory::AutumnScarf,
        CatAccessory::WinterSanta,
        CatAccessory::HalloweenWitch,
        CatAccessory::PartyCrown,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            CatAccessory::None => "none",
            CatAccessory::PropellerHat => "propeller_hat",
            CatAccessory::SpringFlower => "spring_flower",
            CatAccessory::SummerSunglasses => "summer_sunglasses",
            CatAccessory::AutumnScarf => "autumn_scarf",
            CatAccessory::WinterSanta => "winter_santa",
            CatAccessory::HalloweenWitch => "halloween_witch",
            CatAccessory::PartyCrown => "party_crown",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "none" | "ninguno" => Some(CatAccessory::None),
            "propeller_hat" | "gorro_coptero" | "coptero" => Some(CatAccessory::PropellerHat),
            "spring_flower" | "primavera" | "flores" => Some(CatAccessory::SpringFlower),
            "summer_sunglasses" | "verano" | "gafas" => Some(CatAccessory::SummerSunglasses),
            "autumn_scarf" | "otono" | "bufanda" => Some(CatAccessory::AutumnScarf),
            "winter_santa" | "invierno" | "navidad" => Some(CatAccessory::WinterSanta),
            "halloween_witch" | "halloween" | "brujo" => Some(CatAccessory::HalloweenWitch),
            "party_crown" | "corona" | "rey" => Some(CatAccessory::PartyCrown),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub fn display_name(self) -> &'static str {
        match self {
            CatAccessory::None => "Sin gorro ni traje",
            CatAccessory::PropellerHat => "Gorro Cóptero (hélice giratoria)",
            CatAccessory::SpringFlower => "Primavera: Corona de Flores",
            CatAccessory::SummerSunglasses => "Verano: Sombrero de Sol y Gafas",
            CatAccessory::AutumnScarf => "Otoño: Boina y Bufanda Cálida",
            CatAccessory::WinterSanta => "Invierno: Gorro y Bufanda Navideña",
            CatAccessory::HalloweenWitch => "Halloween: Sombrero de Brujo",
            CatAccessory::PartyCrown => "Especial: Corona Real y Capa",
        }
    }

    #[allow(dead_code)]
    pub fn short_label(self) -> &'static str {
        match self {
            CatAccessory::None => "Ninguno",
            CatAccessory::PropellerHat => "Gorro Cóptero",
            CatAccessory::SpringFlower => "Primavera (Flores)",
            CatAccessory::SummerSunglasses => "Verano (Sol/Gafas)",
            CatAccessory::AutumnScarf => "Otoño (Boina/Bufanda)",
            CatAccessory::WinterSanta => "Invierno (Navidad)",
            CatAccessory::HalloweenWitch => "Halloween (Brujo)",
            CatAccessory::PartyCrown => "Corona Real",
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
    pub const ALL: [PetScale; 3] = [PetScale::Small, PetScale::Normal, PetScale::Large];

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

    #[allow(dead_code)]
    pub fn short_label(self) -> &'static str {
        match self {
            PetScale::Small => "Pequeño (40px)",
            PetScale::Normal => "Normal (60px)",
            PetScale::Large => "Grande (80px)",
        }
    }
}

/// Preferencias persistentes en `config.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub skin: CatSkin,
    pub eye_color: EyeColor,
    pub body_build: BodyBuild,
    pub accessory: CatAccessory,
    pub scale: PetScale,
    pub follow_mouse: bool,
    pub climb_windows: bool,
    pub sound_enabled: bool,
    pub bed_x: Option<i32>,
    pub bowls_x: Option<i32>,
    pub scratcher_x: Option<i32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            skin: CatSkin::Black,
            eye_color: EyeColor::Default,
            body_build: BodyBuild::Normal,
            accessory: CatAccessory::None,
            scale: PetScale::Normal,
            follow_mouse: false,
            climb_windows: true,
            sound_enabled: true,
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
            "{{\n  \"skin\": \"{}\",\n  \"eye_color\": \"{}\",\n  \"body_build\": \"{}\",\n  \"accessory\": \"{}\",\n  \"scale\": \"{}\",\n  \"follow_mouse\": {},\n  \"climb_windows\": {},\n  \"sound_enabled\": {},\n  \"bed_x\": {},\n  \"bowls_x\": {},\n  \"scratcher_x\": {}\n}}\n",
            self.skin.as_str(),
            self.eye_color.as_str(),
            self.body_build.as_str(),
            self.accessory.as_str(),
            self.scale.as_str(),
            self.follow_mouse,
            self.climb_windows,
            self.sound_enabled,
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
        if let Some(eye_raw) = extract_json_string(input, "eye_color") {
            if let Some(eye) = EyeColor::from_str(&eye_raw) {
                cfg.eye_color = eye;
            }
        }
        if let Some(build_raw) = extract_json_string(input, "body_build") {
            if let Some(build) = BodyBuild::from_str(&build_raw) {
                cfg.body_build = build;
            }
        }
        if let Some(acc_raw) = extract_json_string(input, "accessory") {
            if let Some(acc) = CatAccessory::from_str(&acc_raw) {
                cfg.accessory = acc;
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
        if let Some(sound) = extract_json_bool(input, "sound_enabled") {
            cfg.sound_enabled = sound;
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
            skin: CatSkin::Calico,
            eye_color: EyeColor::Heterochromia,
            body_build: BodyBuild::Chubby,
            accessory: CatAccessory::PropellerHat,
            scale: PetScale::Large,
            follow_mouse: true,
            climb_windows: false,
            sound_enabled: false,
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
        let parsed =
            Config::from_json_str("{\"skin\": \"white\", \"bed_x\": null, \"unknown\": 123}");
        assert_eq!(parsed.skin, CatSkin::White);
        assert_eq!(parsed.eye_color, EyeColor::Default);
        assert_eq!(parsed.body_build, BodyBuild::Normal);
        assert_eq!(parsed.accessory, CatAccessory::None);
        assert_eq!(parsed.scale, PetScale::Normal);
        assert!(!parsed.follow_mouse);
        assert!(parsed.climb_windows);
        assert!(parsed.sound_enabled);
        assert_eq!(parsed.bed_x, None);
        assert_eq!(parsed.bowls_x, None);
        assert_eq!(parsed.scratcher_x, None);

        let empty = Config::from_json_str("not valid json");
        assert_eq!(empty, Config::default());
    }

    #[test]
    fn skin_toggle_cycles_through_all_skins() {
        let mut s = CatSkin::Black;
        for _ in 0..CatSkin::ALL.len() {
            s = s.toggle();
        }
        assert_eq!(s, CatSkin::Black);
    }
}
