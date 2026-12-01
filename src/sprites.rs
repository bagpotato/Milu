use crate::config::{BodyBuild, CatAccessory, CatSkin, EyeColor};

/// Dimensión lógica del lienzo base del gato en píxeles.
pub const BASE_SIZE: usize = 20;

/// Dimensiones lógicas de cama y cuencos.
pub const PROP_WIDTH: usize = 24;
pub const PROP_HEIGHT: usize = 20;

/// Dimensiones lógicas del rascador.
pub const SCRATCHER_WIDTH: usize = 20;
pub const SCRATCHER_HEIGHT: usize = 24;

/// Apariencia completa del gato (pelaje, color de ojos, forma física y accesorio/traje).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatLook {
    pub skin: CatSkin,
    pub eye_color: EyeColor,
    pub body_build: BodyBuild,
    pub accessory: CatAccessory,
}

impl Default for CatLook {
    fn default() -> Self {
        Self {
            skin: CatSkin::Black,
            eye_color: EyeColor::Default,
            body_build: BodyBuild::Normal,
            accessory: CatAccessory::None,
        }
    }
}

/// Grupo de animación actual del gato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimKind {
    Walk,
    Idle,
    Groom,
    Eat,
    Drink,
    Scratch,
    Sleep,
    Drag,
    Fall,
    Beg,
    Dizzy,
    Angry,
}

/// Parámetros continuos a 60 FPS para suavizar transiciones, partículas y deformación elástica.
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderFx {
    pub squash: f32,
    pub drag_sway_px: f32,
    pub heart_progress: Option<f32>,
    pub sleep_phase: Option<f32>,
    pub airborne_vy: Option<f32>,
    pub beg_for_water: Option<bool>,
    pub dizzy_phase: Option<f32>,
    pub angry_phase: Option<f32>,
    pub propeller_phase: f32,
}

#[derive(Clone, Copy)]
struct Palette {
    outline: [u8; 4], // RGBA
    fur: [u8; 4],     // Pelaje principal
    shade: [u8; 4],   // Brillo/sombra sutil del pelaje
    eyelid: [u8; 4],  // Párpado visible al cerrar los ojos
    accent: [u8; 4],  // Interior de orejas / nariz
    eye: [u8; 4],     // Ojos por defecto
    sleep_z: [u8; 4], // Color de zZz
    heart: [u8; 4],   // Color de corazón al acariciar
}

const BLACK_PALETTE: Palette = Palette {
    outline: [0x44, 0x48, 0x5A, 0xFF],
    fur: [0x16, 0x17, 0x1E, 0xFF],
    shade: [0x26, 0x28, 0x35, 0xFF],
    eyelid: [0x58, 0x5E, 0x75, 0xFF],
    accent: [0xB3, 0x62, 0x76, 0xFF],
    eye: [0xFF, 0xDC, 0x4A, 0xFF],
    sleep_z: [0xB8, 0xD4, 0xFF, 0xFF],
    heart: [0xFF, 0x5E, 0x8A, 0xFF],
};

const WHITE_PALETTE: Palette = Palette {
    outline: [0x4C, 0x52, 0x63, 0xFF],
    fur: [0xF8, 0xF9, 0xFD, 0xFF],
    shade: [0xDA, 0xDF, 0xEC, 0xFF],
    eyelid: [0x5A, 0x62, 0x78, 0xFF],
    accent: [0xFF, 0x9E, 0xB5, 0xFF],
    eye: [0x2E, 0xA8, 0xDF, 0xFF],
    sleep_z: [0x6D, 0x9C, 0xE8, 0xFF],
    heart: [0xFF, 0x4D, 0x7D, 0xFF],
};

const ORANGE_PALETTE: Palette = Palette {
    outline: [0x58, 0x31, 0x18, 0xFF],
    fur: [0xF2, 0x96, 0x3F, 0xFF],
    shade: [0xC9, 0x6B, 0x1E, 0xFF],
    eyelid: [0x6E, 0x3E, 0x1E, 0xFF],
    accent: [0xFF, 0x9E, 0xB5, 0xFF],
    eye: [0x45, 0xC8, 0x5E, 0xFF],
    sleep_z: [0xFF, 0xD7, 0x8A, 0xFF],
    heart: [0xFF, 0x4D, 0x7D, 0xFF],
};

const GRAY_PALETTE: Palette = Palette {
    outline: [0x39, 0x40, 0x52, 0xFF],
    fur: [0x89, 0x96, 0xAD, 0xFF],
    shade: [0x6C, 0x78, 0x8F, 0xFF],
    eyelid: [0x49, 0x52, 0x66, 0xFF],
    accent: [0xE3, 0x8A, 0x9E, 0xFF],
    eye: [0xFF, 0xC9, 0x3C, 0xFF],
    sleep_z: [0xA9, 0xCC, 0xFF, 0xFF],
    heart: [0xFF, 0x5E, 0x8A, 0xFF],
};

const CALICO_PALETTE: Palette = Palette {
    outline: [0x46, 0x3A, 0x35, 0xFF],
    fur: [0xF8, 0xF5, 0xEE, 0xFF],
    shade: [0xE8, 0x8B, 0x38, 0xFF],
    eyelid: [0x5C, 0x4D, 0x46, 0xFF],
    accent: [0xFF, 0x9A, 0xB0, 0xFF],
    eye: [0x50, 0xC2, 0x64, 0xFF],
    sleep_z: [0x9A, 0xC6, 0xFF, 0xFF],
    heart: [0xFF, 0x4D, 0x7D, 0xFF],
};

const SIAMESE_PALETTE: Palette = Palette {
    outline: [0x3D, 0x2C, 0x24, 0xFF],
    fur: [0xF2, 0xE3, 0xC9, 0xFF],
    shade: [0xD9, 0xC4, 0xA3, 0xFF],
    eyelid: [0x3D, 0x2C, 0x24, 0xFF],
    accent: [0xD4, 0x83, 0x8F, 0xFF],
    eye: [0x38, 0xB2, 0xF6, 0xFF],
    sleep_z: [0x82, 0xC4, 0xFF, 0xFF],
    heart: [0xFF, 0x54, 0x84, 0xFF],
};

const TUXEDO_PALETTE: Palette = Palette {
    outline: [0x3E, 0x42, 0x54, 0xFF],
    fur: [0x1A, 0x1C, 0x24, 0xFF],
    shade: [0xF5, 0xF7, 0xFC, 0xFF], // Pecho y guantes blancos
    eyelid: [0x58, 0x5E, 0x75, 0xFF],
    accent: [0xF5, 0x8C, 0xA2, 0xFF],
    eye: [0x58, 0xD6, 0x6C, 0xFF],
    sleep_z: [0xB8, 0xD4, 0xFF, 0xFF],
    heart: [0xFF, 0x5E, 0x8A, 0xFF],
};

/// Color de un ojo para las muestras del panel (`right_eye` distingue la heterocromía).
pub fn eye_preview_rgba(skin: CatSkin, eye: EyeColor, right_eye: bool) -> [u8; 4] {
    resolve_eye_rgba(palette_for(skin), eye, if right_eye { 12 } else { 7 })
}

fn palette_for(skin: CatSkin) -> Palette {
    match skin {
        CatSkin::Black => BLACK_PALETTE,
        CatSkin::White => WHITE_PALETTE,
        CatSkin::Orange => ORANGE_PALETTE,
        CatSkin::Gray => GRAY_PALETTE,
        CatSkin::Calico => CALICO_PALETTE,
        CatSkin::Siamese => SIAMESE_PALETTE,
        CatSkin::Tuxedo => TUXEDO_PALETTE,
    }
}

fn resolve_eye_rgba(pal: Palette, eye_color: EyeColor, gx: usize) -> [u8; 4] {
    match eye_color {
        EyeColor::Default => pal.eye,
        EyeColor::Amber => [0xFF, 0xD4, 0x3B, 0xFF],
        EyeColor::Blue => [0x33, 0xB0, 0xF6, 0xFF],
        EyeColor::Green => [0x44, 0xD4, 0x62, 0xFF],
        EyeColor::Heterochromia => {
            if gx < 10 {
                [0x33, 0xB0, 0xF6, 0xFF] // Ojo izquierdo azul
            } else {
                [0xFF, 0xD4, 0x3B, 0xFF] // Ojo derecho ámbar
            }
        }
    }
}

fn resolve_skin_fur_rgba(skin: CatSkin, pal: Palette, ch: u8, gx: usize, gy: usize) -> [u8; 4] {
    match skin {
        CatSkin::Orange => {
            // Atigrado naranja: pecho ('S') crema cálido y rayas verticales suaves en el lomo
            if ch == b'S' {
                [0xFD, 0xE2, 0xBC, 0xFF]
            } else if (11..=14).contains(&gy) && matches!(gx, 7 | 10 | 13) {
                [0xD2, 0x6F, 0x22, 0xFF]
            } else {
                pal.fur
            }
        }
        CatSkin::Calico => {
            // Tricolor (Calicó): base blanca con mancha naranja en oreja izquierda/lomo y mancha oscura en cola/oreja derecha
            if ch == b'S' {
                [0xF2, 0xEC, 0xE1, 0xFF]
            } else if (gx <= 8 && gy <= 7) || ((11..=14).contains(&gx) && (12..=15).contains(&gy)) {
                [0xEB, 0x86, 0x2F, 0xFF]
            } else if (gx >= 13 && gy <= 7) || (gx <= 4 && (9..=16).contains(&gy)) {
                [0x26, 0x26, 0x30, 0xFF]
            } else {
                pal.fur
            }
        }
        CatSkin::Siamese => {
            // Siamés: cuerpo crema cálido con puntos chocolate en orejas (filas <= 6), patitas (filas >= 18) y cola (cols <= 4)
            if gy <= 6 || gy >= 18 || gx <= 4 {
                [0x5E, 0x42, 0x33, 0xFF]
            } else if ch == b'S' {
                pal.shade
            } else {
                pal.fur
            }
        }
        CatSkin::Tuxedo => {
            // Esmoquin: babero blanco limpio en el pecho (cols 8..=12, filas 12..=15) y guantes blancos en las patitas
            if gy >= 18 || ((12..=15).contains(&gy) && (9..=12).contains(&gx)) {
                [0xF8, 0xF9, 0xFD, 0xFF]
            } else {
                pal.fur
            }
        }
        _ => {
            if ch == b'S' {
                pal.shade
            } else {
                pal.fur
            }
        }
    }
}

/// Convierte RGBA sin premultiplicar a 0xAARRGGBB premultiplicado (formato BGRA little-endian para DIBSection).
#[inline]
pub fn premultiply_bgra(rgba: [u8; 4]) -> u32 {
    let [r, g, b, a] = rgba;
    if a == 0 {
        return 0;
    }
    let a16 = a as u16;
    let rp = ((r as u16 * a16 + 127) / 255) as u32;
    let gp = ((g as u16 * a16 + 127) / 255) as u32;
    let bp = ((b as u16 * a16 + 127) / 255) as u32;
    ((a as u32) << 24) | (rp << 16) | (gp << 8) | bp
}

// --- Fotogramas del gato (20x20). Generados con contorno automático: todas las poses
// apoyadas comparten la fila 19 como suelo y el cuerpo va centrado para que girar no salte.

const WALK_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "...O.......OPFOFPO..",
    "..OFO.....OFFFFFFO..",
    ".OFO......OFFFFEFFO.",
    ".OFO..OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "...OSFFO..OFFOSSO...",
    "...OSFFO..OFFOSSO...",
    "..OSSOFFOOFFO.OSSO..",
    "..OSSOFFOOFFO.OSSO..",
    "...OO.OO..OO...OO...",
];

const WALK_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "...O.......OPFOFPO..",
    "..OFO.....OFFFFFFO..",
    ".OFO......OFFFFEFFO.",
    ".OFO..OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "...OSFFO..OFFOSSO...",
    "...OSFFO..OFFOSSO...",
    "....OFFO...OOOSSO...",
    ".....OO.......OO....",
];

const WALK_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "..O........OPFOFPO..",
    ".OFO......OFFFFFFO..",
    "OFO.......OFFFFEFFO.",
    "OFO...OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFO.....OSSO....",
    "....OO.......OO.....",
];

const WALK_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "..O........OPFOFPO..",
    ".OFO......OFFFFFFO..",
    "OFO.......OFFFFEFFO.",
    "OFO...OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "..OFFOSSO..OSFFO....",
    "..OFFOSSO..OSFFO....",
    "..OFFOOO...OSSO.....",
    "...OO.......OO......",
];

const WALK_4: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "...O.......OPFOFPO..",
    "..OFO.....OFFFFFFO..",
    ".OFO......OFFFFEFFO.",
    ".OFO..OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "..OFFOSSO..OSFFO....",
    "..OFFOSSO..OSFFO....",
    ".OFFO.OSSOOSSOFFO...",
    ".OFFO.OSSOOSSOFFO...",
    "..OO...OO..OO.OO....",
];

const WALK_5: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "...O.......OPFOFPO..",
    "..OFO.....OFFFFFFO..",
    ".OFO......OFFFFEFFO.",
    ".OFO..OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "..OFFOSSO..OSFFO....",
    "..OFFOSSO..OSFFO....",
    "...OOOSSO...OFFO....",
    "......OO.....OO.....",
];

const WALK_6: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "..O........OPFOFPO..",
    ".OFO......OFFFFFFO..",
    "OFO.......OFFFFEFFO.",
    "OFO...OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "....OSSO...OFFO.....",
    ".....OO.....OO......",
];

const WALK_7: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "...........OFO.OFO..",
    "..O........OPFOFPO..",
    ".OFO......OFFFFFFO..",
    "OFO.......OFFFFEFFO.",
    "OFO...OOOOOFFFFEFPO.",
    ".OFOOOFFFFFFFFFFFO..",
    "..OFFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFFO....",
    "...OFFFFFFFFFFSO....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "...OSFFO..OFFOSSO...",
    "...OSFFO..OFFOSSO...",
    "...OSSO...OFFOOO....",
    "....OO.....OO.......",
];

const IDLE_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFO.O..",
    "....OFFFFFFFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const IDLE_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFO..O.",
    "....OFFFFFFFFFFO.OFO",
    "....OFFFFSSFFFFO.OFO",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const IDLE_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFOO...",
    "....OFFFFFFFFFFOFO..",
    "....OFFFFSSFFFFOFO..",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const IDLE_BLINK_HALF: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFLFFLFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFO.O..",
    "....OFFFFFFFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const IDLE_BLINK_CLOSED: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFLFFLFFO.....",
    ".....OFFFPPFFFO.....",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFO.O..",
    "....OFFFFFFFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const GROOM_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFLFFLFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    "......OFFFFFFOO.....",
    "......OFFFFFOFFO....",
    ".....OFFFFFFOFFO....",
    "....OFFFFFFFOFFO.O..",
    "....OFFFFFFFFOFOOFO.",
    "....OFFFFSSFFFO.OFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const GROOM_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFOO......",
    ".....OFFLFFOFFO.....",
    ".....OFFFPPPFFO.....",
    "......OFFFFOFFO.....",
    "......OFFFFFOFO.....",
    ".....OFFFFFFFOO.....",
    "....OFFFFFFFFFFO.O..",
    "....OFFFFFFFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const GROOM_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFOOFO.....",
    ".....OFFFFOFFO......",
    ".....OFFLFPFFO......",
    ".....OFFFPOFFO......",
    "......OFFFFOFO......",
    ".....OFFFFFFOFO.....",
    "....OFFFFFFFFFFO..O.",
    "....OFFFFFFFFFFO.OFO",
    "....OFFFFSSFFFFO.OFO",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const GROOM_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFOO......",
    ".....OFFLFFOFFO.....",
    ".....OFFFPPPFFO.....",
    "......OFFFFOFFO.....",
    ".....OFFFFFFOFO.....",
    "....OFFFFFFFFOFOO...",
    "....OFFFFFFFFFFOFO..",
    "....OFFFFSSFFFFOFO..",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const EAT_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".O..................",
    "OFO.................",
    "OFO..OOOOOOO.O...O..",
    "OFOOOFFFFFFFOFO.OFO.",
    ".OFFFFFFFFFFOPFOFPO.",
    "..OOFFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFFFFLFFO",
    "...OFFFFFFFOFFFFEFPO",
    "...OFFSOOOOOFFFFFFO.",
    "...OFFSO...OFFFFFO..",
    "...OFFSO...OFFOOO...",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "....OOO.....OOO.....",
];

const EAT_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "..O.................",
    ".OFO................",
    "OFO.................",
    "OFO..OOOOOOO........",
    ".OFOOFFFFFFFOO...O..",
    "..OFFFFFFFFFOFO.OFO.",
    "...OFFFFFFFFOPFOFPO.",
    "...OFFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFFFFFFFO",
    "...OFFSOOOOOFFFFLFPO",
    "...OFFSO...OFFFFFFO.",
    "...OFFSO...OFFFFFO..",
    "...OFFSO...OFFOOO...",
    "...OFFSO...OFFSO....",
    "....OOO.....OOO.....",
];

const EAT_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "..O.................",
    ".OFO................",
    "OFO.................",
    "OFO..OOOOOOO........",
    ".OFOOFFFFFFFOO...O..",
    "..OFFFFFFFFFOFO.OFO.",
    "...OFFFFFFFFOPFOFPO.",
    "...OFFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFFFFFFFO",
    "...OFFSOOOOOFFFFLFPO",
    "...OFFSO...OFFFFFFO.",
    "...OFFSO...OFFFFFO..",
    "...OFFSO...OFFOOO...",
    "...OFFSO...OFFSO....",
    "....OOO.....OOO.....",
];

const EAT_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".O..................",
    "OFO.................",
    "OFO..OOOOOOO.O...O..",
    "OFOOOFFFFFFFOFO.OFO.",
    ".OFFFFFFFFFFOPFOFPO.",
    "..OOFFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFFFFLFFO",
    "...OFFFFFFFOFFFFEFPO",
    "...OFFSOOOOOFFFFFFO.",
    "...OFFSO...OFFFFFO..",
    "...OFFSO...OFFOOO...",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "....OOO.....OOO.....",
];

const EAT_4: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "..O.................",
    ".OFO................",
    "OFO.................",
    "OFO..OOOOOOO........",
    ".OFOOFFFFFFFOO...O..",
    "..OFFFFFFFFFOFO.OFO.",
    "...OFFFFFFFFOPFOFPO.",
    "...OFFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFFFFFFFO",
    "...OFFSOOOOOFFFFLFPO",
    "...OFFSO...OFFFFFFO.",
    "...OFFSO...OFFFFFO..",
    "...OFFSO...OFFOOO...",
    "...OFFSO...OFFSO....",
    "....OOO.....OOO.....",
];

const EAT_5: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "..O.................",
    ".OFO................",
    "OFO.................",
    "OFO..OOOOOOO........",
    ".OFOOFFFFFFFOO...O..",
    "..OFFFFFFFFFOFO.OFO.",
    "...OFFFFFFFFOPFOFPO.",
    "...OFFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFFFFFFFO",
    "...OFFSOOOOOFFFFLFPO",
    "...OFFSO...OFFFFFFO.",
    "...OFFSO...OFFFFFO..",
    "...OFFSO...OFFOOO...",
    "...OFFSO...OFFSO....",
    "....OOO.....OOO.....",
];

const SCRATCH_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFOOOOO...",
    ".......OFFFOFFFFO...",
    ".......OFFFFOFFFFO..",
    "......OFFFFFFOOOO...",
    "......OFFFFFFO......",
    "......OFFFFFFOOO....",
    "..O..OFFFFFFSSSSO...",
    ".OFO.OFFFFFFOSSSSO..",
    ".OFOOOFFFFFFOOOOO...",
    "..OFFFFFFFFFO.......",
    "...OOOFFOOFFO.......",
    "......OO..OO........",
];

const SCRATCH_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFFFFFO...",
    ".......OFFFFOOOO....",
    ".......OFFFOFFFFO...",
    "......OFFFFFOFFFFO..",
    "......OFFFFFFOOOO...",
    "......OFFFFFFSSSO...",
    "..O..OFFFFFFOSSSSO..",
    ".OFO.OFFFFFFOOOOO...",
    ".OFOOOFFFFFFO.......",
    "..OFFFFFFFFFO.......",
    "...OOOFFOOFFO.......",
    "......OO..OO........",
];

const SCRATCH_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFFFFFO...",
    ".......OFFFFFFFO....",
    ".......OFFFFOOOO....",
    "......OFFFFOFFFFO...",
    "......OFFFFFOFFFFO..",
    "..O...OFFFFFFOOOO...",
    ".OFO.OFFFFFFO.......",
    ".OFO.OFFFFFFO.......",
    "..OFOOFFFFFFO.......",
    "...OFFFFFFFFO.......",
    "....OOFFOOFFO.......",
    "......OO..OO........",
];

const SCRATCH_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFFFFFO...",
    ".......OFFFFFFFO....",
    ".......OFFFFFFO.....",
    "......OFFFFFOOOO....",
    "......OFFFFOFFFFO...",
    "..O...OFFFFFOFFFFO..",
    ".OFO.OFFFFFFOOOOO...",
    ".OFO.OFFFFFFO.......",
    "..OFOOFFFFFFO.......",
    "...OFFFFFFFFO.......",
    "....OOFFOOFFO.......",
    "......OO..OO........",
];

const SCRATCH_4: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFFFFFO...",
    ".......OFFFFFFFO....",
    ".......OFFFFFFSSO...",
    "......OFFFFFFSSSSO..",
    "......OFFFFFOOOOO...",
    "......OFFFFOFFFFO...",
    "..O..OFFFFFFOFFFFO..",
    ".OFO.OFFFFFFOOOOO...",
    ".OFOOOFFFFFFO.......",
    "..OFFFFFFFFFO.......",
    "...OOOFFOOFFO.......",
    "......OO..OO........",
];

const SCRATCH_5: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFFFFFO...",
    ".......OFFFFFFFO....",
    ".......OFFFFFFO.....",
    "......OFFFFFOOOO....",
    "......OFFFFOFFFFO...",
    "......OFFFFFOFFFFO..",
    "..O..OFFFFFFOOOOO...",
    ".OFO.OFFFFFFO.......",
    ".OFOOOFFFFFFO.......",
    "..OFFFFFFFFFO.......",
    "...OOOFFOOFFO.......",
    "......OO..OO........",
];

const SCRATCH_6: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFFFFFO...",
    ".......OFFFFFFFO....",
    ".......OFFFFOOOO....",
    "......OFFFFOFFFFO...",
    "......OFFFFFOFFFFO..",
    "..O...OFFFFFFOOOO...",
    ".OFO.OFFFFFFO.......",
    ".OFO.OFFFFFFO.......",
    "..OFOOFFFFFFO.......",
    "...OFFFFFFFFO.......",
    "....OOFFOOFFO.......",
    "......OO..OO........",
];

const SCRATCH_7: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "...........O...O....",
    "..........OFO.OFO...",
    "..........OPFOFPO...",
    ".........OFFFFFFO...",
    ".........OFFFFEFFO..",
    ".........OFFFFEFPO..",
    "........OFFFFFFFO...",
    ".......OFFFFOOOO....",
    ".......OFFFOFFFFO...",
    "......OFFFFFOFFFFO..",
    "......OFFFFFFOOOO...",
    "..O...OFFFFFFSSSO...",
    ".OFO.OFFFFFFOSSSSO..",
    ".OFO.OFFFFFFOOOOO...",
    "..OFOOFFFFFFO.......",
    "...OFFFFFFFFO.......",
    "....OOFFOOFFO.......",
    "......OO..OO........",
];

const SLEEP_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "...........OFOOOFO..",
    ".....OOOOOOOFFFFFO..",
    "....OFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFLLFLLO.",
    "..OFFFFFFFFOFFFPFFO.",
    "..OFFFFFFFFFOFFFFSO.",
    "..OFFSSSSSSSSSSSSO..",
    "...OOOOOOOOOOOOOO...",
];

const SLEEP_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "............O...O...",
    "......OOOOOOFOOOFO..",
    ".....OFFFFFOFFFFFO..",
    "....OFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFLLFLLO.",
    "..OFFFFFFFFOFFFPFFO.",
    "..OFFFFFFFFFOFFFFSO.",
    "..OFFSSSSSSSSSSSSO..",
    "...OOOOOOOOOOOOOO...",
];

const SLEEP_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OOO..O...O...",
    "......OFFFOOFOOOFO..",
    ".....OFFFFFOFFFFFO..",
    "....OFFFFFFOFFFFFFO.",
    "...OFFFFFFFOFLLFLLO.",
    "..OFFFFFFFFOFFFPFFO.",
    "..OFFFFFFFFFOFFFFSO.",
    "..OFFSSSSSSSSSSSSO..",
    "...OOOOOOOOOOOOOO...",
];

const DRAG_0: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    ".....OOFFFFFFOO.....",
    "....OFOFFFFFFOFO....",
    "....OFFFFFFFFFFO....",
    "....OFFFFFFFFFFO....",
    ".....OFFFFFFFFO.....",
    "......OFFFFFFO......",
    "......OFFOFFFO......",
    "......OFFOFFFO......",
    ".......OOOFOO.......",
    ".........OFO........",
    "..........O.........",
];

const DRAG_MID: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    ".....OOFFFFFFOO.....",
    "....OFOFFFFFFOFO....",
    "....OFFFFFFFFFFO....",
    "....OFFFFFFFFFFO....",
    ".....OFFFFFFFFO.....",
    "......OFFFFFFO......",
    "......OFFOFFFO......",
    "......OFFOFFFO......",
    ".......OOOFOO.......",
    ".........OFO........",
    "..........O.........",
];

const DRAG_LEFT: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    ".....OOFFFFFFOO.....",
    "....OFOFFFFFFOFO....",
    "....OFFFFFFFFFFO....",
    "....OFFFFFFFFFFO....",
    ".....OFFFFFFFFO.....",
    "......OFFFFFFO......",
    "......OFFOFFFO......",
    ".....OFFOOFFO.......",
    "......OOOFOO........",
    "........OFO.........",
    ".........O..........",
];

const DRAG_RIGHT: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    ".....OOFFFFFFOO.....",
    "....OFOFFFFFFOFO....",
    "....OFFFFFFFFFFO....",
    "....OFFFFFFFFFFO....",
    ".....OFFFFFFFFO.....",
    "......OFFFFFFO......",
    "......OFFOFFFO......",
    ".......OFFOFFFO.....",
    "........OOOFOO......",
    "..........OFO.......",
    "...........O........",
];

const FALL_UP: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    "....OOFFFFFFFFOO....",
    "...OFOFFEFFEFFOFO...",
    "...OFOFFEFFEFFOFO...",
    "...OFOFFFPPFFFOFO...",
    "....OFOFFFFFFOFO....",
    ".....OOFFFFFFOO.....",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    "......OFFFFFFO......",
    "......OFFOFFFO......",
    "......OFFOFFFO......",
    ".......OO.OFO.......",
    "...........O........",
    "....................",
];

const FALL_APEX: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    "...OOOOFFFFFFOOOO...",
    "..OFFFOFFFFFFOFFFO..",
    "..OFOOFFFFFFFFOOFO..",
    "...O.OFFFFFFFFO.O...",
    "......OFFFFFFO......",
    ".....OFFOOOOFFO.....",
    "....OFFO.OFOOFFO....",
    ".....OO...OFFOO.....",
    "...........OO.......",
    "....................",
    "....................",
];

const FALL_0: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    "....OOFFFFFFFFO.....",
    "...OFOFFEFFEFFOO....",
    "...OFOFFEFFEFFOFO...",
    "...OFFFFFPPFFFFFO...",
    "....OFOFFFFFFOFO....",
    ".....OOFFFFFFOO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    "......OFFFFFFO......",
    ".....OFFOOOOFFO.....",
    "....OFFOOFO.OFFO....",
    ".....OO.OFO..OO.....",
    ".......OFO..........",
    "........O...........",
    "....................",
];

const FALL_1: [&str; BASE_SIZE] = [
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    "....OOFFEFFEFFOO....",
    "...OFOFFEFFEFFOFO...",
    "...OFOFFFPPFFFOFO...",
    "...OFFOFFFFFFOFFO...",
    "....OFOFFFFFFOFO....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    "......OFFFFFFO......",
    ".....OFFOOOOFFO.....",
    "....OFFOOFO.OFFO....",
    ".....OO..OFO.OO.....",
    "..........OFO.......",
    "...........O........",
    "....................",
];

const LAND: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFLFFLFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFO....",
    "...OFFFFFFFFFFFFO...",
    "...OFFFFFFFFFFFFO.O.",
    "...OFFFFFFFFFFFFOOFO",
    "...OFFFFFFFFFFFFFFO.",
    "....OOOOOOOOOOOOOO..",
];

const BEG_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFFO.....",
    "......OFFFFFFO......",
    "......OFFFFFFOO.....",
    ".....OFFFFFFOFFO....",
    "....OFFFFFFFOFFO.O..",
    "....OFFFFFFFOFO.OFO.",
    "....OFFFFSSFFOFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const BEG_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFPPFFOO.....",
    "......OFFPPFOFFO....",
    "......OFFFFFOFFO....",
    ".....OFFFFFFOFO.....",
    "....OFFFFFFFFOFO..O.",
    "....OFFFFFFFFFFO.OFO",
    "....OFFFFSSFFFFO.OFO",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const BEG_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......O......O......",
    ".....OFO....OFO.....",
    ".....OPFOOOOFPO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFOO.....",
    ".....OFFEFFEOFFO....",
    ".....OFFFPPFOFFO....",
    "......OFFPPFOFO.....",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFOO...",
    "....OFFFFFFFFFFOFO..",
    "....OFFFFSSFFFFOFO..",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const DIZZY_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    ".....O......O.......",
    "....OFO....OFO......",
    "....OPFOOOOFPO......",
    "....OFFFFFFFFO......",
    "....OFFFFFFFFO......",
    "....OFFFFFFFFO......",
    "....OFFLFFLFFO......",
    "....OFFFPPFFFO......",
    ".....OFFPFFFO.......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFO..O.",
    "....OFFFFFFFFFFO.OFO",
    "....OFFFFSSFFFFO.OFO",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const DIZZY_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    ".......O......O.....",
    "......OFO....OFO....",
    "......OPFOOOOFPO....",
    "......OFFFFFFFFO....",
    "......OFFFFFFFFO....",
    "......OFFFFFFFFO....",
    "......OFFLFFLFFO....",
    "......OFFFPPFFFO....",
    ".......OFFPFFFO.....",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    "....OFFFFFFFFFFOO...",
    "....OFFFFFFFFFFOFO..",
    "....OFFFFSSFFFFOFO..",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFOOFO.",
    "....OFFFFSSFFFFFFO..",
    ".....OOOOOOOOOOOO...",
];

const ANGRY_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "..O.................",
    ".OFO.......OO...OO..",
    ".OFFO.....OFFOOOFFO.",
    ".OFFO.....OFFFFFFFO.",
    ".OFFO..OOOOFFFFEFFO.",
    "..OFOOOFFFOFFFFFFPO.",
    "...OFFFFFFOFFFFPFO..",
    "...OFFFFFFFOFFFFO...",
    "...OFFFFFFFFOOOO....",
    "....OFFFFFFFFFO.....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "..OFFSO.....OFFSO...",
    "..OFFSO.....OFFSO...",
    "..OFFSO.....OFFSO...",
    "...OOO.......OOO....",
];

const ANGRY_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....O...............",
    "..OOFO.....OO...OO..",
    ".OFFO.....OFFOOOFFO.",
    ".OFFO.....OFFFFFFFO.",
    ".OFFO..OOOOFFFFEFFO.",
    "..OFOOOFFFOFFFFFFPO.",
    "...OFFFFFFOFFFFPFO..",
    "...OFFFFFFFOFFFFO...",
    "...OFFFFFFFFOOOO....",
    "....OFFFFFFFFFO.....",
    "...OFFSOOOOOFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "...OFFSO...OFFSO....",
    "..OFFSO.....OFFSO...",
    "..OFFSO.....OFFSO...",
    "..OFFSO.....OFFSO...",
    "...OOO.......OOO....",
];

// Mini corazón 5x5 flotante
const HEART_OVERLAY: [&str; 5] = [
    ".H.H.",
    "HHHHH",
    "HHHHH",
    ".HHH.",
    "..H..",
];

// Mini 'z' 4x5 flotante
const Z_GLYPH: [&str; 5] = [
    "ZZZZ",
    "..Z.",
    ".Z..",
    "Z...",
    "ZZZZ",
];

// Estrellita de mareo 5x5
const STAR_GLYPH: [&str; 5] = [
    "..S..",
    ".SSS.",
    "SSSSS",
    ".SSS.",
    "..S..",
];

// Marca de enojo 5x5 (💢)
const ANGER_GLYPH: [&str; 5] = [
    "A.A.A",
    ".AAA.",
    "AA.AA",
    ".AAA.",
    "A.A.A",
];

// Bocadillo de pedir comida/agua (7x6)
const BEG_BUBBLE_FOOD: [&str; 6] = [
    ".KKKKK.",
    "KWWWWWK",
    "KWTTTWK",
    "KWNNNWK",
    ".KKKKK.",
    "..KWK..",
];

const BEG_BUBBLE_WATER: [&str; 6] = [
    ".KKKKK.",
    "KWWWWWK",
    "KWWAAWK",
    "KWAAAWK",
    ".KKKKK.",
    "..KWK..",
];

// Icono 16x16 de carita de gato para la bandeja del sistema
const TRAY_ICON_16: [&str; 16] = [
    "................",
    "..OO........OO..",
    ".OFPO......OPFO.",
    ".OFFO......OFFO.",
    ".OFFOOOOOOOOFFO.",
    ".OFFFFFFFFFFFFO.",
    ".OFFFFFFFFFFFFO.",
    ".OFFEEFFFFEEFFO.",
    ".OFFEEFFFFEEFFO.",
    ".OFFFFFPFFFFFFO.",
    ".OFFFFFFFFFFFFO.",
    "..OFFFFPPFFFFO..",
    "..OFFFFFFFFFFO..",
    "...OOFFFFFFOO...",
    ".....OOOOOO.....",
    "................",
];

// --- CAMA (24x20, base en fila 19) ---
const BED_TEMPLATE: [&str; PROP_HEIGHT] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "...KKKKKKKKKKKKKKKKKK...",
    "..KRRRRRRRRRRRRRRRRRRK..",
    ".KRRCCCCCCCCCCCCCCCCRRK.",
    ".KRCCCCCCCCCCCCCCCCCCRK.",
    ".KRCMMMMMMMMMMMMMMMMCRK.",
    ".KRRDDDDDDDDDDDDDDDDRRK.",
    "..KDDDDDDDDDDDDDDDDDDK..",
    "...KKKKKKKKKKKKKKKKKK...",
];

// --- CUENCOS DE COMIDA Y AGUA (24x20, 4 niveles de pienso 0..=3, base en fila 19) ---
const BOWLS_3: [&str; PROP_HEIGHT] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "....KKKK................",
    "...KNTNNK...............",
    "..KNTNTNNK...KKKKKKKK...",
    ".KLLNNNNLLK..KLLWAAALLK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    "KGGGGGGGGGGKKGGGGGGGGGGK",
    ".KKKKKKKKKKKKKKKKKKKKKK.",
];

const BOWLS_2: [&str; PROP_HEIGHT] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "....KKKK................",
    "...KNTNNK....KKKKKKKK...",
    ".KLLNNNNLLK..KLLWAAALLK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    "KGGGGGGGGGGKKGGGGGGGGGGK",
    ".KKKKKKKKKKKKKKKKKKKKKK.",
];

const BOWLS_1: [&str; PROP_HEIGHT] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "..KKKKKKKK...KKKKKKKK...",
    ".KLLNNTNLLK..KLLWAAALLK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    "KGGGGGGGGGGKKGGGGGGGGGGK",
    ".KKKKKKKKKKKKKKKKKKKKKK.",
];

const BOWLS_0: [&str; PROP_HEIGHT] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "..KKKKKKKK...KKKKKKKK...",
    ".KLLEEEELLK..KLLWAAALLK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    ".KBBBBBBBBK..KBBBBBBBBK.",
    "KGGGGGGGGGGKKGGGGGGGGGGK",
    ".KKKKKKKKKKKKKKKKKKKKKK.",
];

// --- RASCADOR (20x24, poste en cols 6..11 y pompón colgante al lado derecho libre, base en fila 23) ---
const SCRATCHER_0: [&str; SCRATCHER_HEIGHT] = [
    "....................",
    "....................",
    "....KKKKKKKKKKKK....",
    "...KCCCCCCCCCCCCK...",
    "...KRRRRRRRRRRRRK...",
    "...KKKKKKKKKKKKKK...",
    "......KIIJHK...K....",
    "......KIJIHK...K....",
    "......KJJIHK..KYK...",
    "......KIIJHK.KQYQK..",
    "......KIJIHK.KYDYK..",
    "......KJJIHK..KKK...",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "..KKKKKKKKKKKKKKKK..",
    ".KRRRRRRRRRRRRRRRRK.",
    ".KDDDDDDDDDDDDDDDDK.",
    "..KKKKKKKKKKKKKKKK..",
];

const SCRATCHER_1: [&str; SCRATCHER_HEIGHT] = [
    "....................",
    "....................",
    "....KKKKKKKKKKKK....",
    "...KCCCCCCCCCCCCK...",
    "...KRRRRRRRRRRRRK...",
    "...KKKKKKKKKKKKKK...",
    "......KIIJHK....K...",
    "......KIJIHK.....K..",
    "......KJJIHK....KYK.",
    "......KIIJHK...KQYQK",
    "......KIJIHK...KYDYK",
    "......KJJIHK....KKK.",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "..KKKKKKKKKKKKKKKK..",
    ".KRRRRRRRRRRRRRRRRK.",
    ".KDDDDDDDDDDDDDDDDK.",
    "..KKKKKKKKKKKKKKKK..",
];

const SCRATCHER_2: [&str; SCRATCHER_HEIGHT] = [
    "....................",
    "....................",
    "....KKKKKKKKKKKK....",
    "...KCCCCCCCCCCCCK...",
    "...KRRRRRRRRRRRRK...",
    "...KKKKKKKKKKKKKK...",
    "......KIIJHK...K....",
    "......KIJIHK..K.....",
    "......KJJIHK.KYK....",
    "......KIIJHK.KQYQK..",
    "......KIJIHK.KYDYK..",
    "......KJJIHK..KKK...",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "..KKKKKKKKKKKKKKKK..",
    ".KRRRRRRRRRRRRRRRRK.",
    ".KDDDDDDDDDDDDDDDDK.",
    "..KKKKKKKKKKKKKKKK..",
];

const SCRATCHER_3: [&str; SCRATCHER_HEIGHT] = [
    "....................",
    "....................",
    "....KKKKKKKKKKKK....",
    "...KCCCCCCCCCCCCK...",
    "...KRRRRRRRRRRRRK...",
    "...KKKKKKKKKKKKKK...",
    "......KIIJHK...K....",
    "......KIJIHK....K...",
    "......KJJIHK...KYK..",
    "......KIIJHK..KQYQK.",
    "......KIJIHK..KYDYK.",
    "......KJJIHK...KKK..",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "......KJJIHK........",
    "......KIIJHK........",
    "......KIJIHK........",
    "..KKKKKKKKKKKKKKKK..",
    ".KRRRRRRRRRRRRRRRRK.",
    ".KDDDDDDDDDDDDDDDDK.",
    "..KKKKKKKKKKKKKKKK..",
];

fn select_frame(
    anim: AnimKind,
    frame_idx: usize,
    fx: RenderFx,
    facing_right: bool,
) -> &'static [&'static str; BASE_SIZE] {
    // Aterrizaje: un instante agachado en vez de deformar el sprite (el estirado
    // no uniforme rompía los píxeles y a veces se comía los ojos).
    if fx.squash < -0.06 && matches!(anim, AnimKind::Idle | AnimKind::Walk | AnimKind::Groom) {
        return &LAND;
    }
    match anim {
        AnimKind::Walk => match frame_idx % 8 {
            0 => &WALK_0,
            1 => &WALK_1,
            2 => &WALK_2,
            3 => &WALK_3,
            4 => &WALK_4,
            5 => &WALK_5,
            6 => &WALK_6,
            _ => &WALK_7,
        },
        // Sentado: la cola se mece despacio y parpadea una vez por ciclo.
        AnimKind::Idle => match frame_idx % 16 {
            0..=2 => &IDLE_0,
            3..=4 => &IDLE_1,
            5..=7 => &IDLE_0,
            8..=9 => &IDLE_2,
            10 => &IDLE_0,
            11 => &IDLE_BLINK_HALF,
            12 => &IDLE_BLINK_CLOSED,
            13 => &IDLE_BLINK_HALF,
            _ => &IDLE_0,
        },
        AnimKind::Groom => match frame_idx % 8 {
            0 => &GROOM_0,
            1 | 3 | 5 => &GROOM_1,
            2 | 4 => &GROOM_2,
            6 => &GROOM_3,
            _ => &GROOM_0,
        },
        AnimKind::Eat | AnimKind::Drink => match frame_idx % 6 {
            0 => &EAT_0,
            1 => &EAT_1,
            2 => &EAT_2,
            3 => &EAT_3,
            4 => &EAT_4,
            _ => &EAT_5,
        },
        AnimKind::Scratch => match frame_idx % 8 {
            0 => &SCRATCH_0,
            1 => &SCRATCH_1,
            2 => &SCRATCH_2,
            3 => &SCRATCH_3,
            4 => &SCRATCH_4,
            5 => &SCRATCH_5,
            6 => &SCRATCH_6,
            _ => &SCRATCH_7,
        },
        // Respiración: inspira, mantiene, espira y descansa.
        AnimKind::Sleep => match frame_idx % 6 {
            0 | 5 => &SLEEP_0,
            1 | 4 => &SLEEP_1,
            _ => &SLEEP_2,
        },
        // En brazos: las patas cuelgan hacia el lado contrario al movimiento.
        AnimKind::Drag => {
            let sway = fx.drag_sway_px;
            if sway.abs() < 1.5 {
                if frame_idx % 6 < 3 {
                    &DRAG_0
                } else {
                    &DRAG_MID
                }
            } else if (sway > 0.0) == facing_right {
                &DRAG_LEFT
            } else {
                &DRAG_RIGHT
            }
        }
        AnimKind::Fall => match fx.airborne_vy {
            Some(vy) if vy < -45.0 => &FALL_UP,
            Some(vy) if vy <= 45.0 => &FALL_APEX,
            _ => match frame_idx % 2 {
                0 => &FALL_0,
                _ => &FALL_1,
            },
        },
        AnimKind::Beg => match frame_idx % 4 {
            0 => &BEG_0,
            1 | 3 => &BEG_1,
            _ => &BEG_2,
        },
        AnimKind::Dizzy => match frame_idx % 2 {
            0 => &DIZZY_0,
            _ => &DIZZY_1,
        },
        AnimKind::Angry => match frame_idx % 2 {
            0 => &ANGRY_0,
            _ => &ANGRY_1,
        },
    }
}

fn char_to_rgba(ch: u8, pal: Palette) -> [u8; 4] {
    match ch {
        b'O' => pal.outline,
        b'F' => pal.fur,
        b'S' => pal.shade,
        b'L' => pal.eyelid,
        b'P' => pal.accent,
        b'E' => pal.eye,
        b'Z' => pal.sleep_z,
        b'H' => pal.heart,
        _ => [0, 0, 0, 0],
    }
}

fn cat_cell_to_rgba(ch: u8, look: CatLook, pal: Palette, gx: usize, gy: usize) -> [u8; 4] {
    match ch {
        b'O' => pal.outline,
        b'F' | b'S' => resolve_skin_fur_rgba(look.skin, pal, ch, gx, gy),
        b'L' => pal.eyelid,
        b'P' => pal.accent,
        b'E' => resolve_eye_rgba(pal, look.eye_color, gx),
        b'Z' => pal.sleep_z,
        b'H' => pal.heart,
        _ => [0, 0, 0, 0],
    }
}

/// Encuentra el tramo continuo principal del torso `O[F/S...F/S]O` en la fila `y` (con al menos `min_fur` celdas de pelaje).
fn find_main_torso_span(row: &[u8; BASE_SIZE], min_fur: usize) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    let mut x = 1usize;
    while x < BASE_SIZE - 1 {
        if row[x] == b'O' && matches!(row[x + 1], b'F' | b'S') {
            let left_o = x;
            let mut r = x + 1;
            while r < BASE_SIZE && matches!(row[r], b'F' | b'S') {
                r += 1;
            }
            if r < BASE_SIZE && row[r] == b'O' {
                let fur_len = r - left_o - 1;
                if fur_len >= min_fur
                    && best.map_or(true, |(bl, br)| fur_len > (br - bl - 1))
                {
                    best = Some((left_o, r));
                }
                x = r + 1;
                continue;
            }
        }
        x += 1;
    }
    best
}

/// Aplica la forma física (`BodyBuild`) directamente sobre la cuadrícula lógica `20x20`,
/// actuando únicamente sobre el torso principal (sin deformar patas individuales, cola, ojos ni sombreros).
fn apply_body_build_grid(
    grid: &mut [[u8; BASE_SIZE]; BASE_SIZE],
    build: BodyBuild,
    anim: AnimKind,
) {
    if build == BodyBuild::Normal || anim == AnimKind::Sleep {
        return;
    }
    let orig = *grid;
    match build {
        BodyBuild::Normal => {}
        BodyBuild::Chubby => {
            // Ensancha únicamente el torso principal (filas 12..=15) en 1 píxel por lado si hay hueco libre
            for y in 12..=15 {
                if let Some((lo, ro)) = find_main_torso_span(&orig[y], 5) {
                    if lo >= 1 && orig[y][lo - 1] == b'.' {
                        grid[y][lo - 1] = b'O';
                        grid[y][lo] = b'F';
                    }
                    if ro + 1 < BASE_SIZE && orig[y][ro + 1] == b'.' {
                        grid[y][ro + 1] = b'O';
                        grid[y][ro] = b'F';
                    }
                }
            }
        }
        BodyBuild::Fluffy => {
            // Mechones esponjosos simétricos en mejillas (fila 8) y torso (filas 13 y 15)
            for (y, min_w) in [(8usize, 5usize), (13, 5), (15, 5)] {
                if let Some((lo, ro)) = find_main_torso_span(&orig[y], min_w) {
                    if lo >= 1 && orig[y][lo - 1] == b'.' {
                        grid[y][lo - 1] = b'O';
                        grid[y][lo] = b'F';
                    }
                    if ro + 1 < BASE_SIZE && orig[y][ro + 1] == b'.' {
                        grid[y][ro + 1] = b'O';
                        grid[y][ro] = b'F';
                    }
                }
            }
        }
        BodyBuild::Slim => {
            // Estiliza el torso principal (filas 12..=15) estrechando 1 píxel el borde derecho si es muy ancho
            for y in 12..=15 {
                if let Some((_lo, ro)) = find_main_torso_span(&orig[y], 8) {
                    if ro + 1 < BASE_SIZE && orig[y][ro + 1] == b'.' {
                        grid[y][ro] = b'.';
                        grid[y][ro - 1] = b'O';
                    }
                }
            }
        }
    }
}

/// Calcula el centro exacto de la cabeza `(head_cx, crown_y, eye_y)` entre las dos orejas del gato.
fn find_head_anchor(grid: &[[u8; BASE_SIZE]; BASE_SIZE], anim: AnimKind) -> (i32, i32, i32) {
    if anim == AnimKind::Sleep {
        // Dormido: orejas en cols 12 y 16 (fila 12), ojos cerrados en la fila 15.
        return (14, 12, 15);
    }
    if matches!(anim, AnimKind::Eat | AnimKind::Drink) {
        // Cabeza agachada sobre el cuenco: se ancla desde la nariz (la 'P' más adelantada),
        // porque el lomo queda por encima de las orejas.
        let mut nose: Option<(i32, i32)> = None;
        for (y, row) in grid.iter().enumerate() {
            for (x, &ch) in row.iter().enumerate() {
                if ch == b'P' && y >= 8 && nose.map_or(true, |(nx, _)| x as i32 > nx) {
                    nose = Some((x as i32, y as i32));
                }
            }
        }
        if let Some((nx, ny)) = nose {
            return (nx - 3, ny - 4, ny - 1);
        }
    }

    // Buscar la primera fila que contiene las puntas de las dos orejas ("OO..OO" o "OO....OO")
    let mut ear_y = None;
    let mut ear_min_x = BASE_SIZE as i32;
    let mut ear_max_x = 0i32;

    for (y, row) in grid.iter().enumerate().take(13) {
        let mut row_os = Vec::new();
        for (x, &ch) in row.iter().enumerate() {
            // Ignorar la cola a la izquierda (x < 5) cuando está erguida
            if ch == b'O' && x >= 5 {
                row_os.push(x as i32);
            }
        }
        if row_os.len() >= 4 {
            ear_y = Some(y as i32);
            ear_min_x = *row_os.first().unwrap();
            ear_max_x = *row_os.last().unwrap();
            break;
        }
    }

    let crown_y = ear_y.unwrap_or(5);
    let head_cx = if ear_max_x > ear_min_x {
        (ear_min_x + ear_max_x) / 2
    } else {
        11
    };

    // Buscar fila de ojos ('E' o 'L') debajo de las orejas
    let mut eye_y = (crown_y + 3).min(16);
    for y in (crown_y as usize + 1)..((crown_y as usize + 6).min(BASE_SIZE)) {
        if grid[y].iter().any(|&c| matches!(c, b'E' | b'L')) {
            eye_y = y as i32;
            break;
        }
    }

    (head_cx, crown_y, eye_y)
}

#[inline]
fn set_base_rgba(
    buf: &mut [u32],
    dim: usize,
    scale: usize,
    gx: i32,
    gy: i32,
    facing_right: bool,
    rgba: [u8; 4],
) {
    if gx < 0 || gx >= BASE_SIZE as i32 || gy < 0 || gy >= BASE_SIZE as i32 {
        return;
    }
    let rx = if facing_right {
        gx as usize
    } else {
        BASE_SIZE - 1 - gx as usize
    };
    let px = premultiply_bgra(rgba);
    if px != 0 {
        fill_scaled_pixel(buf, dim, rx, gy as usize, scale, px);
    }
}

/// Dibuja gorros y trajes de temporada con contorno pixel-art definido (incluyendo el Gorro Cóptero) en 20x20.
fn draw_accessory_on_base(
    buf: &mut [u32],
    dim: usize,
    scale: usize,
    grid: &[[u8; BASE_SIZE]; BASE_SIZE],
    anim: AnimKind,
    accessory: CatAccessory,
    facing_right: bool,
    propeller_phase: f32,
) {
    if accessory == CatAccessory::None {
        return;
    }
    let (cx, crown_y, eye_y) = find_head_anchor(grid, anim);
    let neck_y = (eye_y + 2).min(17);
    let out_col = [0x2C, 0x28, 0x36, 0xFF];

    match accessory {
        CatAccessory::None => {}
        CatAccessory::PropellerHat => {
            // Gorro Cóptero con contorno oscuro, casquete multicolor (rojo, amarillo, azul) y hélice superior giratoria
            let cap_y = (crown_y + 1).max(3);
            let red = [0xEE, 0x3B, 0x48, 0xFF];
            let yellow = [0xFF, 0xD4, 0x38, 0xFF];
            let blue = [0x2E, 0x96, 0xF5, 0xFF];
            let metal = [0xD8, 0xE2, 0xF0, 0xFF];

            // Borde del casquete
            set_base_rgba(buf, dim, scale, cx - 3, cap_y, facing_right, out_col);
            set_base_rgba(buf, dim, scale, cx - 2, cap_y, facing_right, red);
            set_base_rgba(buf, dim, scale, cx - 1, cap_y, facing_right, red);
            set_base_rgba(buf, dim, scale, cx, cap_y, facing_right, yellow);
            set_base_rgba(buf, dim, scale, cx + 1, cap_y, facing_right, blue);
            set_base_rgba(buf, dim, scale, cx + 2, cap_y, facing_right, blue);
            set_base_rgba(buf, dim, scale, cx + 3, cap_y, facing_right, out_col);

            set_base_rgba(buf, dim, scale, cx - 2, cap_y - 1, facing_right, out_col);
            set_base_rgba(buf, dim, scale, cx - 1, cap_y - 1, facing_right, red);
            set_base_rgba(buf, dim, scale, cx, cap_y - 1, facing_right, yellow);
            set_base_rgba(buf, dim, scale, cx + 1, cap_y - 1, facing_right, blue);
            set_base_rgba(buf, dim, scale, cx + 2, cap_y - 1, facing_right, out_col);

            // Mástil central
            let hub_y = (cap_y - 2).max(1);
            set_base_rgba(buf, dim, scale, cx - 1, hub_y, facing_right, out_col);
            set_base_rgba(buf, dim, scale, cx, hub_y, facing_right, metal);
            set_base_rgba(buf, dim, scale, cx + 1, hub_y, facing_right, out_col);

            // Hélice giratoria de 4 fases a alta velocidad
            let phase_idx = ((propeller_phase * 16.0).floor() as i32).rem_euclid(4);
            let blade_y = (hub_y - 1).max(0);
            set_base_rgba(buf, dim, scale, cx, blade_y, facing_right, out_col);
            match phase_idx {
                0 => {
                    for dx in [-4i32, -3, -2, -1, 1, 2, 3, 4] {
                        let c = if dx.abs() == 4 {
                            out_col
                        } else if dx.abs() == 3 {
                            yellow
                        } else {
                            red
                        };
                        set_base_rgba(buf, dim, scale, cx + dx, blade_y, facing_right, c);
                    }
                }
                1 | 3 => {
                    for dx in [-3i32, -2, -1, 1, 2, 3] {
                        let c = if dx.abs() == 3 { out_col } else { yellow };
                        set_base_rgba(buf, dim, scale, cx + dx, blade_y, facing_right, c);
                    }
                }
                _ => {
                    for dx in [-2i32, -1, 1, 2] {
                        let c = if dx.abs() == 2 { out_col } else { metal };
                        set_base_rgba(buf, dim, scale, cx + dx, blade_y, facing_right, c);
                    }
                }
            }
        }
        CatAccessory::SpringFlower => {
            // Primavera: Corona de flores primaverales con hojitas verdes y flores coloridas
            let cr_y = (crown_y + 1).max(1);
            let leaf = [0x38, 0xA8, 0x48, 0xFF];
            let pink = [0xFF, 0x5C, 0x9E, 0xFF];
            let gold = [0xFF, 0xDC, 0x38, 0xFF];
            let cyan = [0x4C, 0xC8, 0xFF, 0xFF];
            set_base_rgba(buf, dim, scale, cx - 3, cr_y, facing_right, leaf);
            set_base_rgba(buf, dim, scale, cx - 2, cr_y, facing_right, pink);
            set_base_rgba(buf, dim, scale, cx - 1, cr_y, facing_right, leaf);
            set_base_rgba(buf, dim, scale, cx, cr_y, facing_right, gold);
            set_base_rgba(buf, dim, scale, cx + 1, cr_y, facing_right, leaf);
            set_base_rgba(buf, dim, scale, cx + 2, cr_y, facing_right, cyan);
            set_base_rgba(buf, dim, scale, cx + 3, cr_y, facing_right, leaf);
            set_base_rgba(buf, dim, scale, cx - 2, (cr_y - 1).max(0), facing_right, gold);
            set_base_rgba(buf, dim, scale, cx, (cr_y - 1).max(0), facing_right, pink);
            set_base_rgba(buf, dim, scale, cx + 2, (cr_y - 1).max(0), facing_right, gold);
        }
        CatAccessory::SummerSunglasses => {
            // Verano: Sombrero de paja con cinta roja y gafas de sol oscuras
            let hat_y = (crown_y + 1).max(2);
            let straw = [0xF3, 0xC6, 0x5F, 0xFF];
            let band = [0xE6, 0x42, 0x42, 0xFF];
            let glass = [0x14, 0x18, 0x24, 0xFF];
            let shine = [0x7E, 0xCE, 0xFF, 0xFF];

            set_base_rgba(buf, dim, scale, cx - 4, hat_y, facing_right, out_col);
            for dx in -3..=3 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y, facing_right, straw);
            }
            set_base_rgba(buf, dim, scale, cx + 4, hat_y, facing_right, out_col);

            set_base_rgba(buf, dim, scale, cx - 3, hat_y - 1, facing_right, out_col);
            for dx in -2..=2 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y - 1, facing_right, band);
                set_base_rgba(buf, dim, scale, cx + dx, (hat_y - 2).max(0), facing_right, straw);
            }
            set_base_rgba(buf, dim, scale, cx + 3, hat_y - 1, facing_right, out_col);

            if anim != AnimKind::Sleep {
                for dx in -3..=3 {
                    let c = if dx == -2 || dx == 1 { shine } else { glass };
                    set_base_rgba(buf, dim, scale, cx + dx, eye_y, facing_right, c);
                }
            }
        }
        CatAccessory::AutumnScarf => {
            // Otoño: Boina cálida color terracota y bufanda otoñal a rayas
            let hat_y = (crown_y + 1).max(2);
            let beret = [0xC8, 0x5A, 0x28, 0xFF];
            let scarf_a = [0xD9, 0x60, 0x22, 0xFF];
            let scarf_b = [0xF5, 0xBE, 0x45, 0xFF];
            set_base_rgba(buf, dim, scale, cx - 3, hat_y, facing_right, out_col);
            for dx in -2..=3 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y, facing_right, beret);
            }
            set_base_rgba(buf, dim, scale, cx + 4, hat_y, facing_right, out_col);
            for dx in -1..=2 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y - 1, facing_right, beret);
            }
            set_base_rgba(buf, dim, scale, cx, (hat_y - 2).max(0), facing_right, out_col);

            if anim != AnimKind::Sleep {
                for dx in -3i32..=3 {
                    let c = if dx.rem_euclid(2) == 0 { scarf_a } else { scarf_b };
                    set_base_rgba(buf, dim, scale, cx + dx, neck_y, facing_right, c);
                }
                set_base_rgba(buf, dim, scale, cx + 2, (neck_y + 1).min(18), facing_right, scarf_a);
                set_base_rgba(buf, dim, scale, cx + 2, (neck_y + 2).min(18), facing_right, scarf_b);
            }
        }
        CatAccessory::WinterSanta => {
            // Invierno: Gorro navideño rojo con reborde blanco contorneado y pompón + bufanda
            let hat_y = (crown_y + 1).max(3);
            let red = [0xE0, 0x2C, 0x36, 0xFF];
            let white = [0xFA, 0xFC, 0xFF, 0xFF];
            set_base_rgba(buf, dim, scale, cx - 4, hat_y, facing_right, out_col);
            for dx in -3..=3 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y, facing_right, white);
            }
            set_base_rgba(buf, dim, scale, cx + 4, hat_y, facing_right, out_col);

            set_base_rgba(buf, dim, scale, cx - 3, hat_y - 1, facing_right, out_col);
            for dx in -2..=2 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y - 1, facing_right, red);
            }
            set_base_rgba(buf, dim, scale, cx + 3, hat_y - 1, facing_right, out_col);

            set_base_rgba(buf, dim, scale, cx - 2, hat_y - 2, facing_right, out_col);
            for dx in -1..=1 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y - 2, facing_right, red);
            }
            set_base_rgba(buf, dim, scale, cx + 2, hat_y - 2, facing_right, out_col);
            // Pompón blanco lateral con contorno
            set_base_rgba(buf, dim, scale, cx - 3, hat_y - 2, facing_right, white);
            set_base_rgba(buf, dim, scale, cx - 4, hat_y - 2, facing_right, out_col);

            if anim != AnimKind::Sleep {
                for dx in -3..=2 {
                    let c = if dx % 2 == 0 { red } else { white };
                    set_base_rgba(buf, dim, scale, cx + dx, neck_y, facing_right, c);
                }
            }
        }
        CatAccessory::HalloweenWitch => {
            // Halloween: Sombrero puntiagudo de brujo morado/negro con hebilla dorada
            let hat_y = (crown_y + 1).max(3);
            let dark = [0x26, 0x1D, 0x3A, 0xFF];
            let purple = [0x8E, 0x44, 0xDF, 0xFF];
            let gold = [0xFF, 0xD4, 0x3B, 0xFF];
            for dx in -4..=4 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y, facing_right, dark);
            }
            set_base_rgba(buf, dim, scale, cx - 3, hat_y - 1, facing_right, dark);
            for dx in -2..=2 {
                let c = if dx == 0 { gold } else { purple };
                set_base_rgba(buf, dim, scale, cx + dx, hat_y - 1, facing_right, c);
            }
            set_base_rgba(buf, dim, scale, cx + 3, hat_y - 1, facing_right, dark);
            for dx in -1..=1 {
                set_base_rgba(buf, dim, scale, cx + dx, hat_y - 2, facing_right, dark);
            }
            set_base_rgba(buf, dim, scale, cx, (hat_y - 3).max(0), facing_right, dark);
        }
        CatAccessory::PartyCrown => {
            // Especial: Corona real de oro con gemas rubí/zafiro y contorno oscuro
            let cr_y = (crown_y + 1).max(2);
            let gold = [0xFF, 0xD4, 0x38, 0xFF];
            let ruby = [0xF0, 0x32, 0x50, 0xFF];
            let sapphire = [0x30, 0xA0, 0xFF, 0xFF];
            set_base_rgba(buf, dim, scale, cx - 3, cr_y, facing_right, out_col);
            for dx in -2i32..=2 {
                let c = if dx == 0 {
                    ruby
                } else if dx.abs() == 2 {
                    sapphire
                } else {
                    gold
                };
                set_base_rgba(buf, dim, scale, cx + dx, cr_y, facing_right, c);
            }
            set_base_rgba(buf, dim, scale, cx + 3, cr_y, facing_right, out_col);
            for dx in [-2i32, 0, 2] {
                set_base_rgba(buf, dim, scale, cx + dx, cr_y - 1, facing_right, gold);
                set_base_rgba(buf, dim, scale, cx + dx, (cr_y - 2).max(0), facing_right, out_col);
            }
            if anim != AnimKind::Sleep {
                for dx in -2i32..=2 {
                    let c = if dx == 0 { gold } else { ruby };
                    set_base_rgba(buf, dim, scale, cx + dx, neck_y, facing_right, c);
                }
            }
        }
    }
}

fn prop_char_to_rgba(ch: u8) -> [u8; 4] {
    match ch {
        b'K' => [0x2C, 0x28, 0x32, 0xFF],
        b'R' => [0xB8, 0x4A, 0x4E, 0xFF],
        b'D' => [0x8E, 0x35, 0x38, 0xFF],
        b'C' => [0xF3, 0xE5, 0xB5, 0xFF],
        b'M' => [0xDF, 0xCC, 0xA0, 0xFF],
        b'B' => [0x6D, 0x93, 0xB8, 0xFF],
        b'L' => [0x9E, 0xC2, 0xE6, 0xFF],
        b'E' => [0x3D, 0x5B, 0x7A, 0xFF],
        b'N' => [0x9C, 0x5A, 0x25, 0xFF],
        b'T' => [0xC9, 0x7E, 0x3B, 0xFF],
        b'A' => [0x3E, 0x9C, 0xE8, 0xFF],
        b'W' => [0x9A, 0xD5, 0xFF, 0xFF],
        b'G' => [0x55, 0x5C, 0x6E, 0xFF],
        b'I' => [0xD9, 0xB9, 0x8B, 0xFF], // Cuerda sisal clara
        b'J' => [0xB8, 0x93, 0x62, 0xFF], // Cuerda sisal media
        b'H' => [0x8C, 0x6A, 0x40, 0xFF], // Cuerda sisal sombra
        b'Y' => [0xFF, 0x7A, 0x9E, 0xFF], // Pompón rosa
        b'Q' => [0xFF, 0xC2, 0xD4, 0xFF], // Brillo pompón
        _ => [0, 0, 0, 0],
    }
}

#[inline]
fn blend_premul_pixel(dst: u32, src_rgba: [u8; 4]) -> u32 {
    let sa = src_rgba[3];
    if sa == 0 {
        return dst;
    }
    if sa == 255 {
        return premultiply_bgra(src_rgba);
    }
    let src = premultiply_bgra(src_rgba);
    let inv_sa = (255 - sa) as u32;

    let da = (dst >> 24) & 0xFF;
    let dr = (dst >> 16) & 0xFF;
    let dg = (dst >> 8) & 0xFF;
    let db = dst & 0xFF;

    let sr = (src >> 16) & 0xFF;
    let sg = (src >> 8) & 0xFF;
    let sb = src & 0xFF;

    let oa = (sa as u32 + (da * inv_sa + 127) / 255).min(255);
    let or = (sr + (dr * inv_sa + 127) / 255).min(oa);
    let og = (sg + (dg * inv_sa + 127) / 255).min(oa);
    let ob = (sb + (db * inv_sa + 127) / 255).min(oa);

    (oa << 24) | (or << 16) | (og << 8) | ob
}

fn draw_overlay_glyph(
    buf: &mut [u32],
    dim: usize,
    glyph: &[&str],
    origin_x: i32,
    origin_y: i32,
    px_scale: usize,
    rgba: [u8; 4],
) {
    if rgba[3] == 0 {
        return;
    }
    for (gy, row) in glyph.iter().enumerate() {
        for (gx, &ch) in row.as_bytes().iter().enumerate() {
            if ch == b'.' {
                continue;
            }
            let x0 = origin_x + (gx * px_scale) as i32;
            let y0 = origin_y + (gy * px_scale) as i32;
            for dy in 0..px_scale as i32 {
                let py = y0 + dy;
                if py < 0 || py >= dim as i32 {
                    continue;
                }
                for dx in 0..px_scale as i32 {
                    let px = x0 + dx;
                    if px < 0 || px >= dim as i32 {
                        continue;
                    }
                    let idx = (py as usize) * dim + (px as usize);
                    buf[idx] = blend_premul_pixel(buf[idx], rgba);
                }
            }
        }
    }
}

/// Dibuja un glifo multicolor usando la tabla de colores de props (`K`, `W`, `T`, `N`, `A`, etc.).
fn draw_multicolor_glyph(
    buf: &mut [u32],
    dim: usize,
    glyph: &[&str],
    origin_x: i32,
    origin_y: i32,
    px_scale: usize,
) {
    for (gy, row) in glyph.iter().enumerate() {
        for (gx, &ch) in row.as_bytes().iter().enumerate() {
            if ch == b'.' {
                continue;
            }
            let rgba = match ch {
                b'W' => [0xFA, 0xFC, 0xFF, 0xF2],
                _ => prop_char_to_rgba(ch),
            };
            if rgba[3] == 0 {
                continue;
            }
            let x0 = origin_x + (gx * px_scale) as i32;
            let y0 = origin_y + (gy * px_scale) as i32;
            for dy in 0..px_scale as i32 {
                let py = y0 + dy;
                if py < 0 || py >= dim as i32 {
                    continue;
                }
                for dx in 0..px_scale as i32 {
                    let px = x0 + dx;
                    if px < 0 || px >= dim as i32 {
                        continue;
                    }
                    let idx = (py as usize) * dim + (px as usize);
                    buf[idx] = blend_premul_pixel(buf[idx], rgba);
                }
            }
        }
    }
}

/// Versión compatible para renderizar solo con `CatSkin` (por defecto ojos/complexión/sin gorro).
#[allow(dead_code)]
pub fn render_cat_frame(
    skin: CatSkin,
    anim: AnimKind,
    frame_idx: usize,
    facing_right: bool,
    fx: RenderFx,
    scale: usize,
    out: &mut Vec<u32>,
) {
    let look = CatLook {
        skin,
        ..CatLook::default()
    };
    render_cat_frame_custom(look, anim, frame_idx, facing_right, fx, scale, out);
}

/// Renderiza un frame del gato con personalización completa (`CatLook`: pelaje, ojos, forma física y gorro/traje)
/// en un buffer BGRA premultiplicado de `(BASE_SIZE * scale)^2` u32, con partículas a 60 FPS.
pub fn render_cat_frame_custom(
    look: CatLook,
    anim: AnimKind,
    frame_idx: usize,
    facing_right: bool,
    fx: RenderFx,
    scale: usize,
    out: &mut Vec<u32>,
) {
    let scale = scale.max(1);
    let dim = BASE_SIZE * scale;
    let pal = palette_for(look.skin);
    let raw_grid = select_frame(anim, frame_idx, fx, facing_right);

    let mut grid = [[b'.'; BASE_SIZE]; BASE_SIZE];
    for (y, row) in raw_grid.iter().enumerate() {
        let bytes = row.as_bytes();
        for x in 0..BASE_SIZE {
            grid[y][x] = bytes[x];
        }
    }
    apply_body_build_grid(&mut grid, look.body_build, anim);

    out.resize(dim * dim, 0);
    out.fill(0);
    for (gy, row) in grid.iter().enumerate() {
        for gx in 0..BASE_SIZE {
            let src_x = if facing_right { gx } else { BASE_SIZE - 1 - gx };
            let px = premultiply_bgra(cat_cell_to_rgba(row[src_x], look, pal, src_x, gy));
            if px != 0 {
                fill_scaled_pixel(out, dim, gx, gy, scale, px);
            }
        }
    }
    draw_accessory_on_base(
        out,
        dim,
        scale,
        &grid,
        anim,
        look.accessory,
        facing_right,
        fx.propeller_phase,
    );

    if let Some(t) = fx.heart_progress {
        let t = t.clamp(0.0, 1.0);
        let alpha_f = if t < 0.15 {
            t / 0.15
        } else if t > 0.65 {
            (1.0 - t) / 0.35
        } else {
            1.0
        };
        let alpha = (alpha_f.clamp(0.0, 1.0) * 255.0).round() as u8;
        let p_scale = (scale - 1).max(1);
        let s_f = scale as f32;
        let cx = (dim as f32 * 0.42) + (t * std::f32::consts::TAU).sin() * (s_f * 1.1);
        let cy = (s_f * 2.2) - t * (s_f * 2.5);
        let mut rgba = pal.heart;
        rgba[3] = alpha;
        draw_overlay_glyph(
            out,
            dim,
            &HEART_OVERLAY,
            cx.round() as i32,
            cy.round() as i32,
            p_scale,
            rgba,
        );
    }

    if let Some(phase) = fx.sleep_phase {
        let s_f = scale as f32;
        let z_scale = (scale - 1).max(1);
        for offset in [0.0f32, 0.5f32] {
            let p = (phase + offset).fract();
            let alpha_f = (p * std::f32::consts::PI).sin().clamp(0.0, 1.0);
            let alpha = (alpha_f * 235.0).round() as u8;
            let zx = (dim as f32 * 0.66) + (p * std::f32::consts::TAU).sin() * (s_f * 0.9);
            let zy = (dim as f32 * 0.44) - p * (s_f * 7.5);
            let mut rgba = pal.sleep_z;
            rgba[3] = alpha;
            draw_overlay_glyph(
                out,
                dim,
                &Z_GLYPH,
                zx.round() as i32,
                zy.round() as i32,
                z_scale,
                rgba,
            );
        }
    }

    // Bocadillo flotante pidiendo comida o agua cuando los cuencos están vacíos
    if let Some(for_water) = fx.beg_for_water {
        let b_scale = (scale - 1).max(1);
        let bob = ((fx.propeller_phase * std::f32::consts::TAU).sin() * (scale as f32 * 0.6))
            .round() as i32;
        let bx = (dim as i32 / 2) - (3 * b_scale as i32);
        let by = (scale as i32 / 2 + bob).max(0);
        let glyph = if for_water {
            &BEG_BUBBLE_WATER
        } else {
            &BEG_BUBBLE_FOOD
        };
        draw_multicolor_glyph(out, dim, glyph, bx, by, b_scale);
    }

    // Estrellitas orbitando sobre la cabeza cuando está mareado tras una caída alta
    if let Some(phase) = fx.dizzy_phase {
        let s_f = scale as f32;
        let star_scale = (scale - 1).max(1);
        let tau = std::f32::consts::TAU;
        for (idx, offset) in [0.0f32, 0.33f32, 0.66f32].iter().enumerate() {
            let angle = (phase + offset) * tau;
            let sx = (dim as f32 * 0.48) + angle.cos() * (s_f * 5.2);
            let sy = (s_f * 3.2) + angle.sin() * (s_f * 1.6);
            let col = if idx % 2 == 0 {
                [0xFF, 0xE0, 0x42, 0xF5]
            } else {
                [0xFF, 0x9E, 0x2C, 0xEB]
            };
            draw_overlay_glyph(
                out,
                dim,
                &STAR_GLYPH,
                sx.round() as i32,
                sy.round() as i32,
                star_scale,
                col,
            );
        }
    }

    // Marca de enojo pulsante (💢) cuando lo molestan o sacuden demasiado
    if let Some(phase) = fx.angry_phase {
        let a_scale = (scale - 1).max(1);
        let s_f = scale as f32;
        let pulse = ((phase * std::f32::consts::TAU * 2.0).sin() * (s_f * 0.5)).round() as i32;
        let ax = (dim as i32 * 3 / 5) + pulse;
        let ay = (scale as i32 + pulse.abs()).max(0);
        draw_overlay_glyph(
            out,
            dim,
            &ANGER_GLYPH,
            ax,
            ay,
            a_scale,
            [0xFF, 0x2E, 0x3B, 0xFA],
        );
    }
}

/// Renderiza la cama del gato en un buffer BGRA premultiplicado de `(PROP_WIDTH * scale) * (PROP_HEIGHT * scale)`.
pub fn render_bed_frame(scale: usize, out: &mut Vec<u32>) {
    render_grid(&BED_TEMPLATE, PROP_WIDTH, PROP_HEIGHT, false, scale, out);
}

/// Renderiza los cuencos de comida (`food_level`: `0..=3`) y agua (`water_level`: `0..=3`).
pub fn render_bowls_frame(food_level: u8, water_level: u8, scale: usize, out: &mut Vec<u32>) {
    let template = match food_level {
        0 => &BOWLS_0,
        1 => &BOWLS_1,
        2 => &BOWLS_2,
        _ => &BOWLS_3,
    };
    render_grid(template, PROP_WIDTH, PROP_HEIGHT, false, scale, out);

    // Ajustar visualmente el cuenco de agua derecho (columnas 13..=22, fila 15) según `water_level`
    let scale = scale.max(1);
    let width = PROP_WIDTH * scale;
    let empty_px = premultiply_bgra(prop_char_to_rgba(b'E'));
    let water_px = premultiply_bgra(prop_char_to_rgba(b'A'));
    let shine_px = premultiply_bgra(prop_char_to_rgba(b'W'));

    let row_cells: [u32; 4] = match water_level {
        0 => [empty_px, empty_px, empty_px, empty_px],
        1 => [empty_px, water_px, water_px, empty_px],
        2 => [water_px, shine_px, water_px, empty_px],
        _ => [shine_px, water_px, water_px, water_px],
    };
    for (i, &px) in row_cells.iter().enumerate() {
        fill_scaled_pixel(out, width, 16 + i, 15, scale, px);
    }
}

/// Renderiza el rascador (`20x24` base) con el pompón colgante animado en el lado libre.
pub fn render_scratcher_frame(frame_idx: usize, flip_x: bool, scale: usize, out: &mut Vec<u32>) {
    let template = match frame_idx % 4 {
        0 => &SCRATCHER_0,
        1 => &SCRATCHER_1,
        2 => &SCRATCHER_2,
        _ => &SCRATCHER_3,
    };
    render_grid(
        template,
        SCRATCHER_WIDTH,
        SCRATCHER_HEIGHT,
        flip_x,
        scale,
        out,
    );
}

fn render_grid(
    grid: &[&str],
    width_base: usize,
    height_base: usize,
    flip_x: bool,
    scale: usize,
    out: &mut Vec<u32>,
) {
    let scale = scale.max(1);
    let width = width_base * scale;
    let height = height_base * scale;
    out.resize(width * height, 0);
    out.fill(0);

    for (gy, row) in grid.iter().take(height_base).enumerate() {
        let bytes = row.as_bytes();
        for gx in 0..width_base {
            let src_x = if flip_x { width_base - 1 - gx } else { gx };
            let px = premultiply_bgra(prop_char_to_rgba(bytes[src_x]));
            if px == 0 {
                continue;
            }
            fill_scaled_pixel(out, width, gx, gy, scale, px);
        }
    }
}

#[inline]
fn fill_scaled_pixel(buf: &mut [u32], stride: usize, gx: usize, gy: usize, scale: usize, px: u32) {
    let y0 = gy * scale;
    let x0 = gx * scale;
    for dy in 0..scale {
        let row_start = (y0 + dy) * stride + x0;
        for dx in 0..scale {
            buf[row_start + dx] = px;
        }
    }
}

/// Genera un icono 16x16 BGRA para la bandeja del sistema.
pub fn render_tray_icon_bgra(skin: CatSkin) -> Vec<u8> {
    let pal = palette_for(skin);
    let mut bytes = Vec::with_capacity(16 * 16 * 4);
    for row in TRAY_ICON_16.iter() {
        for &ch in row.as_bytes() {
            let [r, g, b, a] = char_to_rgba(ch, pal);
            bytes.push(b);
            bytes.push(g);
            bytes.push(r);
            bytes.push(a);
        }
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_templates_have_exact_dimensions() {
        let cats: [&[&str; BASE_SIZE]; 47] = [
            &WALK_0, &WALK_1, &WALK_2, &WALK_3, &WALK_4, &WALK_5, &WALK_6, &WALK_7,
            &IDLE_0, &IDLE_1, &IDLE_2, &IDLE_BLINK_HALF, &IDLE_BLINK_CLOSED,
            &GROOM_0, &GROOM_1, &GROOM_2, &GROOM_3,
            &EAT_0, &EAT_1, &EAT_2, &EAT_3, &EAT_4, &EAT_5, &LAND,
            &SCRATCH_0, &SCRATCH_1, &SCRATCH_2, &SCRATCH_3, &SCRATCH_4, &SCRATCH_5,
            &SCRATCH_6, &SCRATCH_7,
            &SLEEP_0, &SLEEP_1, &SLEEP_2,
            &DRAG_0, &DRAG_LEFT, &DRAG_MID, &DRAG_RIGHT,
            &FALL_UP,
            &BEG_0, &BEG_1, &BEG_2,
            &DIZZY_0, &DIZZY_1,
            &ANGRY_0, &ANGRY_1,
        ];
        for (idx, frame) in cats.iter().enumerate() {
            for (r_idx, row) in frame.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    BASE_SIZE,
                    "Cat frame {idx} row {r_idx} has length {} != {BASE_SIZE}",
                    row.len()
                );
            }
        }
        for (idx, frame) in [&FALL_APEX, &FALL_0, &FALL_1].iter().enumerate() {
            for (r_idx, row) in frame.iter().enumerate() {
                assert_eq!(row.len(), BASE_SIZE, "Fall frame {idx} row {r_idx}");
            }
        }

        let props: [&[&str; PROP_HEIGHT]; 5] =
            [&BED_TEMPLATE, &BOWLS_0, &BOWLS_1, &BOWLS_2, &BOWLS_3];
        for (idx, prop) in props.iter().enumerate() {
            for (r_idx, row) in prop.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    PROP_WIDTH,
                    "Prop {idx} row {r_idx} has length {} != {PROP_WIDTH}",
                    row.len()
                );
            }
        }

        for (idx, scr) in [&SCRATCHER_0, &SCRATCHER_1, &SCRATCHER_2, &SCRATCHER_3]
            .iter()
            .enumerate()
        {
            for (r_idx, row) in scr.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    SCRATCHER_WIDTH,
                    "Scratcher {idx} row {r_idx} has length {} != {SCRATCHER_WIDTH}",
                    row.len()
                );
            }
        }
    }

    #[test]
    fn grounded_animations_and_props_touch_bottom_row() {
        for (anim, count) in [
            (AnimKind::Walk, 8),
            (AnimKind::Idle, 16),
            (AnimKind::Groom, 8),
            (AnimKind::Eat, 6),
            (AnimKind::Drink, 6),
            (AnimKind::Scratch, 8),
            (AnimKind::Sleep, 6),
            (AnimKind::Beg, 4),
            (AnimKind::Dizzy, 2),
            (AnimKind::Angry, 2),
        ] {
            for frame in 0..count {
                let grid = select_frame(anim, frame, RenderFx::default(), true);
                let bottom = grid[BASE_SIZE - 1];
                assert!(
                    bottom.bytes().any(|b| b != b'.'),
                    "{anim:?} frame {frame} bottom row should touch taskbar"
                );
            }
        }

        assert!(BED_TEMPLATE[PROP_HEIGHT - 1].bytes().any(|b| b != b'.'));
        assert!(BOWLS_3[PROP_HEIGHT - 1].bytes().any(|b| b != b'.'));
        assert!(SCRATCHER_0[SCRATCHER_HEIGHT - 1].bytes().any(|b| b != b'.'));
    }

    #[test]
    fn black_and_white_skins_render_distinct_buffers_and_valid_premul() {
        let mut black = Vec::new();
        let mut white = Vec::new();
        let fx = RenderFx {
            squash: -0.15,
            drag_sway_px: 2.5,
            heart_progress: Some(0.5),
            sleep_phase: Some(0.35),
            airborne_vy: None,
            beg_for_water: Some(true),
            dizzy_phase: Some(0.25),
            angry_phase: Some(0.4),
            propeller_phase: 0.3,
        };
        render_cat_frame(CatSkin::Black, AnimKind::Idle, 0, true, fx, 3, &mut black);
        render_cat_frame(CatSkin::White, AnimKind::Idle, 0, true, fx, 3, &mut white);

        assert_eq!(black.len(), 60 * 60);
        assert_eq!(white.len(), 60 * 60);
        assert_ne!(black, white);

        // Verificar todas las skins, accesorios (incluido Gorro Cóptero) y formas físicas
        let mut custom_buf = Vec::new();
        for skin in CatSkin::ALL {
            for acc in CatAccessory::ALL {
                for build in BodyBuild::ALL {
                    let look = CatLook {
                        skin,
                        eye_color: EyeColor::Heterochromia,
                        body_build: build,
                        accessory: acc,
                    };
                    render_cat_frame_custom(
                        look,
                        AnimKind::Idle,
                        0,
                        true,
                        RenderFx {
                            propeller_phase: 0.25,
                            ..RenderFx::default()
                        },
                        3,
                        &mut custom_buf,
                    );
                    assert_eq!(custom_buf.len(), 60 * 60);
                }
            }
        }

        // Verificar que la hélice del Gorro Cóptero cambia al girar
        let mut prop_a = Vec::new();
        let mut prop_b = Vec::new();
        let copter_look = CatLook {
            skin: CatSkin::Orange,
            eye_color: EyeColor::Default,
            body_build: BodyBuild::Normal,
            accessory: CatAccessory::PropellerHat,
        };
        render_cat_frame_custom(
            copter_look,
            AnimKind::Idle,
            0,
            true,
            RenderFx {
                propeller_phase: 0.0,
                ..RenderFx::default()
            },
            3,
            &mut prop_a,
        );
        render_cat_frame_custom(
            copter_look,
            AnimKind::Idle,
            0,
            true,
            RenderFx {
                propeller_phase: 0.10,
                ..RenderFx::default()
            },
            3,
            &mut prop_b,
        );
        assert_ne!(prop_a, prop_b);

        let mut scratcher_idle = Vec::new();
        let mut scratcher_sway = Vec::new();
        let mut scratcher_flipped = Vec::new();
        render_scratcher_frame(0, false, 3, &mut scratcher_idle);
        render_scratcher_frame(1, false, 3, &mut scratcher_sway);
        render_scratcher_frame(0, true, 3, &mut scratcher_flipped);
        assert_eq!(scratcher_idle.len(), 60 * 72);
        assert_ne!(scratcher_idle, scratcher_sway);
        assert_ne!(scratcher_idle, scratcher_flipped);

        // Verificar que los niveles de comida y agua cambian el buffer de cuencos
        let mut bowls_full = Vec::new();
        let mut bowls_no_water = Vec::new();
        render_bowls_frame(3, 3, 3, &mut bowls_full);
        render_bowls_frame(3, 0, 3, &mut bowls_no_water);
        assert_ne!(bowls_full, bowls_no_water);

        for &px in black
            .iter()
            .chain(white.iter())
            .chain(custom_buf.iter())
            .chain(scratcher_idle.iter())
            .chain(bowls_full.iter())
        {
            let a = (px >> 24) & 0xFF;
            let r = (px >> 16) & 0xFF;
            let g = (px >> 8) & 0xFF;
            let b = px & 0xFF;
            assert!(r <= a && g <= a && b <= a, "Invalid premultiplied pixel {px:#010x}");
        }
    }

    #[test]
    fn tray_icon_differs_between_black_and_white() {
        let b = render_tray_icon_bgra(CatSkin::Black);
        let w = render_tray_icon_bgra(CatSkin::White);
        assert_eq!(b.len(), 16 * 16 * 4);
        assert_eq!(w.len(), 16 * 16 * 4);
        assert_ne!(b, w);
    }

    /// Exporta una lámina BMP (animaciones × apariencias) para revisión visual.
    /// Ejecutar con: `MILU_SHEET=ruta.bmp cargo test --offline -- --ignored export_sprite_sheet`
    #[test]
    #[ignore]
    fn export_sprite_sheet() {
        let scale = 3usize;
        let cell = BASE_SIZE * scale + 6;
        let looks: [CatLook; 8] = [
            CatLook { skin: CatSkin::Black, eye_color: EyeColor::Default, body_build: BodyBuild::Normal, accessory: CatAccessory::None },
            CatLook { skin: CatSkin::White, eye_color: EyeColor::Default, body_build: BodyBuild::Normal, accessory: CatAccessory::WinterSanta },
            CatLook { skin: CatSkin::Orange, eye_color: EyeColor::Green, body_build: BodyBuild::Slim, accessory: CatAccessory::None },
            CatLook { skin: CatSkin::Gray, eye_color: EyeColor::Amber, body_build: BodyBuild::Chubby, accessory: CatAccessory::PartyCrown },
            CatLook { skin: CatSkin::Calico, eye_color: EyeColor::Default, body_build: BodyBuild::Fluffy, accessory: CatAccessory::SpringFlower },
            CatLook { skin: CatSkin::Siamese, eye_color: EyeColor::Blue, body_build: BodyBuild::Normal, accessory: CatAccessory::PropellerHat },
            CatLook { skin: CatSkin::Tuxedo, eye_color: EyeColor::Heterochromia, body_build: BodyBuild::Chubby, accessory: CatAccessory::HalloweenWitch },
            CatLook { skin: CatSkin::White, eye_color: EyeColor::Blue, body_build: BodyBuild::Fluffy, accessory: CatAccessory::SummerSunglasses },
        ];
        let anims: [(AnimKind, usize, Option<f32>); 14] = [
            (AnimKind::Idle, 0, None),
            (AnimKind::Idle, 5, None),
            (AnimKind::Walk, 0, None),
            (AnimKind::Walk, 3, None),
            (AnimKind::Groom, 2, None),
            (AnimKind::Eat, 2, None),
            (AnimKind::Scratch, 0, None),
            (AnimKind::Sleep, 0, None),
            (AnimKind::Drag, 1, None),
            (AnimKind::Fall, 0, Some(200.0)),
            (AnimKind::Beg, 1, None),
            (AnimKind::Dizzy, 0, None),
            (AnimKind::Dizzy, 2, None),
            (AnimKind::Angry, 0, None),
        ];
        let sheet_w = looks.len() * cell;
        let sheet_h = anims.len() * cell;
        let mut sheet = vec![0xFF2A_2D38u32; sheet_w * sheet_h];
        let mut buf = Vec::new();
        for (r, &(anim, frame, vy)) in anims.iter().enumerate() {
            for (c, look) in looks.iter().enumerate() {
                let fx = RenderFx {
                    airborne_vy: vy,
                    ..RenderFx::default()
                };
                render_cat_frame_custom(*look, anim, frame, true, fx, scale, &mut buf);
                let dim = BASE_SIZE * scale;
                for y in 0..dim {
                    for x in 0..dim {
                        let px = buf[y * dim + x];
                        if (px >> 24) & 0xFF > 0 {
                            let sx = c * cell + 3 + x;
                            let sy = r * cell + 3 + y;
                            sheet[sy * sheet_w + sx] = px | 0xFF00_0000;
                        }
                    }
                }
            }
        }
        let path = std::env::var("MILU_SHEET").unwrap_or_else(|_| "target/spritesheet.bmp".into());
        let data_size = (sheet_w * sheet_h * 4) as u32;
        let mut bmp = Vec::with_capacity(54 + data_size as usize);
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&(54 + data_size).to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&54u32.to_le_bytes());
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&(sheet_w as i32).to_le_bytes());
        bmp.extend_from_slice(&(-(sheet_h as i32)).to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&32u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&data_size.to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        for &px in &sheet {
            bmp.extend_from_slice(&px.to_le_bytes());
        }
        std::fs::write(path, bmp).expect("write sheet");
    }
}
