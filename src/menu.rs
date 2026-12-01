//! Panel de Milu: una ventana propia dibujada píxel a píxel (bordes escalonados y sombra
//! dura, como los sprites) que sustituye al menú nativo y a la ventana de personalización.
//! Dos pestañas: «Aspecto» (pelaje, ojos, complexión, gorro, tamaño) y «Cuidados».

use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, GdiFlush, GetMonitorInfoW, GetTextExtentPoint32W, MonitorFromPoint,
    SelectObject, SetBkMode, SetTextColor, TextOutW, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS,
    DEFAULT_CHARSET, DEFAULT_PITCH, HDC, HFONT, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    OUT_DEFAULT_PRECIS, TRANSPARENT,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

use crate::config::{BodyBuild, CatAccessory, CatSkin, EyeColor, PetScale};
use crate::pet_state::BehaviorState;
use crate::sprites::{
    eye_preview_rgba, render_cat_frame_custom, render_tray_icon_bgra, AnimKind, CatLook, RenderFx,
};
use crate::win_app::Surface;

// ---------------------------------------------------------------- paleta
// Sacada de los propios sprites: el blanco leche del pelaje de Milu blanco,
// el pizarra de sus contornos y el ámbar de los ojos de Milu negro.
const LECHE: u32 = 0xF5F7FC;
const PIZARRA: u32 = 0x2B2F3D;
const NIEBLA: u32 = 0x8A90A6;
const ESCARCHA: u32 = 0xE3E8F3;
const AMBAR: u32 = 0xFFD23F;

pub const TAB_LOOK: u8 = 0;
pub const TAB_CARE: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Tab(u8),
    Skin(CatSkin),
    Eyes(EyeColor),
    Build(BodyBuild),
    Accessory(CatAccessory),
    Scale(PetScale),
    Eat,
    Drink,
    Refill,
    Scratch,
    ClimbScratcher,
    ToggleSleep,
    Sound,
    FollowMouse,
    ClimbWindows,
    ResetProps,
    Exit,
}

impl MenuAction {
    /// Acciones que mandan a Milu a hacer algo: el panel se cierra para verlo.
    pub fn closes_menu(self) -> bool {
        matches!(
            self,
            MenuAction::Eat
                | MenuAction::Drink
                | MenuAction::Scratch
                | MenuAction::ClimbScratcher
                | MenuAction::ToggleSleep
                | MenuAction::Exit
        )
    }

    fn is_row(self) -> bool {
        !matches!(
            self,
            MenuAction::Tab(_)
                | MenuAction::Skin(_)
                | MenuAction::Eyes(_)
                | MenuAction::Build(_)
                | MenuAction::Accessory(_)
                | MenuAction::Scale(_)
        )
    }
}

/// Lo que el panel necesita saber del gato para dibujarse.
pub struct MenuModel {
    pub look: CatLook,
    pub scale: PetScale,
    pub sound: bool,
    pub follow_mouse: bool,
    pub climb_windows: bool,
    pub behavior: BehaviorState,
    pub food_level: u8,
    pub water_level: u8,
    pub on_scratcher: bool,
    pub anim: AnimKind,
    pub frame_idx: usize,
    pub facing_right: bool,
    pub propeller_phase: f32,
    pub animate: bool,
}

fn status_text(b: BehaviorState) -> &'static str {
    match b {
        BehaviorState::Walking => "Dando un paseo",
        BehaviorState::Sitting => "Descansando",
        BehaviorState::Grooming => "Acicalándose",
        BehaviorState::GoingToBed => "Va camino de la cama",
        BehaviorState::GoingToBowls => "Va a comer",
        BehaviorState::GoingToWater => "Va a beber",
        BehaviorState::GoingToScratcher => "Va al rascador",
        BehaviorState::GoingToJump => "Buscando dónde subirse",
        BehaviorState::Eating => "Comiendo",
        BehaviorState::Drinking => "Bebiendo agua",
        BehaviorState::Begging { for_water: true } => "Te pide agua",
        BehaviorState::Begging { for_water: false } => "Te pide comida",
        BehaviorState::Scratching => "Afilándose las uñas",
        BehaviorState::Sleeping => "Durmiendo",
        BehaviorState::Dizzy => "Un poco mareado",
        BehaviorState::Angry => "Enfadado",
        BehaviorState::Flying => "Volando con la hélice",
        BehaviorState::Dragging => "En brazos",
        BehaviorState::Falling | BehaviorState::Jumping | BehaviorState::Leaping => "Saltando",
    }
}

fn is_sleeping(b: BehaviorState) -> bool {
    matches!(b, BehaviorState::Sleeping | BehaviorState::GoingToBed)
}

fn skin_name(s: CatSkin) -> &'static str {
    match s {
        CatSkin::Black => "Negro",
        CatSkin::White => "Blanco",
        CatSkin::Orange => "Naranja atigrado",
        CatSkin::Gray => "Gris azulado",
        CatSkin::Calico => "Tricolor",
        CatSkin::Siamese => "Siamés",
        CatSkin::Tuxedo => "Esmoquin",
    }
}

fn eye_name(e: EyeColor) -> &'static str {
    match e {
        EyeColor::Default => "Los de su pelaje",
        EyeColor::Amber => "Ámbar",
        EyeColor::Blue => "Azul",
        EyeColor::Green => "Verde",
        EyeColor::Heterochromia => "Uno de cada color",
    }
}

fn build_name(b: BodyBuild) -> &'static str {
    match b {
        BodyBuild::Slim => "Esbelto",
        BodyBuild::Normal => "Normal",
        BodyBuild::Chubby => "Gordito",
        BodyBuild::Fluffy => "Peludo",
    }
}

fn accessory_name(a: CatAccessory) -> &'static str {
    match a {
        CatAccessory::None => "Sin gorro",
        CatAccessory::PropellerHat => "Gorro con hélice",
        CatAccessory::SpringFlower => "Corona de flores",
        CatAccessory::SummerSunglasses => "Sombrero y gafas de sol",
        CatAccessory::AutumnScarf => "Boina y bufanda",
        CatAccessory::WinterSanta => "Gorro de Navidad",
        CatAccessory::HalloweenWitch => "Sombrero de brujo",
        CatAccessory::PartyCrown => "Corona real",
    }
}

fn scale_name(s: PetScale) -> &'static str {
    match s {
        PetScale::Small => "Pequeño",
        PetScale::Normal => "Normal",
        PetScale::Large => "Grande",
    }
}

// ---------------------------------------------------------------- iconos 8x8
const ICON_BOWL: [&str; 8] = [
    "........", "...##...", "..####..", "########", "#......#", ".#....#.", "..####..", "........",
];
const ICON_DROP: [&str; 8] = [
    "...#....", "...#....", "..###...", "..###...", ".##.##..", ".#...#..", ".##.##..", "..###...",
];
const ICON_REFILL: [&str; 8] = [
    "...##...", "...##...", ".######.", "..####..", "...##...", "#......#", "#......#", "########",
];
const ICON_POST: [&str; 8] = [
    "########", "...##...", "..#.##..", "...##...", "..##.#..", "...##...", "..#.##..", "########",
];
const ICON_UP: [&str; 8] = [
    "...##...", "..####..", ".######.", "...##...", "...##...", "...##...", "########", "########",
];
const ICON_MOON: [&str; 8] = [
    "..####..", ".##.....", "##......", "##......", "##......", "##....#.", ".##..##.", "..####..",
];
const ICON_SUN: [&str; 8] = [
    "#..#..#.", ".#.#.#..", "..###...", "####.###", "..###...", ".#.#.#..", "#..#..#.", "........",
];
const ICON_SOUND: [&str; 8] = [
    "...#....", "..##..#.", "####.#..", "####.#.#", "####.#.#", "####.#..", "..##..#.", "...#....",
];
const ICON_CURSOR: [&str; 8] = [
    "#.......", "##......", "#.#.....", "#..#....", "#...#...", "#..###..", "#.#.....", "##......",
];
const ICON_WINDOW: [&str; 8] = [
    "########", "########", "#......#", "#......#", "#......#", "#......#", "########", "........",
];
const ICON_RESET: [&str; 8] = [
    "..####..", ".#....#.", "#.......", "#.....#.", "#....###", ".#...#..", "..###...", "........",
];
const ICON_EXIT: [&str; 8] = [
    "##....##", ".##..##.", "..####..", "...##...", "..####..", ".##..##.", "##....##", "........",
];

#[derive(Clone, Copy)]
struct Item {
    rect: RECT,
    action: MenuAction,
    tab: Option<u8>,
}

/// Fila de título de una sección de la pestaña «Aspecto» (nombre a la izquierda, valor a la derecha).
#[derive(Clone, Copy)]
struct Section {
    y: i32,
    kind: u8, // 0 pelaje, 1 ojos, 2 complexión, 3 gorro, 4 tamaño
}

struct Fonts {
    name: HFONT,
    body: HFONT,
    small: HFONT,
}

impl Fonts {
    fn new(k: f32) -> Self {
        unsafe {
            Self {
                name: make_font("Bahnschrift SemiBold", sz(19.0, k), 600),
                body: make_font("Bahnschrift", sz(14.5, k), 400),
                small: make_font("Bahnschrift", sz(13.0, k), 400),
            }
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        unsafe {
            for f in [self.name, self.body, self.small] {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
        }
    }
}

unsafe fn make_font(face: &str, px: i32, weight: i32) -> HFONT {
    let wide: Vec<u16> = face.encode_utf16().chain(std::iter::once(0)).collect();
    CreateFontW(
        -px,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        OUT_DEFAULT_PRECIS as u32,
        CLIP_DEFAULT_PRECIS as u32,
        CLEARTYPE_QUALITY as u32,
        DEFAULT_PITCH as u32,
        wide.as_ptr(),
    )
}

fn sz(v: f32, k: f32) -> i32 {
    (v * k).round() as i32
}

/// Geometría del panel para un DPI concreto.
struct Metrics {
    k: f32,
    u: i32,  // grosor de borde / "píxel" de la interfaz
    ic: i32, // escala de iconos y miniaturas de gato
    panel_w: i32,
    panel_h: i32,
    pad: i32,
    header_y: i32,
    hero: i32, // escala del gato de la cabecera
    sections: Vec<Section>,
    dividers: Vec<i32>,
    items: Vec<Item>,
}

impl Metrics {
    fn new(dpi: u32) -> Self {
        let k = dpi.max(96) as f32 / 96.0;
        let u = ((2.0 * k).round() as i32).max(2);
        let ic = ((1.5 * k).round() as i32).max(1);
        let hero = ((3.0 * k).round() as i32).max(2);
        let pad = sz(16.0, k);
        let panel_w = sz(316.0, k);
        let inner_w = panel_w - 2 * pad;
        let mut items = Vec::new();
        let mut sections = Vec::new();
        let mut dividers = Vec::new();

        let header_y = u + pad;
        let mut y = header_y + 20 * hero + sz(12.0, k);

        // pestañas
        let tab_h = sz(32.0, k);
        let tab_w = inner_w / 2;
        for (i, t) in [TAB_LOOK, TAB_CARE].into_iter().enumerate() {
            let w = if i == 1 { inner_w - tab_w } else { tab_w };
            items.push(Item {
                rect: rect(pad + i as i32 * tab_w, y, w, tab_h),
                action: MenuAction::Tab(t),
                tab: None,
            });
        }
        y += tab_h + sz(14.0, k);
        let content_top = y;

        // ---- Aspecto
        let label_h = sz(22.0, k);
        let gap = sz(4.0, k);
        let sec_gap = sz(12.0, k);
        let look = Some(TAB_LOOK);

        sections.push(Section { y, kind: 0 });
        y += label_h;
        let n = CatSkin::ALL.len() as i32;
        let tile = (inner_w - gap * (n - 1)) / n;
        let skin_h = (16 * ic + 2 * u + sz(4.0, k)).max(tile);
        for (i, s) in CatSkin::ALL.into_iter().enumerate() {
            items.push(Item {
                rect: rect(pad + i as i32 * (tile + gap), y, tile, skin_h),
                action: MenuAction::Skin(s),
                tab: look,
            });
        }
        y += skin_h + sec_gap;

        sections.push(Section { y, kind: 1 });
        y += label_h;
        let n = EyeColor::ALL.len() as i32;
        let tile = (inner_w - gap * (n - 1)) / n;
        let eye_h = sz(30.0, k);
        for (i, e) in EyeColor::ALL.into_iter().enumerate() {
            items.push(Item {
                rect: rect(pad + i as i32 * (tile + gap), y, tile, eye_h),
                action: MenuAction::Eyes(e),
                tab: look,
            });
        }
        y += eye_h + sec_gap;

        sections.push(Section { y, kind: 2 });
        y += label_h;
        let seg_h = sz(30.0, k);
        push_segments(
            &mut items,
            BodyBuild::ALL.iter().map(|&b| MenuAction::Build(b)),
            pad,
            y,
            inner_w,
            seg_h,
            look,
        );
        y += seg_h + sec_gap;

        sections.push(Section { y, kind: 3 });
        y += label_h;
        let cols = 4;
        let tile_w = (inner_w - gap * (cols - 1)) / cols;
        let tile_h = 20 * ic + 2 * u + sz(4.0, k);
        for (i, a) in CatAccessory::ALL.into_iter().enumerate() {
            let c = i as i32 % cols;
            let r = i as i32 / cols;
            items.push(Item {
                rect: rect(
                    pad + c * (tile_w + gap),
                    y + r * (tile_h + gap),
                    tile_w,
                    tile_h,
                ),
                action: MenuAction::Accessory(a),
                tab: look,
            });
        }
        y += 2 * tile_h + gap + sec_gap;

        sections.push(Section { y, kind: 4 });
        y += label_h;
        push_segments(
            &mut items,
            PetScale::ALL.iter().map(|&s| MenuAction::Scale(s)),
            pad,
            y,
            inner_w,
            seg_h,
            look,
        );
        y += seg_h;
        let look_bottom = y;

        // ---- Cuidados
        let care = Some(TAB_CARE);
        let bleed = sz(8.0, k);
        let row_h = sz(33.0, k);
        let foot_h = sz(30.0, k);
        let mut y = content_top - sz(6.0, k);
        let groups: [&[MenuAction]; 4] = [
            &[MenuAction::Eat, MenuAction::Drink, MenuAction::Refill],
            &[
                MenuAction::Scratch,
                MenuAction::ClimbScratcher,
                MenuAction::ToggleSleep,
            ],
            &[
                MenuAction::Sound,
                MenuAction::FollowMouse,
                MenuAction::ClimbWindows,
            ],
            &[MenuAction::ResetProps, MenuAction::Exit],
        ];
        for (gi, group) in groups.iter().enumerate() {
            if gi > 0 {
                y += sz(7.0, k);
                dividers.push(y);
                y += sz(7.0, k);
            }
            let h = if gi == 3 { foot_h } else { row_h };
            for &a in group.iter() {
                items.push(Item {
                    rect: rect(pad - bleed, y, inner_w + 2 * bleed, h),
                    action: a,
                    tab: care,
                });
                y += h;
            }
        }
        let care_bottom = y;

        let panel_h = look_bottom.max(care_bottom) + pad + u;
        Self {
            k,
            u,
            ic,
            panel_w,
            panel_h,
            pad,
            header_y,
            hero,
            sections,
            dividers,
            items,
        }
    }

    fn shadow(&self) -> i32 {
        self.u * 2
    }

    fn win_w(&self) -> i32 {
        self.panel_w + self.shadow()
    }

    fn win_h(&self) -> i32 {
        self.panel_h + self.shadow()
    }
}

fn push_segments(
    items: &mut Vec<Item>,
    actions: impl Iterator<Item = MenuAction>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    tab: Option<u8>,
) {
    let actions: Vec<MenuAction> = actions.collect();
    let n = actions.len() as i32;
    let seg = w / n;
    for (i, a) in actions.into_iter().enumerate() {
        let i = i as i32;
        let sw = if i == n - 1 { w - seg * (n - 1) } else { seg };
        items.push(Item {
            rect: rect(x + i * seg, y, sw, h),
            action: a,
            tab,
        });
    }
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

fn union(a: RECT, b: RECT) -> RECT {
    RECT {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    }
}

pub struct Menu {
    pub hwnd: HWND,
    pub open: bool,
    pub pos: (i32, i32),
    pub mouse_tracked: bool,
    tab: u8,
    hover: Option<usize>,
    focus: Option<usize>,
    keyboard: bool,
    dpi: u32,
    m: Metrics,
    fonts: Fonts,
    surface: Option<Surface>,
    buf: Vec<u32>,
    sprite: Vec<u32>,
}

impl Menu {
    pub fn new(hwnd: HWND) -> Self {
        let m = Metrics::new(96);
        Self {
            hwnd,
            open: false,
            pos: (0, 0),
            mouse_tracked: false,
            tab: TAB_LOOK,
            hover: None,
            focus: None,
            keyboard: false,
            dpi: 96,
            fonts: Fonts::new(m.k),
            m,
            surface: None,
            buf: Vec::new(),
            sprite: Vec::new(),
        }
    }

    /// Coloca el panel junto al cursor, dentro del área de trabajo del monitor, y ajusta el DPI.
    pub fn place_near(&mut self, cx: i32, cy: i32) {
        let pt = POINT { x: cx, y: cy };
        let mut work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let mut dpi = 96u32;
        unsafe {
            let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            if !mon.is_null() {
                let mut info = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..std::mem::zeroed()
                };
                if GetMonitorInfoW(mon, &mut info) != 0 {
                    work = info.rcWork;
                }
                let (mut dx, mut dy) = (96u32, 96u32);
                if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) == 0 {
                    dpi = dx;
                }
            }
        }
        if dpi != self.dpi || self.surface.is_none() {
            self.dpi = dpi;
            self.m = Metrics::new(dpi);
            self.fonts = Fonts::new(self.m.k);
            self.surface = Surface::new(self.m.win_w(), self.m.win_h()).ok();
        }
        let w = self.m.win_w();
        let h = self.m.win_h();
        let mut x = cx - sz(24.0, self.m.k);
        let mut y = cy - h - sz(6.0, self.m.k);
        if y < work.top {
            y = cy + sz(6.0, self.m.k);
        }
        x = x.clamp(work.left, (work.right - w).max(work.left));
        y = y.clamp(work.top, (work.bottom - h).max(work.top));
        self.pos = (x, y);
        self.hover = None;
        self.focus = None;
        self.keyboard = false;
    }

    fn visible(&self, idx: usize) -> bool {
        self.m.items[idx].tab.map_or(true, |t| t == self.tab)
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.m.items.len()).find(|&i| {
            let r = self.m.items[i].rect;
            self.visible(i) && x >= r.left && x < r.right && y >= r.top && y < r.bottom
        })
    }

    pub fn action(&self, idx: usize) -> Option<MenuAction> {
        self.m.items.get(idx).map(|it| it.action)
    }

    pub fn set_tab(&mut self, tab: u8) {
        if self.tab != tab {
            self.tab = tab;
            if let Some(f) = self.focus {
                if !self.visible(f) {
                    self.focus = None;
                }
            }
        }
    }

    /// Devuelve true si cambió el resaltado (hay que redibujar).
    pub fn set_hover(&mut self, idx: Option<usize>) -> bool {
        let changed = self.hover != idx;
        self.hover = idx;
        if idx.is_some() {
            self.keyboard = false;
        }
        changed
    }

    pub fn hovering(&self) -> bool {
        self.hover.is_some()
    }

    pub fn move_focus(&mut self, delta: i32) {
        let vis: Vec<usize> = (0..self.m.items.len()).filter(|&i| self.visible(i)).collect();
        if vis.is_empty() {
            return;
        }
        let n = vis.len() as i32;
        let cur = self
            .focus
            .or(self.hover)
            .and_then(|f| vis.iter().position(|&i| i == f))
            .map(|p| p as i32)
            .unwrap_or(if delta > 0 { -1 } else { n });
        self.focus = Some(vis[(cur + delta).rem_euclid(n) as usize]);
        self.hover = None;
        self.keyboard = true;
    }

    pub fn focused(&self) -> Option<usize> {
        self.focus
    }

    /// Opción sobre la que está el ratón (o el foco) dentro de un tipo de sección.
    fn pointed(&self, pred: impl Fn(MenuAction) -> bool) -> Option<MenuAction> {
        let idx = if self.keyboard { self.focus } else { self.hover };
        idx.and_then(|i| self.m.items.get(i))
            .map(|it| it.action)
            .filter(|&a| pred(a))
    }

    pub fn render(&mut self, md: &MenuModel) {
        let shown_skin = match self.pointed(|a| matches!(a, MenuAction::Skin(_))) {
            Some(MenuAction::Skin(s)) => s,
            _ => md.look.skin,
        };
        let shown_eyes = match self.pointed(|a| matches!(a, MenuAction::Eyes(_))) {
            Some(MenuAction::Eyes(e)) => e,
            _ => md.look.eye_color,
        };
        let shown_acc = match self.pointed(|a| matches!(a, MenuAction::Accessory(_))) {
            Some(MenuAction::Accessory(a)) => a,
            _ => md.look.accessory,
        };
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        let m = &self.m;
        let (w, h) = (surface.width, surface.height);
        let u = m.u;
        let ic = m.ic;
        self.buf.resize((w * h) as usize, 0);
        self.buf.fill(0);
        let mut c = Canvas {
            buf: &mut self.buf,
            w,
            h,
        };

        // sombra dura desplazada + panel con esquinas escalonadas
        let panel = rect(0, 0, m.panel_w, m.panel_h);
        let sh = m.shadow();
        c.stepped(offset(panel, sh, sh), u, &[2, 1], argb(0x4D, PIZARRA));
        c.stepped(panel, u, &[2, 1], opaque(PIZARRA));
        c.stepped(inset(panel, u), u, &[1], opaque(LECHE));

        // cabecera: Milu tal cual está ahora mismo, sobre su trocito de barra
        let (anim, frame) = if md.animate {
            (md.anim, md.frame_idx)
        } else {
            (AnimKind::Idle, 0)
        };
        let fx = RenderFx {
            propeller_phase: if md.animate { md.propeller_phase } else { 0.0 },
            ..RenderFx::default()
        };
        render_cat_frame_custom(
            md.look,
            anim,
            frame,
            md.facing_right,
            fx,
            m.hero as usize,
            &mut self.sprite,
        );
        let hx = m.pad;
        let hy = m.header_y;
        let hdim = 20 * m.hero;
        c.blit_premul(&self.sprite, hdim, hdim, hx, hy);
        c.dotted_h(hx - u, hx + hdim + u, hy + hdim, u, opaque(NIEBLA));

        let hover = if self.keyboard { None } else { self.hover };
        let items = &m.items;
        let visible = |i: usize| items[i].tab.map_or(true, |t| t == self.tab);

        // pestañas (control segmentado)
        let tabs = union(items[0].rect, items[1].rect);
        c.stepped(tabs, u, &[1], opaque(ESCARCHA));
        for i in 0..2 {
            let it = items[i];
            if it.action == MenuAction::Tab(self.tab) {
                c.stepped(it.rect, u, &[1], opaque(PIZARRA));
                c.fill(inset(it.rect, u), opaque(AMBAR));
            } else if hover == Some(i) {
                c.stepped(inset(it.rect, u), u, &[1], opaque(LECHE));
            }
        }

        // segmentados de la pestaña Aspecto (fondos de grupo)
        if self.tab == TAB_LOOK {
            for pred in [
                (|a: MenuAction| matches!(a, MenuAction::Build(_))) as fn(MenuAction) -> bool,
                |a: MenuAction| matches!(a, MenuAction::Scale(_)),
            ] {
                let group: Vec<RECT> = items
                    .iter()
                    .filter(|it| pred(it.action))
                    .map(|it| it.rect)
                    .collect();
                if let (Some(&f), Some(&l)) = (group.first(), group.last()) {
                    c.stepped(union(f, l), u, &[1], opaque(ESCARCHA));
                }
            }
        }

        let mut face = Vec::new();
        for (i, it) in items.iter().enumerate() {
            if !visible(i) || matches!(it.action, MenuAction::Tab(_)) {
                continue;
            }
            let is_hover = hover == Some(i);
            let r = it.rect;
            let cy = (r.top + r.bottom) / 2;
            let cx = (r.left + r.right) / 2;
            match it.action {
                MenuAction::Skin(_) | MenuAction::Eyes(_) | MenuAction::Accessory(_) => {
                    let selected = match it.action {
                        MenuAction::Skin(s) => s == md.look.skin,
                        MenuAction::Eyes(e) => e == md.look.eye_color,
                        MenuAction::Accessory(a) => a == md.look.accessory,
                        _ => false,
                    };
                    if selected {
                        c.stepped(r, u, &[1], opaque(PIZARRA));
                        c.fill(inset(r, u), opaque(AMBAR));
                    } else if is_hover {
                        c.stepped(r, u, &[1], opaque(ESCARCHA));
                    } else {
                        c.stepped_outline(r, u, opaque(ESCARCHA));
                    }
                    match it.action {
                        MenuAction::Skin(s) => {
                            let bgra = render_tray_icon_bgra(s);
                            c.blit_bgra16(&bgra, cx - 8 * ic, cy - 8 * ic, ic);
                        }
                        MenuAction::Eyes(e) => {
                            let eye = 3 * ic;
                            let gap = 2 * ic;
                            let x0 = cx - eye - gap / 2;
                            for (j, right) in [false, true].into_iter().enumerate() {
                                let er = rect(x0 + j as i32 * (eye + gap), cy - eye, eye, 2 * eye);
                                c.fill(outset(er, ic), opaque(PIZARRA));
                                let [rr, gg, bb, _] = eye_preview_rgba(md.look.skin, e, right);
                                c.fill(
                                    er,
                                    opaque(((rr as u32) << 16) | ((gg as u32) << 8) | bb as u32),
                                );
                            }
                        }
                        MenuAction::Accessory(a) => {
                            let look = CatLook {
                                accessory: a,
                                ..md.look
                            };
                            render_cat_frame_custom(
                                look,
                                AnimKind::Idle,
                                0,
                                true,
                                fx,
                                ic as usize,
                                &mut face,
                            );
                            let d = 20 * ic;
                            c.blit_premul(&face, d, d, cx - d / 2, r.bottom - u - sz(2.0, m.k) - d);
                        }
                        _ => {}
                    }
                }
                MenuAction::Build(_) | MenuAction::Scale(_) => {
                    let selected = match it.action {
                        MenuAction::Build(b) => b == md.look.body_build,
                        MenuAction::Scale(s) => s == md.scale,
                        _ => false,
                    };
                    if selected {
                        c.stepped(r, u, &[1], opaque(PIZARRA));
                        c.fill(inset(r, u), opaque(AMBAR));
                    } else if is_hover {
                        c.stepped(inset(r, u), u, &[1], opaque(LECHE));
                    }
                }
                a => {
                    if is_hover {
                        c.stepped(r, u, &[1], opaque(ESCARCHA));
                    }
                    let muted = matches!(a, MenuAction::ResetProps | MenuAction::Exit);
                    let ink = opaque(if muted { NIEBLA } else { PIZARRA });
                    let icon: &[&str; 8] = match a {
                        MenuAction::Eat => &ICON_BOWL,
                        MenuAction::Drink => &ICON_DROP,
                        MenuAction::Refill => &ICON_REFILL,
                        MenuAction::Scratch => &ICON_POST,
                        MenuAction::ClimbScratcher => &ICON_UP,
                        MenuAction::ToggleSleep => {
                            if is_sleeping(md.behavior) {
                                &ICON_SUN
                            } else {
                                &ICON_MOON
                            }
                        }
                        MenuAction::Sound => &ICON_SOUND,
                        MenuAction::FollowMouse => &ICON_CURSOR,
                        MenuAction::ClimbWindows => &ICON_WINDOW,
                        MenuAction::ResetProps => &ICON_RESET,
                        _ => &ICON_EXIT,
                    };
                    c.glyph(icon, m.pad, cy - 4 * u, u, ink);
                    let right = m.panel_w - m.pad;
                    match a {
                        MenuAction::Eat | MenuAction::Drink => {
                            let level = if a == MenuAction::Eat {
                                md.food_level
                            } else {
                                md.water_level
                            };
                            let cell = 4 * u;
                            let gap = u;
                            let total = 3 * cell + 2 * gap;
                            for p in 0..3 {
                                let x = right - total + p * (cell + gap);
                                let pr = rect(x, cy - cell / 2, cell, cell);
                                c.fill(pr, opaque(PIZARRA));
                                let fill = if (p as u8) < level { AMBAR } else { LECHE };
                                c.fill(inset(pr, u), opaque(fill));
                            }
                        }
                        MenuAction::Sound | MenuAction::FollowMouse | MenuAction::ClimbWindows => {
                            let on = match a {
                                MenuAction::Sound => md.sound,
                                MenuAction::FollowMouse => md.follow_mouse,
                                _ => md.climb_windows,
                            };
                            let tw = 14 * u;
                            let th = 7 * u;
                            let track = rect(right - tw, cy - th / 2, tw, th);
                            c.stepped(track, u, &[1], opaque(if on { PIZARRA } else { NIEBLA }));
                            c.fill(inset(track, u), opaque(if on { AMBAR } else { ESCARCHA }));
                            let knob = 3 * u;
                            let kx = if on {
                                track.right - 2 * u - knob
                            } else {
                                track.left + 2 * u
                            };
                            c.fill(
                                rect(kx, cy - knob / 2, knob, knob),
                                opaque(if on { PIZARRA } else { NIEBLA }),
                            );
                        }
                        MenuAction::ClimbScratcher if md.on_scratcher => {
                            // ya está arriba: una marca pequeña a la derecha
                            let s = 2 * u;
                            c.fill(rect(right - 3 * s, cy - s / 2, s, s), opaque(AMBAR));
                            c.fill(rect(right - s, cy - s / 2, s, s), opaque(AMBAR));
                        }
                        _ => {}
                    }
                }
            }
        }

        // separadores punteados de la pestaña Cuidados
        if self.tab == TAB_CARE {
            for &dy in &m.dividers {
                c.dotted_h(m.pad, m.panel_w - m.pad, dy, u, opaque(ESCARCHA));
            }
        }

        // anillo de foco para teclado
        if self.keyboard {
            if let Some(f) = self.focus {
                if let Some(it) = items.get(f) {
                    c.stepped_outline(outset(it.rect, u), u, opaque(PIZARRA));
                }
            }
        }

        // ---- texto con GDI sobre el DIB
        let dc = surface.dc();
        let bits = surface.bits_mut();
        bits.copy_from_slice(&self.buf);
        let fonts = &self.fonts;
        unsafe {
            SetBkMode(dc, TRANSPARENT as _);
            let text_x = hx + hdim + sz(14.0, m.k);
            let mid = hy + hdim / 2;
            draw_text(dc, fonts.name, "Milu", text_x, mid - sz(21.0, m.k), PIZARRA);
            draw_text(dc, fonts.small, status_text(md.behavior), text_x, mid + sz(1.0, m.k), NIEBLA);

            for i in 0..2 {
                let it = items[i];
                let label = if it.action == MenuAction::Tab(TAB_LOOK) {
                    "Aspecto"
                } else {
                    "Cuidados"
                };
                let col = if it.action == MenuAction::Tab(self.tab) {
                    PIZARRA
                } else {
                    NIEBLA
                };
                draw_text_center(dc, fonts.body, label, it.rect, col);
            }

            if self.tab == TAB_LOOK {
                let right = m.panel_w - m.pad;
                for sec in &m.sections {
                    let (title, value) = match sec.kind {
                        0 => ("Pelaje", skin_name(shown_skin)),
                        1 => ("Ojos", eye_name(shown_eyes)),
                        2 => ("Complexión", ""),
                        3 => ("Gorro", accessory_name(shown_acc)),
                        _ => ("Tamaño", ""),
                    };
                    let ty = sec.y + sz(2.0, m.k);
                    draw_text(dc, fonts.small, title, m.pad, ty, NIEBLA);
                    if !value.is_empty() {
                        let s = text_size(dc, fonts.small, value);
                        draw_text(dc, fonts.small, value, right - s.cx, ty, PIZARRA);
                    }
                }
            }

            for (i, it) in items.iter().enumerate() {
                if !visible(i) {
                    continue;
                }
                let cy = (it.rect.top + it.rect.bottom) / 2;
                match it.action {
                    MenuAction::Build(b) => {
                        let col = if b == md.look.body_build { PIZARRA } else { NIEBLA };
                        draw_text_center(dc, fonts.small, build_name(b), it.rect, col);
                    }
                    MenuAction::Scale(s) => {
                        let col = if s == md.scale { PIZARRA } else { NIEBLA };
                        draw_text_center(dc, fonts.small, scale_name(s), it.rect, col);
                    }
                    a if a.is_row() => {
                        let label = match a {
                            MenuAction::Eat => "Llamar a comer",
                            MenuAction::Drink => "Llamar a beber",
                            MenuAction::Refill => "Rellenar comida y agua",
                            MenuAction::Scratch => "Ir al rascador",
                            MenuAction::ClimbScratcher => "Subirse al rascador",
                            MenuAction::ToggleSleep => {
                                if is_sleeping(md.behavior) {
                                    "Despertar a Milu"
                                } else {
                                    "Mandar a dormir"
                                }
                            }
                            MenuAction::Sound => "Ronroneos y maullidos",
                            MenuAction::FollowMouse => "Seguir al ratón",
                            MenuAction::ClimbWindows => "Subirse a las ventanas",
                            MenuAction::ResetProps => "Recolocar cama, cuencos y rascador",
                            _ => "Cerrar Milu",
                        };
                        let muted = matches!(a, MenuAction::ResetProps | MenuAction::Exit);
                        let (font, col) = if muted {
                            (fonts.small, NIEBLA)
                        } else {
                            (fonts.body, PIZARRA)
                        };
                        draw_text_vc(dc, font, label, m.pad + 8 * u + sz(12.0, m.k), cy, col);
                    }
                    _ => {}
                }
            }
            GdiFlush();
        }
        // GDI deja alfa 0 donde escribe: dentro del panel todo es opaco, el resto se restaura.
        for (dst, &src) in bits.iter_mut().zip(self.buf.iter()) {
            if src >> 24 == 0xFF {
                *dst |= 0xFF00_0000;
            } else {
                *dst = src;
            }
        }
        surface.present_current(self.hwnd, self.pos.0, self.pos.1);
    }
}

unsafe fn draw_text(dc: HDC, font: HFONT, text: &str, x: i32, y: i32, rgb: u32) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    let old = SelectObject(dc, font);
    SetTextColor(dc, colorref(rgb));
    TextOutW(dc, x, y, wide.as_ptr(), wide.len() as i32);
    SelectObject(dc, old);
}

unsafe fn text_size(dc: HDC, font: HFONT, text: &str) -> SIZE {
    let wide: Vec<u16> = text.encode_utf16().collect();
    let old = SelectObject(dc, font);
    let mut size = SIZE { cx: 0, cy: 0 };
    GetTextExtentPoint32W(dc, wide.as_ptr(), wide.len() as i32, &mut size);
    SelectObject(dc, old);
    size
}

unsafe fn draw_text_vc(dc: HDC, font: HFONT, text: &str, x: i32, cy: i32, rgb: u32) {
    let s = text_size(dc, font, text);
    draw_text(dc, font, text, x, cy - s.cy / 2, rgb);
}

unsafe fn draw_text_center(dc: HDC, font: HFONT, text: &str, r: RECT, rgb: u32) {
    let s = text_size(dc, font, text);
    let x = (r.left + r.right - s.cx) / 2;
    let y = (r.top + r.bottom - s.cy) / 2;
    draw_text(dc, font, text, x, y, rgb);
}

fn colorref(rgb: u32) -> u32 {
    let r = (rgb >> 16) & 0xFF;
    let g = (rgb >> 8) & 0xFF;
    let b = rgb & 0xFF;
    (b << 16) | (g << 8) | r
}

fn opaque(rgb: u32) -> u32 {
    0xFF00_0000 | rgb
}

fn argb(a: u32, rgb: u32) -> u32 {
    let ch = |s: u32| (((rgb >> s) & 0xFF) * a + 127) / 255;
    (a << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn inset(r: RECT, d: i32) -> RECT {
    RECT {
        left: r.left + d,
        top: r.top + d,
        right: r.right - d,
        bottom: r.bottom - d,
    }
}

fn outset(r: RECT, d: i32) -> RECT {
    inset(r, -d)
}

fn offset(r: RECT, dx: i32, dy: i32) -> RECT {
    RECT {
        left: r.left + dx,
        top: r.top + dy,
        right: r.right + dx,
        bottom: r.bottom + dy,
    }
}

/// Lienzo BGRA premultiplicado con primitivas "pixel-art".
struct Canvas<'a> {
    buf: &'a mut Vec<u32>,
    w: i32,
    h: i32,
}

impl Canvas<'_> {
    fn set(&mut self, x: i32, y: i32, px: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let idx = (y * self.w + x) as usize;
            let a = px >> 24;
            if a == 0xFF {
                self.buf[idx] = px;
            } else if a > 0 {
                let dst = self.buf[idx];
                let inv = 255 - a;
                let mix = |s: u32| {
                    let sc = (px >> s) & 0xFF;
                    let dc = (dst >> s) & 0xFF;
                    (sc + (dc * inv + 127) / 255).min(255)
                };
                self.buf[idx] = (mix(24) << 24) | (mix(16) << 16) | (mix(8) << 8) | mix(0);
            }
        }
    }

    fn fill(&mut self, r: RECT, px: u32) {
        for y in r.top.max(0)..r.bottom.min(self.h) {
            for x in r.left.max(0)..r.right.min(self.w) {
                self.set(x, y, px);
            }
        }
    }

    /// Rectángulo con esquinas escalonadas: `cuts[i]` celdas recortadas en la fila i desde cada esquina.
    fn stepped(&mut self, r: RECT, cell: i32, cuts: &[i32], px: u32) {
        for y in r.top..r.bottom {
            let from_top = (y - r.top) / cell;
            let from_bot = (r.bottom - 1 - y) / cell;
            let row = from_top.min(from_bot) as usize;
            let cut = cuts.get(row).copied().unwrap_or(0) * cell;
            for x in (r.left + cut)..(r.right - cut) {
                self.set(x, y, px);
            }
        }
    }

    /// Solo el borde (1 celda) con esquinas recortadas una celda.
    fn stepped_outline(&mut self, r: RECT, cell: i32, px: u32) {
        let w = r.right - r.left;
        let h = r.bottom - r.top;
        self.fill(rect(r.left + cell, r.top, w - 2 * cell, cell), px);
        self.fill(rect(r.left + cell, r.bottom - cell, w - 2 * cell, cell), px);
        self.fill(rect(r.left, r.top + cell, cell, h - 2 * cell), px);
        self.fill(rect(r.right - cell, r.top + cell, cell, h - 2 * cell), px);
    }

    fn dotted_h(&mut self, x0: i32, x1: i32, y: i32, cell: i32, px: u32) {
        let mut x = x0;
        let mut on = true;
        while x < x1 {
            if on {
                self.fill(rect(x, y, cell.min(x1 - x), cell), px);
            }
            on = !on;
            x += cell;
        }
    }

    fn glyph(&mut self, g: &[&str; 8], x: i32, y: i32, cell: i32, px: u32) {
        for (gy, row) in g.iter().enumerate() {
            for (gx, ch) in row.bytes().enumerate() {
                if ch == b'#' {
                    self.fill(rect(x + gx as i32 * cell, y + gy as i32 * cell, cell, cell), px);
                }
            }
        }
    }

    fn blit_premul(&mut self, src: &[u32], sw: i32, sh: i32, x: i32, y: i32) {
        for yy in 0..sh {
            for xx in 0..sw {
                let px = src[(yy * sw + xx) as usize];
                if px >> 24 != 0 {
                    self.set(x + xx, y + yy, px);
                }
            }
        }
    }

    /// Icono 16x16 BGRA sin premultiplicar (alfa 0/255) escalado a `cell`.
    fn blit_bgra16(&mut self, bgra: &[u8], x: i32, y: i32, cell: i32) {
        for gy in 0..16 {
            for gx in 0..16 {
                let i = ((gy * 16 + gx) * 4) as usize;
                if bgra[i + 3] == 0 {
                    continue;
                }
                let px = 0xFF00_0000
                    | ((bgra[i + 2] as u32) << 16)
                    | ((bgra[i + 1] as u32) << 8)
                    | bgra[i] as u32;
                self.fill(rect(x + gx * cell, y + gy * cell, cell, cell), px);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_scales_with_dpi_and_items_do_not_overlap() {
        for dpi in [96, 120, 144, 192] {
            let m = Metrics::new(dpi);
            assert_eq!(m.items.len(), 2 + 7 + 5 + 4 + 8 + 3 + 11);
            for (i, a) in m.items.iter().enumerate() {
                assert!(
                    a.rect.left >= 0
                        && a.rect.right <= m.panel_w
                        && a.rect.bottom <= m.panel_h,
                    "item {i} fuera del panel a {dpi} dpi"
                );
                for b in m.items.iter().skip(i + 1) {
                    let same_tab = a.tab.is_none() || b.tab.is_none() || a.tab == b.tab;
                    let overlap = a.rect.left < b.rect.right
                        && b.rect.left < a.rect.right
                        && a.rect.top < b.rect.bottom
                        && b.rect.top < a.rect.bottom;
                    assert!(!(same_tab && overlap), "items solapados a {dpi} dpi");
                }
            }
        }
        assert!(Metrics::new(192).panel_w > Metrics::new(96).panel_w);
    }

    #[test]
    fn skin_and_hat_tiles_fit_their_icons() {
        for dpi in [96, 120, 144, 192] {
            let m = Metrics::new(dpi);
            for it in &m.items {
                let w = it.rect.right - it.rect.left;
                let h = it.rect.bottom - it.rect.top;
                match it.action {
                    MenuAction::Skin(_) => assert!(w >= 16 * m.ic + 2 * m.u && h >= 16 * m.ic),
                    MenuAction::Accessory(_) => assert!(w >= 20 * m.ic && h >= 20 * m.ic),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn stepped_corners_are_transparent() {
        let mut buf = vec![0u32; 20 * 20];
        let mut c = Canvas {
            buf: &mut buf,
            w: 20,
            h: 20,
        };
        c.stepped(rect(0, 0, 20, 20), 2, &[2, 1], opaque(PIZARRA));
        assert_eq!(buf[0], 0);
        assert_eq!(buf[2 * 20 + 1], 0);
        assert_eq!(buf[10 * 20], opaque(PIZARRA));
    }

    /// Vuelca el panel (ambas pestañas) a un fichero BGRA crudo para revisarlo sin abrir la app:
    /// `MENU_DUMP=ruta cargo test dump_panel -- --ignored`
    #[test]
    #[ignore]
    fn dump_panel() {
        let Ok(path) = std::env::var("MENU_DUMP") else { return };
        let mut menu = Menu::new(std::ptr::null_mut());
        menu.place_near(400, 1000);
        let model = MenuModel {
            look: CatLook {
                skin: CatSkin::Orange,
                eye_color: EyeColor::Green,
                body_build: BodyBuild::Normal,
                accessory: CatAccessory::PropellerHat,
            },
            scale: PetScale::Normal,
            sound: true,
            follow_mouse: false,
            climb_windows: true,
            behavior: BehaviorState::Sitting,
            food_level: 2,
            water_level: 1,
            on_scratcher: false,
            anim: AnimKind::Idle,
            frame_idx: 0,
            facing_right: true,
            propeller_phase: 0.2,
            animate: true,
        };
        let mut out = Vec::new();
        for tab in [TAB_LOOK, TAB_CARE] {
            menu.set_tab(tab);
            menu.hover = if tab == TAB_LOOK { Some(12) } else { Some(28) };
            menu.render(&model);
            let sfc = menu.surface.as_mut().unwrap();
            out.extend_from_slice(&(sfc.width as u32).to_le_bytes());
            out.extend_from_slice(&(sfc.height as u32).to_le_bytes());
            for px in sfc.bits_mut().iter() {
                out.extend_from_slice(&px.to_le_bytes());
            }
        }
        std::fs::write(path, out).unwrap();
    }
}
