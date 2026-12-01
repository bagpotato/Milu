use std::time::{SystemTime, UNIX_EPOCH};

use crate::sound::SoundEffect;
use crate::sprites::{AnimKind, RenderFx};
use crate::taskbar::{TaskbarBounds, WindowLedge};

const GRAVITY_PX_S2: f32 = 980.0;
const WALK_SPEED_PX_S: f32 = 54.0;
const PURPOSE_WALK_SPEED_PX_S: f32 = 78.0;
const WALK_ACCEL_PX_S2: f32 = 380.0;
const JUMP_VELOCITY_PX_S: f32 = -185.0;
const HEART_DURATION_S: f32 = 1.5;

/// Altura de caída vertical mínima (o velocidad de impacto) a partir de la cual Milu se marea.
const HIGH_FALL_DISTANCE_PX: f32 = 240.0;
const HIGH_FALL_VY_PX_S: f32 = 470.0;

/// Umbral de molestia acumulada (clics repetidos rápidos o sacudidas bruscas) para enojarse.
const ANGRY_ANNOYANCE_THRESHOLD: f32 = 4.5;

/// Identificador especial de plataforma (`WindowLedge`) para la parte superior del rascador.
pub const SCRATCHER_LEDGE_ID: usize = usize::MAX - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BehaviorState {
    Walking,
    Sitting,
    Grooming,
    GoingToBed,
    GoingToBowls,
    GoingToWater,
    GoingToScratcher,
    GoingToJump,
    Eating,
    Drinking,
    Begging { for_water: bool },
    Scratching,
    Sleeping,
    Dizzy,
    Angry,
    Flying,
    Dragging,
    Falling,
    Jumping,
    Leaping,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingGoal {
    Bed,
    Bowls,
    Water,
    Scratch,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct JumpPlan {
    target_hwnd: usize,
    launch_x: f32,
    land_x: f32,
    land_y: f32,
}

/// Posición y tamaño de la cama, los cuencos y el rascador sobre la barra de tareas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StationLayout {
    pub bed_x: i32,
    pub bowls_x: i32,
    pub scratcher_x: i32,
    pub prop_w: i32,
    pub scratcher_w: i32,
    pub scale: i32,
}

impl StationLayout {
    pub fn bed_sleep_x(&self, pet_size: i32, bounds: TaskbarBounds) -> f32 {
        (self.bed_x + (self.prop_w - pet_size) / 2)
            .clamp(bounds.min_x, bounds.max_x) as f32
    }

    /// El gato dormido apoya sobre el cojín (3 píxeles lógicos por encima de la base de la cama),
    /// así el borde delantero de la cama sigue visible debajo.
    pub fn bed_sleep_y(&self, bounds: TaskbarBounds) -> f32 {
        (bounds.ground_y - 3 * self.scale).max(0) as f32
    }

    pub fn bowls_eat_spot(&self, _pet_size: i32, bounds: TaskbarBounds) -> (f32, bool) {
        let left_x = self.bowls_x - 12 * self.scale;
        if left_x >= bounds.min_x {
            (left_x.min(bounds.max_x) as f32, true)
        } else {
            let right_x = (self.bowls_x + 3 * self.scale).clamp(bounds.min_x, bounds.max_x);
            (right_x as f32, false)
        }
    }

    pub fn bowls_drink_spot(&self, _pet_size: i32, bounds: TaskbarBounds) -> (f32, bool) {
        let left_x = self.bowls_x - 2 * self.scale;
        if left_x >= bounds.min_x && left_x <= bounds.max_x {
            (left_x as f32, true)
        } else {
            let right_x = (self.bowls_x + 12 * self.scale).clamp(bounds.min_x, bounds.max_x);
            (right_x as f32, false)
        }
    }

    pub fn scratcher_spot(&self, _pet_size: i32, bounds: TaskbarBounds) -> (f32, bool) {
        let left_x = self.scratcher_x - 10 * self.scale;
        if left_x >= bounds.min_x {
            (left_x.min(bounds.max_x) as f32, true)
        } else {
            let right_x = (self.scratcher_x + 10 * self.scale).clamp(bounds.min_x, bounds.max_x);
            (right_x as f32, false)
        }
    }

    /// Hitbox superior de la plataforma del rascador para que Milu pueda subirse o ser colocado arriba.
    pub fn scratcher_top_ledge(&self, pet_size: i32, bounds: TaskbarBounds) -> WindowLedge {
        // El rascador mide 24px base de alto y se apoya en `bounds.ground_y + pet_size` (igual que el gato).
        // Su plataforma superior acolchada está a 21px de altura desde el suelo de la barra de tareas,
        // por lo que la superficie de apoyo es `(bounds.ground_y + pet_size) - 21 * self.scale`,
        // y la coordenada `y` de la ventana del gato (`ground_y`) es `top_y - pet_size = bounds.ground_y - 21 * self.scale`.
        let ground_y = (bounds.ground_y - 21 * self.scale).max(0);
        let top_y = ground_y + pet_size;
        let pad = 2 * self.scale;
        let left = self.scratcher_x - pad;
        let right = (self.scratcher_x + self.scratcher_w + pad).max(left + pet_size);
        WindowLedge {
            hwnd_id: SCRATCHER_LEDGE_ID,
            left,
            right,
            top_y,
            ground_y,
        }
    }
}

#[derive(Debug, Clone)]
pub struct XorShift64(u64);

impl XorShift64 {
    pub fn from_clock() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self(nanos | 1)
    }

    #[cfg(test)]
    pub fn with_seed(seed: u64) -> Self {
        Self(seed | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }

    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + self.next_f32() * (max - min)
    }
}

#[derive(Debug, Clone)]
pub struct PetState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    walk_speed_cur: f32,
    pub facing_right: bool,
    pub behavior: BehaviorState,
    pub state_timer: f32,
    pub anim_timer: f32,
    pub frame_idx: usize,
    pub heart_timer: f32,
    pub squash: f32,
    pub drag_sway: f32,
    pub sleep_phase: f32,
    pub effect_phase: f32,
    pub propeller_phase: f32,
    pub food_level: u8,
    pub water_level: u8,
    pub bowls_dirty: bool,
    pub annoyance: f32,
    pub fall_start_y: f32,
    pub wall_hit_dizzy: bool,
    pub has_propeller_hat: bool,
    fly_phase: f32,
    fly_target_x: f32,
    fly_target_y: f32,
    beg_meow_timer: f32,
    sleep_purr_timer: f32,
    pub pending_sound: Option<SoundEffect>,
    pub current_ledge: Option<usize>,
    ignore_ledge_id: Option<usize>,
    pending_goal: Option<PendingGoal>,
    jump_plan: Option<JumpPlan>,
    pub rng: XorShift64,
}

impl PetState {
    pub fn new(bounds: TaskbarBounds, _pet_size: i32) -> Self {
        let mut rng = XorShift64::from_clock();
        let center_x = ((bounds.min_x + bounds.max_x) / 2) as f32;
        let offset = rng.range_f32(-80.0, 80.0);
        let start_x = (center_x + offset).clamp(bounds.min_x as f32, bounds.max_x as f32);
        let gy = bounds.ground_y as f32;
        Self {
            x: start_x,
            y: gy,
            vx: 0.0,
            vy: 0.0,
            walk_speed_cur: 0.0,
            facing_right: rng.next_u64() % 2 == 0,
            behavior: BehaviorState::Walking,
            state_timer: rng.range_f32(4.0, 8.0),
            anim_timer: 0.0,
            frame_idx: 0,
            heart_timer: 0.0,
            squash: 0.0,
            drag_sway: 0.0,
            sleep_phase: 0.0,
            effect_phase: 0.0,
            propeller_phase: 0.0,
            food_level: 3,
            water_level: 3,
            bowls_dirty: false,
            annoyance: 0.0,
            fall_start_y: gy,
            wall_hit_dizzy: false,
            has_propeller_hat: false,
            fly_phase: 0.0,
            fly_target_x: start_x,
            fly_target_y: (gy - 180.0).max(40.0),
            beg_meow_timer: 0.0,
            sleep_purr_timer: 0.0,
            pending_sound: None,
            current_ledge: None,
            ignore_ledge_id: None,
            pending_goal: None,
            jump_plan: None,
            rng,
        }
    }

    pub fn take_pending_sound(&mut self) -> Option<SoundEffect> {
        self.pending_sound.take()
    }

    pub fn anim_kind(&self) -> AnimKind {
        match self.behavior {
            BehaviorState::Walking
            | BehaviorState::GoingToBed
            | BehaviorState::GoingToBowls
            | BehaviorState::GoingToWater
            | BehaviorState::GoingToScratcher
            | BehaviorState::GoingToJump => AnimKind::Walk,
            BehaviorState::Sitting => AnimKind::Idle,
            BehaviorState::Grooming => AnimKind::Groom,
            BehaviorState::Eating => AnimKind::Eat,
            BehaviorState::Drinking => AnimKind::Drink,
            BehaviorState::Begging { .. } => AnimKind::Beg,
            BehaviorState::Scratching => AnimKind::Scratch,
            BehaviorState::Sleeping => AnimKind::Sleep,
            BehaviorState::Dizzy => AnimKind::Dizzy,
            BehaviorState::Angry => AnimKind::Angry,
            BehaviorState::Flying => AnimKind::Drag,
            BehaviorState::Dragging => AnimKind::Drag,
            BehaviorState::Falling | BehaviorState::Jumping | BehaviorState::Leaping => {
                AnimKind::Fall
            }
        }
    }

    /// Easter Egg del Gorro Cóptero: despega suavemente y vuela por la pantalla.
    pub fn start_flying(&mut self, bounds: TaskbarBounds, pet_size: i32) {
        self.has_propeller_hat = true;
        self.current_ledge = None;
        self.ignore_ledge_id = None;
        self.pending_goal = None;
        self.jump_plan = None;
        self.walk_speed_cur = 0.0;
        self.behavior = BehaviorState::Flying;
        self.state_timer = self.rng.range_f32(10.0, 16.0);
        self.frame_idx = 0;
        self.anim_timer = 0.0;
        self.pick_next_fly_target(bounds, pet_size);
    }

    pub fn set_propeller_hat(&mut self, enabled: bool, bounds: TaskbarBounds, pet_size: i32) {
        let was_enabled = self.has_propeller_hat;
        self.has_propeller_hat = enabled;
        if enabled && !was_enabled && self.behavior != BehaviorState::Dragging {
            self.start_flying(bounds, pet_size);
        } else if !enabled && self.behavior == BehaviorState::Flying {
            // Al quitarle el Gorro Cóptero en pleno vuelo, cae suavemente sin marearse
            self.fall_start_y = self.y;
            self.vy = 10.0;
            self.vx = 0.0;
            self.behavior = BehaviorState::Falling;
        }
    }

    fn pick_next_fly_target(&mut self, bounds: TaskbarBounds, pet_size: i32) {
        let margin_x = (pet_size as f32).max(40.0);
        let max_x = ((bounds.screen_w - pet_size) as f32 - margin_x).max(margin_x + 20.0);
        let min_y = 60.0f32.min((bounds.ground_y / 2).max(20) as f32);
        let max_y = ((bounds.ground_y - pet_size) as f32).max(min_y + 40.0);
        self.fly_target_x = self.rng.range_f32(margin_x, max_x);
        self.fly_target_y = self.rng.range_f32(min_y, max_y);
    }

    #[cfg(test)]
    pub fn show_heart(&self) -> bool {
        self.heart_timer > 0.0
    }

    pub fn render_fx(&self, scale: i32) -> RenderFx {
        RenderFx {
            squash: self.squash,
            drag_sway_px: self.drag_sway * (scale as f32 * 0.45),
            heart_progress: if self.heart_timer > 0.0 {
                Some((1.0 - self.heart_timer / HEART_DURATION_S).clamp(0.0, 1.0))
            } else {
                None
            },
            sleep_phase: if self.behavior == BehaviorState::Sleeping {
                Some(self.sleep_phase)
            } else {
                None
            },
            airborne_vy: if matches!(
                self.behavior,
                BehaviorState::Falling | BehaviorState::Jumping | BehaviorState::Leaping
            ) {
                Some(self.vy)
            } else {
                None
            },
            beg_for_water: match self.behavior {
                BehaviorState::Begging { for_water } => Some(for_water),
                _ => None,
            },
            dizzy_phase: if self.behavior == BehaviorState::Dizzy {
                Some(self.effect_phase)
            } else {
                None
            },
            angry_phase: if self.behavior == BehaviorState::Angry {
                Some(self.effect_phase)
            } else {
                None
            },
            propeller_phase: self.propeller_phase,
        }
    }

    pub fn int_pos(&self) -> (i32, i32) {
        (self.x.round() as i32, self.y.round() as i32)
    }

    pub fn start_drag(&mut self) {
        self.behavior = BehaviorState::Dragging;
        self.vx = 0.0;
        self.vy = 0.0;
        self.walk_speed_cur = 0.0;
        self.squash = 0.06;
        self.drag_sway = 0.0;
        self.wall_hit_dizzy = false;
        self.current_ledge = None;
        self.ignore_ledge_id = None;
        self.pending_goal = None;
        self.jump_plan = None;
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    pub fn drag_to(&mut self, x: i32, y: i32, bounds: TaskbarBounds, pet_size: i32) {
        let max_x = (bounds.screen_w - pet_size).max(0) as f32;
        let max_y = (bounds.screen_h - pet_size).max(0) as f32;
        let target_x = x as f32;
        let nx = target_x.clamp(0.0, max_x);
        let raw_dx = target_x - self.x;
        let delta_x = (nx - self.x).clamp(-10.0, 10.0);

        // Si el gato choca contra la pared izquierda o derecha de la pantalla mientras lo arrastran, se marea
        let hit_left_wall = nx <= 2.0 && (raw_dx < -5.0 || target_x <= 0.0);
        let hit_right_wall = nx >= max_x - 2.0 && (raw_dx > 5.0 || target_x >= max_x);
        if hit_left_wall || hit_right_wall {
            self.wall_hit_dizzy = true;
            self.squash = 0.16;
        }

        // Si el usuario sacude al gato bruscamente de lado a lado en el centro mientras lo arrastra, acumula molestia
        if raw_dx.abs() > 18.0 && (raw_dx.signum() != self.drag_sway.signum()) {
            self.annoyance = (self.annoyance + 0.55).min(8.0);
        }

        self.drag_sway = (self.drag_sway * 0.65 + delta_x * 0.55).clamp(-6.0, 6.0);
        self.x = nx;
        self.y = (y as f32).clamp(-((pet_size / 4) as f32), max_y);
    }

    pub fn end_drag(&mut self, bounds: TaskbarBounds, ledges: &[WindowLedge], pet_size: i32) {
        self.drag_sway = 0.0;
        let max_screen_x = (bounds.screen_w - pet_size).max(0) as f32;
        // También se marea si lo sueltan pegado contra la pared izquierda o derecha de la pantalla
        if self.x <= 4.0 || self.x >= max_screen_x - 4.0 {
            self.wall_hit_dizzy = true;
        }

        let center_x = self.x + (pet_size as f32) * 0.5;
        let matched = ledges
            .iter()
            .filter(|l| {
                center_x >= (l.left - 12) as f32
                    && center_x <= (l.right + 12) as f32
                    && (self.y - l.ground_y as f32) >= -24.0
                    && (self.y - l.ground_y as f32) <= 36.0
            })
            .min_by(|a, b| {
                let da = (self.y - a.ground_y as f32).abs();
                let db = (self.y - b.ground_y as f32).abs();
                da.total_cmp(&db)
            })
            .copied();

        if let Some(ledge) = matched {
            self.fall_start_y = self.y;
            self.land_on_ledge(ledge, pet_size);
            return;
        }

        self.current_ledge = None;
        self.ignore_ledge_id = None;
        self.x = self.x.clamp(bounds.min_x as f32, bounds.max_x as f32);
        if self.y >= bounds.ground_y as f32 {
            self.y = bounds.ground_y as f32;
            self.vx = 0.0;
            self.vy = 0.0;
            self.squash = -0.18;
            if self.wall_hit_dizzy {
                self.wall_hit_dizzy = false;
                self.enter_dizzy();
            } else if self.annoyance >= ANGRY_ANNOYANCE_THRESHOLD {
                self.enter_angry();
            } else {
                self.enter_idle();
            }
        } else if self.has_propeller_hat && !self.wall_hit_dizzy {
            // Si lleva el Gorro Cóptero y lo sueltas en el aire (sin haber chocado contra la pared), empieza a volar suavemente
            self.start_flying(bounds, pet_size);
        } else {
            self.fall_start_y = self.y;
            self.behavior = BehaviorState::Falling;
            self.vx = 0.0;
            self.vy = 20.0;
            self.frame_idx = 0;
        }
    }

    pub fn pet_click(&mut self, bounds: TaskbarBounds) {
        self.annoyance = (self.annoyance + 1.15).min(8.0);
        if self.annoyance >= ANGRY_ANNOYANCE_THRESHOLD {
            if self.behavior == BehaviorState::Sleeping {
                self.y = bounds.ground_y as f32;
            }
            self.enter_angry();
            return;
        }

        self.heart_timer = HEART_DURATION_S;
        self.pending_sound = Some(SoundEffect::Purr);
        self.pending_goal = None;
        self.jump_plan = None;
        self.walk_speed_cur = 0.0;
        if self.behavior == BehaviorState::Sleeping {
            self.y = bounds.ground_y as f32;
            self.vy = JUMP_VELOCITY_PX_S;
            self.squash = 0.16;
            self.fall_start_y = self.y;
            self.behavior = BehaviorState::Jumping;
            self.frame_idx = 0;
            self.anim_timer = 0.0;
        } else if !matches!(
            self.behavior,
            BehaviorState::Dragging | BehaviorState::Falling | BehaviorState::Leaping
        ) {
            self.vy = JUMP_VELOCITY_PX_S;
            self.squash = 0.16;
            self.fall_start_y = self.y;
            self.behavior = BehaviorState::Jumping;
            self.frame_idx = 0;
            self.anim_timer = 0.0;
        }
    }

    pub fn refill_bowls(&mut self, bounds: TaskbarBounds) {
        self.food_level = 3;
        self.water_level = 3;
        self.bowls_dirty = true;
        self.pending_sound = Some(SoundEffect::Chirp);
        match self.behavior {
            BehaviorState::Begging { for_water: false } => {
                self.y = bounds.ground_y as f32;
                self.behavior = BehaviorState::Eating;
                self.state_timer = self.rng.range_f32(4.5, 6.5);
                self.frame_idx = 0;
                self.anim_timer = 0.0;
            }
            BehaviorState::Begging { for_water: true } => {
                self.y = bounds.ground_y as f32;
                self.behavior = BehaviorState::Drinking;
                self.state_timer = self.rng.range_f32(4.0, 5.5);
                self.frame_idx = 0;
                self.anim_timer = 0.0;
            }
            _ => {}
        }
    }

    pub fn send_to_bed(&mut self, bounds: TaskbarBounds) {
        if self.behavior == BehaviorState::Dragging || self.behavior == BehaviorState::Sleeping {
            return;
        }
        self.jump_plan = None;
        if self.current_ledge.is_some() {
            self.pending_goal = Some(PendingGoal::Bed);
            self.hop_off_ledge();
            return;
        }
        if matches!(
            self.behavior,
            BehaviorState::Falling | BehaviorState::Jumping | BehaviorState::Leaping
        ) {
            self.pending_goal = Some(PendingGoal::Bed);
            return;
        }
        self.y = bounds.ground_y as f32;
        self.behavior = BehaviorState::GoingToBed;
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    pub fn send_to_eat(&mut self, refill: bool, bounds: TaskbarBounds) {
        if refill {
            self.food_level = 3;
            self.water_level = 3;
            self.bowls_dirty = true;
            self.pending_sound = Some(SoundEffect::Chirp);
        }
        if self.behavior == BehaviorState::Dragging || self.behavior == BehaviorState::Eating {
            return;
        }
        self.jump_plan = None;
        if self.current_ledge.is_some() {
            self.pending_goal = Some(PendingGoal::Bowls);
            self.hop_off_ledge();
            return;
        }
        if matches!(
            self.behavior,
            BehaviorState::Falling | BehaviorState::Jumping | BehaviorState::Leaping
        ) {
            self.pending_goal = Some(PendingGoal::Bowls);
            return;
        }
        self.y = bounds.ground_y as f32;
        self.behavior = BehaviorState::GoingToBowls;
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    pub fn send_to_drink(&mut self, refill: bool, bounds: TaskbarBounds) {
        if refill {
            self.water_level = 3;
            self.bowls_dirty = true;
            self.pending_sound = Some(SoundEffect::Chirp);
        }
        if self.behavior == BehaviorState::Dragging || self.behavior == BehaviorState::Drinking {
            return;
        }
        self.jump_plan = None;
        if self.current_ledge.is_some() {
            self.pending_goal = Some(PendingGoal::Water);
            self.hop_off_ledge();
            return;
        }
        if matches!(
            self.behavior,
            BehaviorState::Falling | BehaviorState::Jumping | BehaviorState::Leaping
        ) {
            self.pending_goal = Some(PendingGoal::Water);
            return;
        }
        self.y = bounds.ground_y as f32;
        self.behavior = BehaviorState::GoingToWater;
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    pub fn send_to_scratch(&mut self, bounds: TaskbarBounds) {
        if self.behavior == BehaviorState::Dragging || self.behavior == BehaviorState::Scratching {
            return;
        }
        self.jump_plan = None;
        if self.current_ledge.is_some() {
            self.pending_goal = Some(PendingGoal::Scratch);
            self.hop_off_ledge();
            return;
        }
        if matches!(
            self.behavior,
            BehaviorState::Falling | BehaviorState::Jumping | BehaviorState::Leaping
        ) {
            self.pending_goal = Some(PendingGoal::Scratch);
            return;
        }
        self.y = bounds.ground_y as f32;
        self.behavior = BehaviorState::GoingToScratcher;
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    pub fn toggle_sleep(&mut self, bounds: TaskbarBounds) {
        if matches!(
            self.behavior,
            BehaviorState::Sleeping | BehaviorState::GoingToBed
        ) {
            self.y = bounds.ground_y as f32;
            self.enter_idle();
        } else {
            self.send_to_bed(bounds);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f32,
        bounds: TaskbarBounds,
        pet_size: i32,
        stations: StationLayout,
        ledges: &[WindowLedge],
        climb_windows: bool,
        follow_mouse: bool,
        cursor_x: Option<i32>,
    ) {
        let dt = dt.clamp(0.001, 0.1);
        if self.heart_timer > 0.0 {
            self.heart_timer = (self.heart_timer - dt).max(0.0);
        }

        // Decaimiento gradual de molestia acumulada
        if self.annoyance > 0.0 && self.behavior != BehaviorState::Angry {
            self.annoyance = (self.annoyance - 0.55 * dt).max(0.0);
        }

        self.propeller_phase = (self.propeller_phase + dt * 1.4).fract();

        // Decaimiento suave de squash & stretch y balanceo a 60 FPS
        self.squash *= (1.0 - 8.0 * dt).max(0.0);
        if self.squash.abs() < 0.002 {
            self.squash = 0.0;
        }
        self.drag_sway *= (1.0 - 12.0 * dt).max(0.0);
        if self.drag_sway.abs() < 0.01 {
            self.drag_sway = 0.0;
        }

        // La parte superior del rascador siempre actúa como una plataforma válida a la que Milu puede subirse
        let scratcher_ledge = stations.scratcher_top_ledge(pet_size, bounds);

        let active_ledge = if let Some(ledge_id) = self.current_ledge {
            if ledge_id == SCRATCHER_LEDGE_ID {
                Some(scratcher_ledge)
            } else {
                match find_ledge_segment(ledges, ledge_id, self.x, pet_size) {
                    Some(seg) => Some(seg),
                    None => {
                        self.current_ledge = None;
                        self.ignore_ledge_id = None;
                        self.jump_plan = None;
                        self.vx = 0.0;
                        self.vy = 0.0;
                        if self.behavior != BehaviorState::Dragging {
                            self.fall_start_y = self.y;
                            self.behavior = BehaviorState::Falling;
                            self.frame_idx = 0;
                        }
                        None
                    }
                }
            }
        } else {
            None
        };

        let (surf_min_x, surf_max_x, surf_y) = match active_ledge {
            Some(l) => (l.left, (l.right - pet_size).max(l.left), l.ground_y),
            None => (bounds.min_x, bounds.max_x, bounds.ground_y),
        };

        if !matches!(
            self.behavior,
            BehaviorState::Dragging
                | BehaviorState::Falling
                | BehaviorState::Leaping
                | BehaviorState::Flying
        ) {
            self.x = self.x.clamp(surf_min_x as f32, surf_max_x as f32);
        }

        match self.behavior {
            BehaviorState::Dragging => {
                self.walk_speed_cur = 0.0;
                self.advance_anim(dt, 0.11);
            }
            BehaviorState::Flying => {
                // Easter Egg del Gorro Cóptero: vuelo suave por toda la pantalla
                if !self.has_propeller_hat {
                    self.fall_start_y = self.y;
                    self.vy = 10.0;
                    self.vx = 0.0;
                    self.behavior = BehaviorState::Falling;
                    return;
                }
                self.propeller_phase = (self.propeller_phase + dt * 2.4).fract();
                self.fly_phase += dt;

                if follow_mouse {
                    if let Some((cx, cy)) = crate::taskbar::current_cursor_pos() {
                        self.fly_target_x = (cx - pet_size / 2)
                            .clamp(20, (bounds.screen_w - pet_size - 20).max(20))
                            as f32;
                        self.fly_target_y = (cy - pet_size / 2)
                            .clamp(30, (bounds.ground_y - pet_size / 2).max(30))
                            as f32;
                    }
                }

                let dx = self.fly_target_x - self.x;
                let dy = self.fly_target_y - self.y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 24.0 && !follow_mouse {
                    self.pick_next_fly_target(bounds, pet_size);
                }

                let desired_vx = (dx * 1.4).clamp(-95.0, 95.0);
                let bob_vy = (self.fly_phase * 2.8).sin() * 26.0;
                let desired_vy = (dy * 1.4).clamp(-75.0, 75.0) + bob_vy;

                self.vx += (desired_vx - self.vx) * (4.0 * dt).min(1.0);
                self.vy += (desired_vy - self.vy) * (4.0 * dt).min(1.0);

                let next_x = self.x + self.vx * dt;
                self.y += self.vy * dt;

                let max_x = (bounds.screen_w - pet_size).max(0) as f32;
                let max_y = (bounds.ground_y - 8).max(20) as f32;
                if (next_x <= 0.0 && self.vx < -40.0) || (next_x >= max_x && self.vx > 40.0) {
                    self.x = next_x.clamp(0.0, max_x);
                    self.wall_hit_dizzy = true;
                    self.vy = 20.0;
                    self.vx = 0.0;
                    self.behavior = BehaviorState::Falling;
                    return;
                }
                self.x = next_x.clamp(0.0, max_x);
                self.y = self.y.clamp(20.0, max_y);

                if self.vx.abs() > 5.0 {
                    self.facing_right = self.vx > 0.0;
                }
                self.drag_sway = (self.vx * 0.035).clamp(-3.5, 3.5);
                self.advance_anim(dt, 0.12);

                self.state_timer -= dt;
                if self.state_timer <= 0.0 && !follow_mouse {
                    // A veces planea de vuelta o sigue volando si tiene el gorro cóptero
                    if self.rng.next_f32() < 0.72 {
                        self.state_timer = self.rng.range_f32(10.0, 16.0);
                        self.pick_next_fly_target(bounds, pet_size);
                    } else {
                        // Aterrizaje suave con gorro cóptero (no se marea)
                        self.fall_start_y = bounds.ground_y as f32;
                        self.vy = 20.0;
                        self.vx = 0.0;
                        self.behavior = BehaviorState::Falling;
                    }
                }
            }
            BehaviorState::Falling | BehaviorState::Jumping => {
                self.walk_speed_cur = 0.0;
                let prev_y = self.y;
                self.vy += GRAVITY_PX_S2 * dt;
                self.y += self.vy * dt;
                self.advance_anim(dt, 0.12);

                if self.vy > 0.0 {
                    if let Some(ledge) = active_ledge {
                        if self.y >= ledge.ground_y as f32 {
                            self.land_on_ledge(ledge, pet_size);
                            return;
                        }
                    } else if self.pending_goal.is_none() {
                        let center_x = self.x + (pet_size as f32) * 0.5;
                        if let Some(ledge) = ledges
                            .iter()
                            .copied()
                            .chain(std::iter::once(scratcher_ledge))
                            .find(|l| {
                                Some(l.hwnd_id) != self.ignore_ledge_id
                                    && center_x >= l.left as f32
                                    && center_x <= l.right as f32
                                    && prev_y <= (l.ground_y + 8) as f32
                                    && self.y >= l.ground_y as f32
                            })
                        {
                            self.land_on_ledge(ledge, pet_size);
                            return;
                        }
                    }
                }

                if self.y >= bounds.ground_y as f32 {
                    let fall_dist = bounds.ground_y as f32 - self.fall_start_y;
                    let impact_vy = self.vy;
                    let was_falling = self.behavior == BehaviorState::Falling;
                    self.y = bounds.ground_y as f32;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.squash = -0.22;
                    self.current_ledge = None;
                    self.ignore_ledge_id = None;

                    if self.wall_hit_dizzy
                        || (was_falling
                            && !self.has_propeller_hat
                            && (fall_dist >= HIGH_FALL_DISTANCE_PX
                                || impact_vy >= HIGH_FALL_VY_PX_S))
                    {
                        self.wall_hit_dizzy = false;
                        self.pending_goal = None;
                        self.enter_dizzy();
                        return;
                    }

                    match self.pending_goal.take() {
                        Some(PendingGoal::Bed) => {
                            self.behavior = BehaviorState::GoingToBed;
                            self.frame_idx = 0;
                            self.anim_timer = 0.0;
                        }
                        Some(PendingGoal::Bowls) => {
                            self.behavior = BehaviorState::GoingToBowls;
                            self.frame_idx = 0;
                            self.anim_timer = 0.0;
                        }
                        Some(PendingGoal::Water) => {
                            self.behavior = BehaviorState::GoingToWater;
                            self.frame_idx = 0;
                            self.anim_timer = 0.0;
                        }
                        Some(PendingGoal::Scratch) => {
                            self.behavior = BehaviorState::GoingToScratcher;
                            self.frame_idx = 0;
                            self.anim_timer = 0.0;
                        }
                        None => self.enter_idle(),
                    }
                }
            }
            BehaviorState::Leaping => {
                self.walk_speed_cur = 0.0;
                let prev_y = self.y;
                self.vy += GRAVITY_PX_S2 * dt;
                self.x += self.vx * dt;
                self.y += self.vy * dt;
                let screen_max_x = (bounds.screen_w - pet_size).max(0) as f32;
                let next_x = self.x + self.vx * dt;
                if next_x <= 0.0 || next_x >= screen_max_x {
                    self.wall_hit_dizzy = true;
                }
                self.x = next_x.clamp(0.0, screen_max_x);
                self.advance_anim(dt, 0.12);

                if self.vy > 0.0 {
                    let center_x = self.x + (pet_size as f32) * 0.5;
                    if let Some(plan) = self.jump_plan {
                        if let Some(ledge) = ledges
                            .iter()
                            .copied()
                            .chain(std::iter::once(scratcher_ledge))
                            .find(|l| {
                                l.hwnd_id == plan.target_hwnd
                                    && center_x >= (l.left - 8) as f32
                                    && center_x <= (l.right + 8) as f32
                                    && prev_y <= (l.ground_y + 12) as f32
                                    && self.y >= l.ground_y as f32
                            })
                        {
                            self.fall_start_y = ledge.ground_y as f32;
                            self.land_on_ledge(ledge, pet_size);
                            return;
                        }
                    }

                    if let Some(ledge) = ledges
                        .iter()
                        .copied()
                        .chain(std::iter::once(scratcher_ledge))
                        .find(|l| {
                            center_x >= l.left as f32
                                && center_x <= l.right as f32
                                && prev_y <= (l.ground_y + 8) as f32
                                && self.y >= l.ground_y as f32
                        })
                    {
                        self.fall_start_y = ledge.ground_y as f32;
                        self.land_on_ledge(ledge, pet_size);
                        return;
                    }

                    if self.y >= bounds.ground_y as f32 {
                        self.y = bounds.ground_y as f32;
                        self.vx = 0.0;
                        self.vy = 0.0;
                        self.squash = -0.20;
                        self.current_ledge = None;
                        self.jump_plan = None;
                        self.enter_idle();
                    }
                }
            }
            BehaviorState::GoingToJump => {
                self.y = surf_y as f32;
                let Some(mut plan) = self.jump_plan else {
                    self.enter_idle();
                    return;
                };
                let target_opt = if plan.target_hwnd == SCRATCHER_LEDGE_ID {
                    Some(scratcher_ledge)
                } else {
                    find_ledge_segment(ledges, plan.target_hwnd, self.x, pet_size)
                };
                let Some(target) = target_opt else {
                    self.jump_plan = None;
                    self.enter_idle();
                    return;
                };
                let t_max = (target.right - pet_size).max(target.left);
                plan.land_x = (self.x as i32).clamp(target.left, t_max) as f32;
                plan.land_y = target.ground_y as f32;
                plan.launch_x = plan.land_x.clamp(surf_min_x as f32, surf_max_x as f32);
                self.jump_plan = Some(plan);

                let diff = plan.launch_x - self.x;
                if diff.abs() <= 4.0 {
                    self.x = plan.launch_x;
                    self.start_leap(plan.land_x, plan.land_y, Some(plan.target_hwnd));
                } else {
                    self.facing_right = diff > 0.0;
                    self.step_toward_purpose(plan.launch_x, dt);
                    self.advance_anim(dt, 0.065);
                }
            }
            BehaviorState::GoingToBed => {
                self.y = bounds.ground_y as f32;
                let target_x = stations.bed_sleep_x(pet_size, bounds);
                let diff = target_x - self.x;
                if diff.abs() <= 3.0 {
                    self.x = target_x;
                    self.y = stations.bed_sleep_y(bounds);
                    self.walk_speed_cur = 0.0;
                    self.squash = -0.10;
                    self.sleep_phase = 0.0;
                    self.sleep_purr_timer = 0.2;
                    self.pending_sound = Some(SoundEffect::Purr);
                    self.behavior = BehaviorState::Sleeping;
                    self.state_timer = self.rng.range_f32(10.0, 18.0);
                    self.frame_idx = 0;
                    self.anim_timer = 0.0;
                } else {
                    self.facing_right = diff > 0.0;
                    self.step_toward_purpose(target_x, dt);
                    self.advance_anim(dt, 0.065);
                }
            }
            BehaviorState::GoingToBowls => {
                self.y = bounds.ground_y as f32;
                let (target_x, eat_facing_right) = stations.bowls_eat_spot(pet_size, bounds);
                let diff = target_x - self.x;
                if diff.abs() <= 3.0 {
                    self.x = target_x;
                    self.facing_right = eat_facing_right;
                    self.walk_speed_cur = 0.0;
                    if self.food_level == 0 {
                        // El cuenco de comida está vacío: Milu pide comida al usuario
                        self.enter_begging(false);
                    } else {
                        self.behavior = BehaviorState::Eating;
                        self.state_timer = self.rng.range_f32(4.5, 6.5);
                        self.frame_idx = 0;
                        self.anim_timer = 0.0;
                    }
                } else {
                    self.facing_right = diff > 0.0;
                    self.step_toward_purpose(target_x, dt);
                    self.advance_anim(dt, 0.065);
                }
            }
            BehaviorState::GoingToWater => {
                self.y = bounds.ground_y as f32;
                let (target_x, drink_facing_right) = stations.bowls_drink_spot(pet_size, bounds);
                let diff = target_x - self.x;
                if diff.abs() <= 3.0 {
                    self.x = target_x;
                    self.facing_right = drink_facing_right;
                    self.walk_speed_cur = 0.0;
                    if self.water_level == 0 {
                        // El cuenco de agua está vacío: Milu pide agua al usuario
                        self.enter_begging(true);
                    } else {
                        self.behavior = BehaviorState::Drinking;
                        self.state_timer = self.rng.range_f32(4.0, 5.5);
                        self.frame_idx = 0;
                        self.anim_timer = 0.0;
                    }
                } else {
                    self.facing_right = diff > 0.0;
                    self.step_toward_purpose(target_x, dt);
                    self.advance_anim(dt, 0.065);
                }
            }
            BehaviorState::GoingToScratcher => {
                self.y = bounds.ground_y as f32;
                let (target_x, scratch_facing_right) =
                    stations.scratcher_spot(pet_size, bounds);
                let diff = target_x - self.x;
                if diff.abs() <= 3.0 {
                    self.x = target_x;
                    self.facing_right = scratch_facing_right;
                    self.walk_speed_cur = 0.0;
                    self.squash = 0.0;
                    self.behavior = BehaviorState::Scratching;
                    self.state_timer = self.rng.range_f32(4.0, 6.5);
                    self.frame_idx = 0;
                    self.anim_timer = 0.0;
                } else {
                    self.facing_right = diff > 0.0;
                    self.step_toward_purpose(target_x, dt);
                    self.advance_anim(dt, 0.065);
                }
            }
            BehaviorState::Eating => {
                self.walk_speed_cur = 0.0;
                self.y = bounds.ground_y as f32;
                let (target_x, eat_facing_right) = stations.bowls_eat_spot(pet_size, bounds);
                self.x = target_x;
                self.facing_right = eat_facing_right;
                self.advance_anim(dt, 0.14);
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    if self.food_level > 0 {
                        self.food_level -= 1;
                        self.bowls_dirty = true;
                    }
                    self.heart_timer = HEART_DURATION_S;
                    self.pending_sound = Some(SoundEffect::Purr);
                    self.behavior = BehaviorState::Grooming;
                    self.state_timer = self.rng.range_f32(2.5, 4.0);
                    self.frame_idx = 0;
                    self.anim_timer = 0.0;
                }
            }
            BehaviorState::Drinking => {
                self.walk_speed_cur = 0.0;
                self.y = bounds.ground_y as f32;
                let (target_x, drink_facing_right) = stations.bowls_drink_spot(pet_size, bounds);
                self.x = target_x;
                self.facing_right = drink_facing_right;
                self.advance_anim(dt, 0.13);
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    if self.water_level > 0 {
                        self.water_level -= 1;
                        self.bowls_dirty = true;
                    }
                    self.heart_timer = HEART_DURATION_S;
                    self.pending_sound = Some(SoundEffect::Purr);
                    self.behavior = BehaviorState::Grooming;
                    self.state_timer = self.rng.range_f32(2.0, 3.5);
                    self.frame_idx = 0;
                    self.anim_timer = 0.0;
                }
            }
            BehaviorState::Begging { for_water } => {
                self.walk_speed_cur = 0.0;
                self.y = bounds.ground_y as f32;
                // Si alguien rellenó el cuenco mientras pedía, pasa inmediatamente a comer o beber
                if !for_water && self.food_level > 0 {
                    self.behavior = BehaviorState::Eating;
                    self.state_timer = self.rng.range_f32(4.5, 6.5);
                    self.frame_idx = 0;
                    self.anim_timer = 0.0;
                    return;
                }
                if for_water && self.water_level > 0 {
                    self.behavior = BehaviorState::Drinking;
                    self.state_timer = self.rng.range_f32(4.0, 5.5);
                    self.frame_idx = 0;
                    self.anim_timer = 0.0;
                    return;
                }
                self.advance_anim(dt, 0.16);
                self.beg_meow_timer -= dt;
                if self.beg_meow_timer <= 0.0 {
                    self.beg_meow_timer = 3.2;
                    self.pending_sound = Some(SoundEffect::MeowBeg);
                }
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.enter_idle();
                }
            }
            BehaviorState::Dizzy => {
                self.walk_speed_cur = 0.0;
                self.y = surf_y as f32;
                self.effect_phase = (self.effect_phase + dt * 1.45).fract();
                self.advance_anim(dt, 0.22);
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.enter_idle();
                }
            }
            BehaviorState::Angry => {
                self.walk_speed_cur = 0.0;
                self.y = surf_y as f32;
                self.effect_phase = (self.effect_phase + dt * 1.8).fract();
                self.advance_anim(dt, 0.18);
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.annoyance = 0.0;
                    self.enter_idle();
                }
            }
            BehaviorState::Scratching => {
                self.walk_speed_cur = 0.0;
                self.y = bounds.ground_y as f32;
                let (target_x, scratch_facing_right) =
                    stations.scratcher_spot(pet_size, bounds);
                self.x = target_x;
                self.facing_right = scratch_facing_right;
                self.advance_anim(dt, 0.075);
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.heart_timer = HEART_DURATION_S;
                    self.pending_sound = Some(SoundEffect::Purr);
                    self.enter_idle();
                }
            }
            BehaviorState::Sleeping => {
                self.walk_speed_cur = 0.0;
                self.x = stations.bed_sleep_x(pet_size, bounds);
                self.y = stations.bed_sleep_y(bounds);
                self.sleep_phase = (self.sleep_phase + dt / 2.4).fract();
                self.sleep_purr_timer += dt;
                if self.sleep_purr_timer >= 6.5 {
                    self.sleep_purr_timer = 0.0;
                    self.pending_sound = Some(SoundEffect::Purr);
                }
                self.advance_anim(dt, 0.38);
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.y = bounds.ground_y as f32;
                    self.choose_next_grounded_state(
                        bounds,
                        pet_size,
                        stations,
                        ledges,
                        climb_windows,
                        surf_min_x,
                        surf_max_x,
                        bounds.ground_y,
                    );
                }
            }
            BehaviorState::Walking => {
                self.y = surf_y as f32;

                if follow_mouse && self.current_ledge.is_none() {
                    if let Some(cx) = cursor_x {
                        let target_x = (cx - pet_size / 2)
                            .clamp(bounds.min_x, bounds.max_x) as f32;
                        let diff = target_x - self.x;
                        if diff.abs() <= 6.0 {
                            self.enter_idle();
                            self.state_timer = 0.4;
                            return;
                        }
                        self.facing_right = diff > 0.0;
                    }
                }

                self.walk_speed_cur =
                    (self.walk_speed_cur + WALK_ACCEL_PX_S2 * dt).min(WALK_SPEED_PX_S);
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                self.x += dir * self.walk_speed_cur * dt;
                if self.x <= surf_min_x as f32 {
                    self.x = surf_min_x as f32;
                    self.facing_right = true;
                    self.walk_speed_cur *= 0.35;
                } else if self.x >= surf_max_x as f32 {
                    self.x = surf_max_x as f32;
                    self.facing_right = false;
                    self.walk_speed_cur *= 0.35;
                }

                self.advance_anim(dt, 0.075);

                if !follow_mouse || self.current_ledge.is_some() {
                    self.state_timer -= dt;
                    if self.state_timer <= 0.0 {
                        self.choose_next_grounded_state(
                            bounds,
                            pet_size,
                            stations,
                            ledges,
                            climb_windows,
                            surf_min_x,
                            surf_max_x,
                            surf_y,
                        );
                    }
                }
            }
            BehaviorState::Sitting | BehaviorState::Grooming => {
                self.walk_speed_cur = 0.0;
                self.y = surf_y as f32;

                if follow_mouse && self.current_ledge.is_none() {
                    if let Some(cx) = cursor_x {
                        let target_x = (cx - pet_size / 2)
                            .clamp(bounds.min_x, bounds.max_x) as f32;
                        if (target_x - self.x).abs() > 14.0 {
                            self.facing_right = target_x > self.x;
                            self.behavior = BehaviorState::Walking;
                            self.state_timer = 3.0;
                            self.frame_idx = 0;
                            self.anim_timer = 0.0;
                            return;
                        }
                    }
                }

                let frame_dur = match self.behavior {
                    BehaviorState::Sitting => 0.24,
                    BehaviorState::Grooming => 0.15,
                    _ => 0.2,
                };
                self.advance_anim(dt, frame_dur);

                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    self.choose_next_grounded_state(
                        bounds,
                        pet_size,
                        stations,
                        ledges,
                        climb_windows,
                        surf_min_x,
                        surf_max_x,
                        surf_y,
                    );
                }
            }
        }
    }

    fn enter_begging(&mut self, for_water: bool) {
        self.walk_speed_cur = 0.0;
        self.behavior = BehaviorState::Begging { for_water };
        self.state_timer = 8.5;
        self.beg_meow_timer = 2.8;
        self.pending_sound = Some(SoundEffect::MeowBeg);
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    pub fn enter_dizzy(&mut self) {
        self.walk_speed_cur = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.squash = -0.25;
        self.effect_phase = 0.0;
        self.behavior = BehaviorState::Dizzy;
        self.state_timer = 3.4;
        self.pending_sound = Some(SoundEffect::MeowAngry);
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    pub fn enter_angry(&mut self) {
        self.walk_speed_cur = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
        self.squash = 0.14;
        self.effect_phase = 0.0;
        self.annoyance = ANGRY_ANNOYANCE_THRESHOLD;
        self.behavior = BehaviorState::Angry;
        self.state_timer = 3.6;
        self.pending_sound = Some(SoundEffect::MeowAngry);
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    fn step_toward_purpose(&mut self, target_x: f32, dt: f32) {
        self.walk_speed_cur =
            (self.walk_speed_cur + WALK_ACCEL_PX_S2 * dt).min(PURPOSE_WALK_SPEED_PX_S);
        let diff = target_x - self.x;
        let step = self.walk_speed_cur * dt;
        if diff.abs() <= step {
            self.x = target_x;
        } else {
            self.x += diff.signum() * step;
        }
    }

    fn land_on_ledge(&mut self, ledge: WindowLedge, pet_size: i32) {
        let fall_dist = ledge.ground_y as f32 - self.fall_start_y;
        let impact_vy = self.vy;
        let was_falling = self.behavior == BehaviorState::Falling;
        self.current_ledge = Some(ledge.hwnd_id);
        self.ignore_ledge_id = None;
        self.jump_plan = None;
        let max_x = (ledge.right - pet_size).max(ledge.left);
        self.x = self.x.clamp(ledge.left as f32, max_x as f32);
        self.y = ledge.ground_y as f32;
        self.vx = 0.0;
        self.vy = 0.0;
        self.squash = -0.20;
        if self.wall_hit_dizzy
            || (was_falling
                && (fall_dist >= HIGH_FALL_DISTANCE_PX || impact_vy >= HIGH_FALL_VY_PX_S))
        {
            self.wall_hit_dizzy = false;
            self.enter_dizzy();
        } else {
            self.enter_idle();
        }
    }

    fn hop_off_ledge(&mut self) {
        self.ignore_ledge_id = self.current_ledge.take();
        self.jump_plan = None;
        self.walk_speed_cur = 0.0;
        self.vx = 0.0;
        self.vy = -120.0;
        self.squash = 0.14;
        self.fall_start_y = self.y;
        self.behavior = BehaviorState::Falling;
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    fn start_leap(&mut self, target_x: f32, target_y: f32, target_hwnd: Option<usize>) {
        let peak_y = self.y.min(target_y) - 36.0;
        let up_dist = (self.y - peak_y).max(16.0);
        let down_dist = (target_y - peak_y).max(16.0);
        let vy0 = -(2.0 * GRAVITY_PX_S2 * up_dist).sqrt();
        let t_up = (-vy0) / GRAVITY_PX_S2;
        let t_down = (2.0 * down_dist / GRAVITY_PX_S2).sqrt();
        let total_t = (t_up + t_down).max(0.15);

        self.walk_speed_cur = 0.0;
        self.vx = (target_x - self.x) / total_t;
        self.vy = vy0;
        self.squash = 0.18;
        self.facing_right = self.vx >= 0.0;
        self.current_ledge = None;
        self.ignore_ledge_id = None;
        self.fall_start_y = peak_y;
        self.behavior = BehaviorState::Leaping;
        self.frame_idx = 0;
        self.anim_timer = 0.0;
        self.jump_plan = target_hwnd.map(|hwnd| JumpPlan {
            target_hwnd: hwnd,
            launch_x: self.x,
            land_x: target_x,
            land_y: target_y,
        });
    }

    pub fn try_plan_window_jump(
        &mut self,
        pet_size: i32,
        stations: StationLayout,
        ledges: &[WindowLedge],
        surf_min_x: i32,
        surf_max_x: i32,
        surf_y: i32,
    ) -> bool {
        let max_jump_up = (115.0 * stations.scale as f32) as i32;
        let mut reachable: Vec<(WindowLedge, f32, f32)> = Vec::new();
        let bounds_dummy = TaskbarBounds {
            min_x: surf_min_x,
            max_x: surf_max_x,
            ground_y: surf_y,
            screen_w: surf_max_x + pet_size,
            screen_h: surf_y + pet_size,
        };
        let scr_ledge = stations.scratcher_top_ledge(pet_size, bounds_dummy);

        for l in ledges.iter().copied().chain(std::iter::once(scr_ledge)) {
            if Some(l.hwnd_id) == self.current_ledge {
                continue;
            }
            let dy = surf_y - l.ground_y;
            if dy < 14 || dy > max_jump_up {
                continue;
            }
            let l_max_x = (l.right - pet_size).max(l.left);
            let land_x = (self.x.round() as i32).clamp(l.left, l_max_x) as f32;
            let launch_x = land_x.clamp(surf_min_x as f32, surf_max_x as f32);
            if (launch_x - land_x).abs() <= 180.0 {
                reachable.push((l, launch_x, land_x));
            }
        }

        if reachable.is_empty() {
            return false;
        }

        let pick = (self.rng.next_u64() as usize) % reachable.len();
        let (target, launch_x, land_x) = reachable[pick];
        if (self.x - launch_x).abs() <= 18.0 {
            self.start_leap(land_x, target.ground_y as f32, Some(target.hwnd_id));
        } else {
            self.jump_plan = Some(JumpPlan {
                target_hwnd: target.hwnd_id,
                launch_x,
                land_x,
                land_y: target.ground_y as f32,
            });
            self.behavior = BehaviorState::GoingToJump;
            self.frame_idx = 0;
            self.anim_timer = 0.0;
        }
        true
    }

    fn enter_idle(&mut self) {
        self.walk_speed_cur = 0.0;
        self.behavior = BehaviorState::Sitting;
        self.state_timer = self.rng.range_f32(2.0, 4.5);
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    #[allow(clippy::too_many_arguments)]
    fn choose_next_grounded_state(
        &mut self,
        bounds: TaskbarBounds,
        pet_size: i32,
        stations: StationLayout,
        ledges: &[WindowLedge],
        climb_windows: bool,
        surf_min_x: i32,
        surf_max_x: i32,
        surf_y: i32,
    ) {
        let roll = self.rng.next_f32();

        // Easter Egg: Si lleva el Gorro Cóptero, despega a volar suavemente por la pantalla muy a menudo
        if self.has_propeller_hat && roll < 0.65 {
            self.start_flying(bounds, pet_size);
            return;
        }

        if self.current_ledge.is_some() {
            if climb_windows
                && roll < 0.25
                && self.try_plan_window_jump(
                    pet_size, stations, ledges, surf_min_x, surf_max_x, surf_y,
                )
            {
                return;
            }
            if roll < 0.50 {
                self.hop_off_ledge();
                return;
            }
            match self.behavior {
                BehaviorState::Walking => {
                    if roll < 0.80 {
                        self.behavior = BehaviorState::Sitting;
                        self.state_timer = self.rng.range_f32(2.0, 4.5);
                    } else {
                        self.behavior = BehaviorState::Grooming;
                        self.state_timer = self.rng.range_f32(2.0, 3.5);
                    }
                }
                _ => self.start_walking(),
            }
            self.frame_idx = 0;
            self.anim_timer = 0.0;
            return;
        }

        if climb_windows
            && roll < 0.26
            && self.try_plan_window_jump(
                pet_size, stations, ledges, surf_min_x, surf_max_x, surf_y,
            )
        {
            return;
        }

        match self.behavior {
            BehaviorState::Walking => {
                if roll < 0.34 {
                    self.behavior = BehaviorState::Sitting;
                    self.state_timer = self.rng.range_f32(2.5, 5.0);
                } else if roll < 0.48 {
                    self.behavior = BehaviorState::Grooming;
                    self.state_timer = self.rng.range_f32(2.5, 4.0);
                } else if roll < 0.65 {
                    self.behavior = BehaviorState::GoingToScratcher;
                } else if roll < 0.77 {
                    self.behavior = BehaviorState::GoingToBowls;
                } else if roll < 0.88 {
                    self.behavior = BehaviorState::GoingToWater;
                } else {
                    self.behavior = BehaviorState::GoingToBed;
                }
            }
            BehaviorState::Sitting => {
                if roll < 0.42 {
                    self.start_walking();
                } else if roll < 0.56 {
                    self.behavior = BehaviorState::Grooming;
                    self.state_timer = self.rng.range_f32(2.5, 4.0);
                } else if roll < 0.72 {
                    self.behavior = BehaviorState::GoingToScratcher;
                } else if roll < 0.81 {
                    self.behavior = BehaviorState::GoingToBowls;
                } else if roll < 0.90 {
                    self.behavior = BehaviorState::GoingToWater;
                } else {
                    self.behavior = BehaviorState::GoingToBed;
                }
            }
            BehaviorState::Grooming | BehaviorState::Sleeping => {
                if roll < 0.75 {
                    self.start_walking();
                } else {
                    self.behavior = BehaviorState::Sitting;
                    self.state_timer = self.rng.range_f32(2.0, 4.0);
                }
            }
            _ => self.start_walking(),
        }
        self.frame_idx = 0;
        self.anim_timer = 0.0;
    }

    fn start_walking(&mut self) {
        self.behavior = BehaviorState::Walking;
        if self.rng.next_f32() < 0.35 {
            self.facing_right = !self.facing_right;
        }
        self.state_timer = self.rng.range_f32(4.0, 9.0);
    }

    fn advance_anim(&mut self, dt: f32, frame_duration: f32) {
        self.anim_timer += dt;
        while self.anim_timer >= frame_duration {
            self.anim_timer -= frame_duration;
            self.frame_idx = self.frame_idx.wrapping_add(1);
        }
    }
}

fn find_ledge_segment(
    ledges: &[WindowLedge],
    hwnd_id: usize,
    pet_x: f32,
    pet_size: i32,
) -> Option<WindowLedge> {
    ledges
        .iter()
        .filter(|l| l.hwnd_id == hwnd_id)
        .min_by(|a, b| {
            let da = distance_to_segment(**a, pet_x, pet_size);
            let db = distance_to_segment(**b, pet_x, pet_size);
            da.total_cmp(&db)
        })
        .copied()
}

fn distance_to_segment(ledge: WindowLedge, pet_x: f32, pet_size: i32) -> f32 {
    let min_x = ledge.left as f32;
    let max_x = (ledge.right - pet_size).max(ledge.left) as f32;
    if pet_x < min_x {
        min_x - pet_x
    } else if pet_x > max_x {
        pet_x - max_x
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bounds() -> TaskbarBounds {
        TaskbarBounds {
            min_x: 0,
            max_x: 1000,
            ground_y: 900,
            screen_w: 1060,
            screen_h: 1000,
        }
    }

    fn sample_stations() -> StationLayout {
        StationLayout {
            bed_x: 700,
            bowls_x: 850,
            scratcher_x: 540,
            prop_w: 72,
            scratcher_w: 60,
            scale: 3,
        }
    }

    #[test]
    fn crashing_into_left_or_right_screen_wall_makes_cat_dizzy() {
        let bounds = sample_bounds();
        let mut pet = PetState::new(bounds, 60);
        pet.start_drag();
        pet.drag_to(120, bounds.ground_y, bounds, 60);
        // Golpear contra el borde izquierdo de la pantalla
        pet.drag_to(-25, bounds.ground_y, bounds, 60);
        pet.end_drag(bounds, &[], 60);
        assert_eq!(pet.behavior, BehaviorState::Dizzy);

        // Y golpear contra el borde derecho de la pantalla
        pet.start_drag();
        pet.drag_to(800, bounds.ground_y, bounds, 60);
        pet.drag_to(bounds.screen_w + 30, bounds.ground_y, bounds, 60);
        pet.end_drag(bounds, &[], 60);
        assert_eq!(pet.behavior, BehaviorState::Dizzy);
    }

    #[test]
    fn propeller_hat_easter_egg_makes_cat_fly_smoothly() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let mut pet = PetState::new(bounds, 60);
        let start_y = pet.y;
        pet.set_propeller_hat(true, bounds, 60);
        assert_eq!(pet.behavior, BehaviorState::Flying);

        for _ in 0..90 {
            pet.tick(0.016, bounds, 60, stations, &[], false, false, None);
        }
        assert_eq!(pet.behavior, BehaviorState::Flying);
        assert!(pet.y < start_y, "Flying cat should lift off the taskbar");
    }

    #[test]
    fn walking_bounces_at_screen_edges() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let mut pet = PetState::new(bounds, 60);
        pet.rng = XorShift64::with_seed(42);
        pet.behavior = BehaviorState::Walking;
        pet.facing_right = true;
        pet.x = bounds.max_x as f32 - 2.0;
        pet.state_timer = 10.0;

        pet.tick(0.1, bounds, 60, stations, &[], false, false, None);
        assert_eq!(pet.x, bounds.max_x as f32);
        assert!(!pet.facing_right);

        pet.x = bounds.min_x as f32 + 2.0;
        pet.facing_right = false;
        pet.tick(0.1, bounds, 60, stations, &[], false, false, None);
        assert_eq!(pet.x, bounds.min_x as f32);
        assert!(pet.facing_right);
    }

    #[test]
    fn falling_after_high_drag_lands_and_becomes_dizzy() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let mut pet = PetState::new(bounds, 60);
        pet.start_drag();
        pet.drag_to(300, 100, bounds, 60);
        pet.end_drag(bounds, &[], 60);
        assert_eq!(pet.behavior, BehaviorState::Falling);

        let mut saw_dizzy = false;
        for _ in 0..100 {
            pet.tick(0.033, bounds, 60, stations, &[], false, false, None);
            if pet.behavior == BehaviorState::Dizzy {
                saw_dizzy = true;
            }
        }

        assert_eq!(pet.y, bounds.ground_y as f32);
        assert!(saw_dizzy, "High fall should trigger Dizzy state");
    }

    #[test]
    fn repeated_clicks_make_cat_angry() {
        let bounds = sample_bounds();
        let mut pet = PetState::new(bounds, 60);
        for _ in 0..4 {
            pet.pet_click(bounds);
        }
        assert_eq!(pet.behavior, BehaviorState::Angry);
        assert_eq!(pet.take_pending_sound(), Some(SoundEffect::MeowAngry));
    }

    #[test]
    fn empty_food_or_water_triggers_begging_until_refilled() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let mut pet = PetState::new(bounds, 60);
        pet.x = 780.0;
        pet.y = bounds.ground_y as f32;
        pet.food_level = 0;
        pet.send_to_eat(false, bounds);
        assert_eq!(pet.behavior, BehaviorState::GoingToBowls);

        for _ in 0..120 {
            pet.tick(0.016, bounds, 60, stations, &[], false, false, None);
            if matches!(pet.behavior, BehaviorState::Begging { .. }) {
                break;
            }
        }
        assert_eq!(pet.behavior, BehaviorState::Begging { for_water: false });

        // Rellenar cuencos hace que pase a comer
        pet.refill_bowls(bounds);
        assert_eq!(pet.food_level, 3);
        assert_eq!(pet.water_level, 3);
        assert_eq!(pet.behavior, BehaviorState::Eating);
    }

    #[test]
    fn cat_can_land_on_top_of_scratcher_hitbox() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let scr_ledge = stations.scratcher_top_ledge(60, bounds);
        let mut pet = PetState::new(bounds, 60);
        pet.start_drag();
        pet.drag_to(stations.scratcher_x, scr_ledge.ground_y + 4, bounds, 60);
        pet.end_drag(bounds, &[scr_ledge], 60);

        assert_eq!(pet.current_ledge, Some(SCRATCHER_LEDGE_ID));
        assert_eq!(pet.y, scr_ledge.ground_y as f32);
    }

    #[test]
    fn pet_click_triggers_heart_and_jump() {
        let bounds = sample_bounds();
        let mut pet = PetState::new(bounds, 60);
        pet.behavior = BehaviorState::Sleeping;
        pet.pet_click(bounds);

        assert!(pet.show_heart());
        assert_eq!(pet.behavior, BehaviorState::Jumping);
        assert!(pet.vy < 0.0);
    }

    #[test]
    fn cat_walks_to_bed_and_sleeps_on_cushion() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let mut pet = PetState::new(bounds, 60);
        pet.rng = XorShift64::with_seed(7);
        pet.x = 500.0;
        pet.y = bounds.ground_y as f32;
        pet.behavior = BehaviorState::Sitting;
        pet.send_to_bed(bounds);
        assert_eq!(pet.behavior, BehaviorState::GoingToBed);

        for _ in 0..250 {
            pet.tick(0.016, bounds, 60, stations, &[], false, false, None);
            if pet.behavior == BehaviorState::Sleeping {
                break;
            }
        }

        assert_eq!(pet.behavior, BehaviorState::Sleeping);
        assert_eq!(pet.x, stations.bed_sleep_x(60, bounds));
        assert_eq!(pet.y, stations.bed_sleep_y(bounds));
    }

    #[test]
    fn cat_walks_to_bowls_eats_reduces_food_and_grooms() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let mut pet = PetState::new(bounds, 60);
        pet.rng = XorShift64::with_seed(9);
        pet.x = 600.0;
        pet.y = bounds.ground_y as f32;
        pet.behavior = BehaviorState::Sitting;
        pet.food_level = 2;
        pet.send_to_eat(true, bounds);
        assert_eq!(pet.food_level, 3);
        assert_eq!(pet.behavior, BehaviorState::GoingToBowls);

        let mut saw_eating = false;
        for _ in 0..750 {
            pet.tick(0.016, bounds, 60, stations, &[], false, false, None);
            if pet.behavior == BehaviorState::Eating {
                saw_eating = true;
            } else if saw_eating && pet.behavior == BehaviorState::Grooming {
                break;
            }
        }

        assert!(saw_eating);
        assert_eq!(pet.behavior, BehaviorState::Grooming);
        assert_eq!(pet.food_level, 2);
        assert!(pet.show_heart());
    }

    #[test]
    fn cat_walks_to_scratcher_and_scratches() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let mut pet = PetState::new(bounds, 60);
        pet.rng = XorShift64::with_seed(15);
        pet.x = 200.0;
        pet.y = bounds.ground_y as f32;
        pet.behavior = BehaviorState::Sitting;
        pet.send_to_scratch(bounds);
        assert_eq!(pet.behavior, BehaviorState::GoingToScratcher);

        let mut saw_scratching = false;
        for _ in 0..850 {
            pet.tick(0.016, bounds, 60, stations, &[], false, false, None);
            if pet.behavior == BehaviorState::Scratching {
                saw_scratching = true;
            } else if saw_scratching && pet.behavior != BehaviorState::Scratching {
                break;
            }
        }

        assert!(saw_scratching);
        assert!(pet.show_heart());
    }

    #[test]
    fn drop_on_window_titlebar_snaps_to_ledge() {
        let bounds = sample_bounds();
        let ledges = [WindowLedge {
            hwnd_id: 77,
            left: 200,
            right: 700,
            top_y: 460,
            ground_y: 400,
        }];
        let mut pet = PetState::new(bounds, 60);
        pet.start_drag();
        pet.drag_to(350, 405, bounds, 60);
        pet.end_drag(bounds, &ledges, 60);

        assert_eq!(pet.current_ledge, Some(77));
        assert_eq!(pet.y, 400.0);
        assert_eq!(pet.behavior, BehaviorState::Sitting);
    }

    #[test]
    fn falling_from_above_lands_on_window_ledge() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let ledges = [WindowLedge {
            hwnd_id: 88,
            left: 200,
            right: 700,
            top_y: 560,
            ground_y: 500,
        }];
        let mut pet = PetState::new(bounds, 60);
        pet.start_drag();
        pet.drag_to(350, 150, bounds, 60);
        pet.end_drag(bounds, &ledges, 60);
        assert_eq!(pet.behavior, BehaviorState::Falling);

        for _ in 0..100 {
            pet.tick(0.033, bounds, 60, stations, &ledges, true, false, None);
            if pet.current_ledge.is_some() {
                break;
            }
        }

        assert_eq!(pet.current_ledge, Some(88));
        assert_eq!(pet.y, 500.0);
    }

    #[test]
    fn autonomous_jump_climbs_onto_reachable_window() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let ledges = [WindowLedge {
            hwnd_id: 99,
            left: 300,
            right: 700,
            top_y: 720,
            ground_y: 660,
        }];
        let mut pet = PetState::new(bounds, 60);
        pet.rng = XorShift64::with_seed(123);
        pet.x = 400.0;
        pet.y = bounds.ground_y as f32;
        pet.behavior = BehaviorState::Sitting;
        assert!(pet.try_plan_window_jump(60, stations, &ledges, 0, 1000, 900));

        for _ in 0..180 {
            pet.tick(0.033, bounds, 60, stations, &ledges, true, false, None);
            if pet.current_ledge.is_some() {
                break;
            }
        }

        assert!(matches!(
            pet.current_ledge,
            Some(99) | Some(SCRATCHER_LEDGE_ID)
        ));
    }

    #[test]
    fn closing_window_makes_cat_fall_to_taskbar() {
        let bounds = sample_bounds();
        let stations = sample_stations();
        let ledges = [WindowLedge {
            hwnd_id: 55,
            left: 200,
            right: 600,
            top_y: 500,
            ground_y: 440,
        }];
        let mut pet = PetState::new(bounds, 60);
        pet.start_drag();
        pet.drag_to(300, 440, bounds, 60);
        pet.end_drag(bounds, &ledges, 60);
        assert_eq!(pet.current_ledge, Some(55));

        for _ in 0..150 {
            pet.tick(0.033, bounds, 60, stations, &[], true, false, None);
        }

        assert_eq!(pet.current_ledge, None);
        assert_eq!(pet.y, bounds.ground_y as f32);
        assert_ne!(pet.behavior, BehaviorState::Falling);
    }
}
