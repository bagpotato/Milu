use crate::config::CatSkin;

/// Dimensión lógica del lienzo base del gato en píxeles.
pub const BASE_SIZE: usize = 20;

/// Dimensiones lógicas de cama y cuencos.
pub const PROP_WIDTH: usize = 24;
pub const PROP_HEIGHT: usize = 20;

/// Dimensiones lógicas del rascador.
pub const SCRATCHER_WIDTH: usize = 20;
pub const SCRATCHER_HEIGHT: usize = 24;

/// Grupo de animación actual del gato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimKind {
    Walk,
    Idle,
    Groom,
    Eat,
    Scratch,
    Sleep,
    Drag,
    Fall,
}

/// Parámetros continuos a 60 FPS para suavizar transiciones, partículas y deformación elástica.
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderFx {
    pub squash: f32,
    pub drag_sway_px: f32,
    pub heart_progress: Option<f32>,
    pub sleep_phase: Option<f32>,
    pub airborne_vy: Option<f32>,
}

#[derive(Clone, Copy)]
struct Palette {
    outline: [u8; 4], // RGBA
    fur: [u8; 4],     // Pelaje principal
    shade: [u8; 4],   // Brillo/sombra sutil del pelaje
    eyelid: [u8; 4],  // Párpado visible al cerrar los ojos
    accent: [u8; 4],  // Interior de orejas / nariz
    eye: [u8; 4],     // Ojos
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

fn palette_for(skin: CatSkin) -> Palette {
    match skin {
        CatSkin::Black => BLACK_PALETTE,
        CatSkin::White => WHITE_PALETTE,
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

// --- WALK (8 frames suaves, perfil derecho, patas en fila 19) ---
const WALK_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "..OO......OFFFFEFO..",
    ".OFO......OFFFFPFO..",
    ".OFO...OOOOOFFFFOO..",
    "..OFOOOFFFFFFFFFFO..",
    "..OFFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    ".....OFOO...OOFO....",
    "....OFO......OFO....",
    "...OFO........OFO...",
    "...OO..........OO...",
];

const WALK_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "...OO.....OFFFFEFO..",
    "..OFO.....OFFFFPFO..",
    "..OFO..OOOOOFFFFOO..",
    "...OFOOFFFFFFFFFFO..",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    ".....OOFO...OFOO....",
    ".....OFO.....OFO....",
    "....OFO......OFO....",
    "....OO........OO....",
    "....OO........OO....",
];

const WALK_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "...OO.....OFFFFEFO..",
    "..OFO.....OFFFFPFO..",
    "..OFO..OOOOOFFFFOO..",
    "...OFOOFFFFFFFFFFO..",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    "......OFO...OFO.....",
    "......OFO...OFO.....",
    "......OFO...OFO.....",
    "......OO.....OO.....",
];

const WALK_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "....OO....OFFFFEFO..",
    "...OFO....OFFFFPFO..",
    "...OFO.OOOOOFFFFOO..",
    "....OFOFFFFFFFFFFO..",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    "......OFOO.OOFO.....",
    ".......OFO.OFO......",
    ".......OFO.OFO......",
    ".......OO...OO......",
    ".......OO...OO......",
];

const WALK_4: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "....OO....OFFFFEFO..",
    "...OFO....OFFFFPFO..",
    "...OFO.OOOOOFFFFOO..",
    "....OFOFFFFFFFFFFO..",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    "......OOFO.OFOO.....",
    ".......OFO.OFO......",
    ".......OFO.OFO......",
    ".......OO...OO......",
];

const WALK_5: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "...OO.....OFFFFEFO..",
    "..OFO.....OFFFFPFO..",
    "..OFO..OOOOOFFFFOO..",
    "...OFOOFFFFFFFFFFO..",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    "......OFOO..OFO.....",
    ".....OFO....OFO.....",
    ".....OFO....OFO.....",
    ".....OO......OO.....",
    ".....OO......OO.....",
];

const WALK_6: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "...OO.....OFFFFEFO..",
    "..OFO.....OFFFFPFO..",
    "..OFO..OOOOOFFFFOO..",
    "...OFOOFFFFFFFFFFO..",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    ".....OFOO...OFO.....",
    ".....OFO....OFO.....",
    ".....OFO....OFO.....",
    ".....OO......OO.....",
];

const WALK_7: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "...........OO..OO...",
    "..........OFPOOPFO..",
    "..........OFFFFFFO..",
    "..OO......OFFFFEFO..",
    ".OFO......OFFFFPFO..",
    ".OFO...OOOOOFFFFOO..",
    "..OFOOOFFFFFFFFFFO..",
    "..OFFFFFFFFSFFFFO...",
    "...OFFFFFFFSFFFFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    ".....OFOO...OOFO....",
    "....OFO......OFO....",
    "....OFO......OFO....",
    "...OO.........OO....",
    "...OO.........OO....",
];

// --- IDLE (8 frames sentado con vaivén de cola continuo + parpadeo en 3 pasos) ---
const IDLE_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFEFFEFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOO.....",
    ".......OFFFFFFO.....",
    "......OFSFFFFFSO....",
    "..OO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFOOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

const IDLE_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFEFFEFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOO.....",
    ".......OFFFFFFO.....",
    "..OO..OFSFFFFFSO....",
    ".OFO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFO.OFFFFFFFFO....",
    "...OFOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

const IDLE_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFEFFEFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOO.....",
    ".OO....OFFFFFFO.....",
    "OFO...OFSFFFFFSO....",
    "OFO...OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFO.OFFFFFFFFO....",
    "...OFOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

// Parpadeo paso 1 (semi-cerrado)
const IDLE_BLINK_HALF: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFLFFLFFO....",
    "......OFFEFFEFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOO.....",
    ".......OFFFFFFO.....",
    "......OFSFFFFFSO....",
    "..OO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFOOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

// Parpadeo paso 2 (cerrado)
const IDLE_BLINK_CLOSED: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFLFFLFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOO.....",
    ".......OFFFFFFO.....",
    "......OFSFFFFFSO....",
    "..OO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFOOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

// --- GROOM (6 frames fluidos acicalándose la patita) ---
const GROOM_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFLFFLFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOO.....",
    ".......OFFFFFFO.....",
    "......OFSFFFFFSOO...",
    "..OO..OFFFFFFFFOFO..",
    ".OFO..OFFFFFFFFOO...",
    ".OFO..OFFFFFFFFO....",
    "..OFOOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

const GROOM_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFLFFLFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOO.....",
    ".......OFFFFFFOOO...",
    "......OFSFFFFFPOFO..",
    "..OO..OFFFFFFFFOO...",
    ".OFO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFOOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

const GROOM_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFLFFLFFO....",
    "......OFFFFPFFFO....",
    ".......OOFFFFOOO....",
    "......OFSFFFFPOFO...",
    "..OO..OFFFFFFFFOO...",
    ".OFO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFOOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

const GROOM_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFLFFLFFO....",
    "......OFFFFPFOFO....",
    ".......OOFFFFOOO....",
    "......OFSFFFFFSO....",
    "..OO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    ".OFO..OFFFFFFFFO....",
    "..OFOOFFFFFFFFFO....",
    "...OOFFFFFFFFFO.....",
    ".....OOOOOOOOO......",
];

// --- EAT (6 frames suaves comiendo del cuenco) ---
const EAT_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "..OO......OO..OO....",
    ".OFO.....OFPOOPFO...",
    ".OFO..OOOOFFFFFFO...",
    "..OFOOFFFFFFFFFFO...",
    "..OFFFFFFFFEFFEFO...",
    "...OFFFFFFFSFFPFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    ".....OFOO...OOFO....",
    ".....OFO.....OFO....",
    ".....OFO.....OFO....",
    ".....OO.......OO....",
];

const EAT_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "..OO......OO..OO....",
    ".OFO.....OFPOOPFO...",
    ".OFO..OOOOFFFFFFO...",
    "..OFOOFFFFFFFFFFO...",
    "..OFFFFFFFFLFFLFO...",
    "...OFFFFFFFSFFPFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFFO...",
    ".....OFOO...OOFO....",
    ".....OFO.....OFO....",
    ".....OO.......OO....",
];

const EAT_2: [&str; BASE_SIZE] = [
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
    "..OO......OO..OO....",
    ".OFO..OOOOFPOOPFO...",
    ".OFO.OFFFFFFFFFFO...",
    "..OFOOFFFFFLFFLFO...",
    "...OFFFFFFFSFFPFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFO....",
    ".....OFOO...OOFO....",
    ".....OFO.....OFO....",
    ".....OO.......OO....",
];

const EAT_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "..OO......OO..OO....",
    ".OFO..OOOOFPOOPFO...",
    ".OFO.OFFFFFFFFFFO...",
    "..OFOOFFFFFLFFLFO...",
    "...OFFFFFFFPFFPFO...",
    "...OFFFFFFFFFFFFO...",
    "....OOFFFFFFFFFO....",
    ".....OFOO...OOFO....",
    ".....OFO.....OFO....",
    ".....OFO.....OFO....",
    ".....OO.......OO....",
];

// --- SCRATCH (8 frames fluidos erguido alternando brazos sobre el poste, patas en fila 19) ---
const SCRATCH_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFEFFEFO....",
    "......OFFFFFPFFO....",
    ".......OOFFFFOOOOO..",
    ".......OFFFFFFFOFFO.",
    "..OO..OFSFFFFSOOOO..",
    ".OFO..OFFFFFFFO.....",
    ".OFO..OFFFFFFFOOOOO.",
    "..OFO.OFFFFFFFOFFFO.",
    "...OFOOFFFFFFFOOOO..",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

const SCRATCH_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFEFFEFO....",
    "......OFFFFFPFFO....",
    ".......OOFFFFOO.....",
    ".......OFFFFFFOOOO..",
    "..OO..OFSFFFFSOFFFO.",
    ".OFO..OFFFFFFFOOOO..",
    ".OFO..OFFFFFFFOOOO..",
    "..OFO.OFFFFFFFOFO...",
    "...OFOOFFFFFFFOO....",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

const SCRATCH_2: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFEFFEFO....",
    "......OFFFFFPFFO....",
    ".......OOFFFFOOOO...",
    ".......OFFFFFFOFFO..",
    "..OO..OFSFFFFSOOOOO.",
    ".OFO..OFFFFFFFOFFFO.",
    ".OFO..OFFFFFFFOOOO..",
    "..OFO.OFFFFFFFO.....",
    "...OFOOFFFFFFFO.....",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

const SCRATCH_3: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFLFFLFO....",
    "......OFFFFFPFFOOOO.",
    ".......OOFFFFFOFFFO.",
    ".......OFFFFFFOOOO..",
    "..OO..OFSFFFFSO.....",
    ".OFO..OFFFFFFFO.....",
    ".OFO..OFFFFFFFOOOOO.",
    "..OFO.OFFFFFFFOFFFO.",
    "...OFOOFFFFFFFOOOO..",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

const SCRATCH_4: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFLFFLFO....",
    "......OFFFFFPFFO....",
    ".......OOFFFFOOOOO..",
    ".OO....OFFFFFFFOFFO.",
    "OFO...OFSFFFFSOOOO..",
    "OFO...OFFFFFFFO.....",
    ".OFO..OFFFFFFFOOO...",
    "..OFO.OFFFFFFFOFO...",
    "...OFOOFFFFFFFOO....",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

const SCRATCH_5: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFEFFEFO....",
    "......OFFFFFPFFO....",
    ".......OOFFFFOO.....",
    ".OO....OFFFFFFOOOO..",
    "OFO...OFSFFFFSOFFFO.",
    "OFO...OFFFFFFFOOOO..",
    ".OFO..OFFFFFFFOFO...",
    "..OFO.OFFFFFFFOO....",
    "...OFOOFFFFFFFO.....",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

const SCRATCH_6: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFEFFEFO....",
    "......OFFFFFPFFOOO..",
    ".......OOFFFFFOFFO..",
    ".......OFFFFFFFOO...",
    "..OO..OFSFFFFSO.....",
    ".OFO..OFFFFFFFOOOOO.",
    ".OFO..OFFFFFFFOFFFO.",
    "..OFO.OFFFFFFFOOOO..",
    "...OFOOFFFFFFFO.....",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

const SCRATCH_7: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "....................",
    ".......OO....OO.....",
    "......OFPO..OPFO....",
    "......OFFOOOOFFO....",
    "......OFFFFFFFFO....",
    "......OFFFEFFEFO....",
    "......OFFFFFPFFOOOO.",
    ".......OOFFFFFOFFFO.",
    ".......OFFFFFFOOOO..",
    "..OO..OFSFFFFSO.....",
    ".OFO..OFFFFFFFO.....",
    ".OFO..OFFFFFFFOOOO..",
    "..OFO.OFFFFFFFOFFO..",
    "...OFOOFFFFFFFOOO...",
    "....OOFFFFFFFFO.....",
    "......OFFFFFFFO.....",
    "......OFO..OFO......",
    "......OOO..OOO......",
];

// --- SLEEP (6 frames de respiración suave; las zZz se dibujan a 60 FPS) ---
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
    "....................",
    "..........OO..OO....",
    "......OOOOFFOOFFO...",
    "....OOFFFFFFFFFFFO..",
    "...OFFFFFFFFLFFLFO..",
    "..OFFFFFFFFFFFFPFO..",
    "..OFFSSFFFFFFFFFFO..",
    "..OOFFFFFFFFFFFFO...",
    "...OOOOOOOOOOOOO....",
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
    "..........OO..OO....",
    "......OOOOFFOOFFO...",
    "....OOFFFFFFFFFFFO..",
    "...OFFFFFFFFFFFFFO..",
    "..OFFFFFFFFFLFFLFO..",
    "..OFFFFFFFFFFFFPFO..",
    "..OFFSSFFFFFFFFFFO..",
    "..OOFFFFFFFFFFFFO...",
    "...OOOOOOOOOOOOO....",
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
    ".......OOOO.........",
    ".....OOFFFFOO.OO....",
    "....OFFFFFFFOOFFO...",
    "...OFFFFFFFFFFFFFO..",
    "...OFFFFFFFFFFFFFO..",
    "..OFFFFFFFFFLFFLFO..",
    "..OFFFFFFFFFFFFPFO..",
    "..OFFSSFFFFFFFFFFO..",
    "..OOFFFFFFFFFFFFO...",
    "...OOOOOOOOOOOOO....",
];

// --- DRAG (6 frames pendulares suaves) ---
const DRAG_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    ".....OFSFFFFFSO.....",
    "....OFOFFFFFFOFO....",
    "....OO.OFFFFO.OO....",
    ".......OFFFFO.......",
    "......OFO..OFO......",
    "......OFO..OFO......",
    "......OO....OO......",
    "....................",
    "....................",
];

const DRAG_LEFT: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    ".....OFSFFFFFSO.....",
    "....OFOFFFFFFOFO....",
    "....OO.OFFFFO.OO....",
    "......OFFFFO........",
    ".....OFO..OFO.......",
    "....OFO...OFO.......",
    "....OO.....OO.......",
    "....................",
    "....................",
];

const DRAG_MID: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    ".....OFSFFFFFSO.....",
    ".....OFFFFFFFFO.....",
    "....OFOFFFFFFOFO....",
    "....OO.OFFFFO.OO....",
    ".......OFOOFO.......",
    "......OFO..OFO......",
    "......OO....OO......",
    "....................",
    "....................",
];

const DRAG_RIGHT: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    "......OFFFFFFO......",
    ".....OFFFFFFFFO.....",
    ".....OFSFFFFFSO.....",
    "....OFOFFFFFFOFO....",
    "....OO.OFFFFO.OO....",
    "........OFFFFO......",
    ".......OFO..OFO.....",
    ".......OFO...OFO....",
    ".......OO.....OO....",
    "....................",
    "....................",
];

// --- FALL / JUMP / LEAP (4 frames: ascenso, ápice, descenso 1, descenso 2) ---
const FALL_UP: [&str; BASE_SIZE] = [
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    ".....OOFFFFFFOO.....",
    "....OFOFFFFFFOFO....",
    "....OO.OFFFFO.OO....",
    ".......OFSFSO.......",
    ".......OFFFFO.......",
    ".......OFFFFO.......",
    "......OFO..OFO......",
    "......OFO..OFO......",
    "......OO....OO......",
    ".......OFO..........",
    "........OO..........",
    "....................",
];

const FALL_APEX: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    "....OOOFFFFFFOOO....",
    "...OFOFFFFFFFFOFO...",
    "...OO.OFSFFSFSO.OO..",
    "......OFFFFFFO......",
    ".....OFOFFFFOFO.....",
    ".....OO..OO..OO.....",
    "........OFO.........",
    "........OO..........",
    "....................",
    "....................",
    "....................",
];

const FALL_0: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    "....OOOFFFFFFOOO....",
    "...OFOFFFFFFFFOFO...",
    "...OO.OFSFFSFSO.OO..",
    "......OFFFFFFO......",
    ".....OFOFFFFOFO.....",
    ".....OO.OFOO.OO.....",
    "........OFO.........",
    "........OO..........",
    "....................",
    "....................",
    "....................",
];

const FALL_1: [&str; BASE_SIZE] = [
    "....................",
    "....................",
    "......OO....OO......",
    ".....OFPO..OPFO.....",
    ".....OFFOOOOFFO.....",
    ".....OFFFFFFFFO.....",
    ".....OFFEFFEFFO.....",
    ".....OFFFFPFFFO.....",
    "......OOFFFFOO......",
    "....OOOFFFFFFOOO....",
    "...OFOFFFFFFFFOFO...",
    "...OO.OFSFFSFSO.OO..",
    "......OFFFFFFO......",
    ".....OFOFFFFOFO.....",
    ".....OO..OO..OO.....",
    ".......OFO..........",
    ".......OO...........",
    "....................",
    "....................",
    "....................",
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
    airborne_vy: Option<f32>,
) -> &'static [&'static str; BASE_SIZE] {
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
        AnimKind::Idle => match frame_idx % 8 {
            0 => &IDLE_0,
            1 => &IDLE_1,
            2 => &IDLE_2,
            3 => &IDLE_1,
            4 => &IDLE_BLINK_HALF,
            5 => &IDLE_BLINK_CLOSED,
            6 => &IDLE_BLINK_HALF,
            _ => &IDLE_0,
        },
        AnimKind::Groom => match frame_idx % 6 {
            0 => &GROOM_0,
            1 => &GROOM_1,
            2 => &GROOM_2,
            3 => &GROOM_3,
            4 => &GROOM_2,
            _ => &GROOM_1,
        },
        AnimKind::Eat => match frame_idx % 6 {
            0 => &EAT_0,
            1 => &EAT_1,
            2 => &EAT_2,
            3 => &EAT_3,
            4 => &EAT_2,
            _ => &EAT_1,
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
        AnimKind::Sleep => match frame_idx % 6 {
            0 => &SLEEP_0,
            1 => &SLEEP_1,
            2 => &SLEEP_2,
            3 => &SLEEP_2,
            4 => &SLEEP_1,
            _ => &SLEEP_0,
        },
        AnimKind::Drag => match frame_idx % 6 {
            0 => &DRAG_LEFT,
            1 => &DRAG_0,
            2 => &DRAG_MID,
            3 => &DRAG_RIGHT,
            4 => &DRAG_MID,
            _ => &DRAG_0,
        },
        AnimKind::Fall => match airborne_vy {
            Some(vy) if vy < -45.0 => &FALL_UP,
            Some(vy) if vy <= 45.0 => &FALL_APEX,
            _ => match frame_idx % 2 {
                0 => &FALL_0,
                _ => &FALL_1,
            },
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

/// Renderiza un frame del gato en un buffer BGRA premultiplicado de `(BASE_SIZE * scale)^2` u32,
/// aplicando squash & stretch, balanceo al arrastrar y partículas suaves a 60 FPS.
pub fn render_cat_frame(
    skin: CatSkin,
    anim: AnimKind,
    frame_idx: usize,
    facing_right: bool,
    fx: RenderFx,
    scale: usize,
    out: &mut Vec<u32>,
) {
    let scale = scale.max(1);
    let dim = BASE_SIZE * scale;
    let pal = palette_for(skin);
    let grid = select_frame(anim, frame_idx, fx.airborne_vy);

    let needs_warp = fx.squash.abs() > 0.005 || fx.drag_sway_px.abs() > 0.05;
    if needs_warp {
        let mut base_buf = vec![0u32; dim * dim];
        for (gy, row) in grid.iter().enumerate() {
            let bytes = row.as_bytes();
            for gx in 0..BASE_SIZE {
                let src_x = if facing_right { gx } else { BASE_SIZE - 1 - gx };
                let px = premultiply_bgra(char_to_rgba(bytes[src_x], pal));
                if px != 0 {
                    fill_scaled_pixel(&mut base_buf, dim, gx, gy, scale, px);
                }
            }
        }

        out.resize(dim * dim, 0);
        out.fill(0);

        let sy = (1.0 + fx.squash).clamp(0.75, 1.30);
        let sx = (1.0 - fx.squash * 0.5).clamp(0.80, 1.25);
        let dim_f = dim as f32;
        let half_w = (dim_f - 1.0) * 0.5;
        let bottom = dim_f - 1.0;

        for dy in 0..dim {
            let y_norm = if dim > 1 { dy as f32 / bottom } else { 0.0 };
            let sway = y_norm * y_norm * fx.drag_sway_px;
            let src_y = (bottom - (bottom - dy as f32) / sy).round() as i32;
            if src_y < 0 || src_y >= dim as i32 {
                continue;
            }
            let sy_idx = src_y as usize * dim;
            let dy_idx = dy * dim;
            for dx in 0..dim {
                let src_x = (((dx as f32 - sway) - half_w) / sx + half_w).round() as i32;
                if src_x >= 0 && src_x < dim as i32 {
                    out[dy_idx + dx] = base_buf[sy_idx + src_x as usize];
                }
            }
        }
    } else {
        out.resize(dim * dim, 0);
        out.fill(0);
        for (gy, row) in grid.iter().enumerate() {
            let bytes = row.as_bytes();
            for gx in 0..BASE_SIZE {
                let src_x = if facing_right { gx } else { BASE_SIZE - 1 - gx };
                let px = premultiply_bgra(char_to_rgba(bytes[src_x], pal));
                if px != 0 {
                    fill_scaled_pixel(out, dim, gx, gy, scale, px);
                }
            }
        }
    }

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
}

/// Renderiza la cama del gato en un buffer BGRA premultiplicado de `(PROP_WIDTH * scale) * (PROP_HEIGHT * scale)`.
pub fn render_bed_frame(scale: usize, out: &mut Vec<u32>) {
    render_grid(&BED_TEMPLATE, PROP_WIDTH, PROP_HEIGHT, false, scale, out);
}

/// Renderiza los cuencos de comida y agua según el nivel de pienso (`0..=3`).
pub fn render_bowls_frame(food_level: u8, scale: usize, out: &mut Vec<u32>) {
    let template = match food_level {
        0 => &BOWLS_0,
        1 => &BOWLS_1,
        2 => &BOWLS_2,
        _ => &BOWLS_3,
    };
    render_grid(template, PROP_WIDTH, PROP_HEIGHT, false, scale, out);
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
        let cats: [&[&str; BASE_SIZE]; 37] = [
            &WALK_0, &WALK_1, &WALK_2, &WALK_3, &WALK_4, &WALK_5, &WALK_6, &WALK_7,
            &IDLE_0, &IDLE_1, &IDLE_2, &IDLE_BLINK_HALF, &IDLE_BLINK_CLOSED,
            &GROOM_0, &GROOM_1, &GROOM_2, &GROOM_3,
            &EAT_0, &EAT_1, &EAT_2, &EAT_3,
            &SCRATCH_0, &SCRATCH_1, &SCRATCH_2, &SCRATCH_3, &SCRATCH_4, &SCRATCH_5,
            &SCRATCH_6, &SCRATCH_7,
            &SLEEP_0, &SLEEP_1, &SLEEP_2,
            &DRAG_0, &DRAG_LEFT, &DRAG_MID, &DRAG_RIGHT,
            &FALL_UP,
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
            (AnimKind::Idle, 8),
            (AnimKind::Groom, 6),
            (AnimKind::Eat, 6),
            (AnimKind::Scratch, 8),
            (AnimKind::Sleep, 6),
        ] {
            for frame in 0..count {
                let grid = select_frame(anim, frame, None);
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
        };
        render_cat_frame(CatSkin::Black, AnimKind::Idle, 0, true, fx, 3, &mut black);
        render_cat_frame(CatSkin::White, AnimKind::Idle, 0, true, fx, 3, &mut white);

        assert_eq!(black.len(), 60 * 60);
        assert_eq!(white.len(), 60 * 60);
        assert_ne!(black, white);

        let mut scratcher_idle = Vec::new();
        let mut scratcher_sway = Vec::new();
        let mut scratcher_flipped = Vec::new();
        render_scratcher_frame(0, false, 3, &mut scratcher_idle);
        render_scratcher_frame(1, false, 3, &mut scratcher_sway);
        render_scratcher_frame(0, true, 3, &mut scratcher_flipped);
        assert_eq!(scratcher_idle.len(), 60 * 72);
        assert_ne!(scratcher_idle, scratcher_sway);
        assert_ne!(scratcher_idle, scratcher_flipped);

        for &px in black
            .iter()
            .chain(white.iter())
            .chain(scratcher_idle.iter())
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
}
