use std::ptr::{copy_nonoverlapping, null, null_mut};
use std::time::Instant;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
    SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_DOWN, VK_ESCAPE,
    VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow,
    DispatchMessageW, FindWindowW, GetMessageW, GetWindowLongPtrW, LoadCursorW, PostMessageW,
    PostQuitMessage, RegisterClassExW, SetCursor, SetForegroundWindow, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, SystemParametersInfoW, TranslateMessage,
    UpdateLayeredWindow, CS_DBLCLKS, GWLP_USERDATA, HICON, HWND_TOPMOST, ICONINFO, IDC_ARROW,
    IDC_HAND, MSG, SPI_GETCLIENTAREAANIMATION, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE,
    SW_SHOW, SW_SHOWNOACTIVATE, ULW_ALPHA, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_CLOSE,
    WM_CONTEXTMENU, WM_DESTROY, WM_DISPLAYCHANGE, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_SETCURSOR, WM_SETTINGCHANGE,
    WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::config::{BodyBuild, CatAccessory, CatSkin, Config, EyeColor, PetScale};
use crate::menu::{Menu, MenuAction, MenuModel};
use crate::pet_state::{BehaviorState, PetState, StationLayout, SCRATCHER_LEDGE_ID};
use crate::sound::{play_sound, SoundEffect};
use crate::sprites::{
    render_bed_frame, render_bowls_frame, render_cat_frame_custom, render_scratcher_frame,
    render_tray_icon_bgra, AnimKind, CatLook, RenderFx,
};
use crate::taskbar::{
    current_cursor_pos, detect_window_ledges, query_single_window_rect, TaskbarBounds,
    WindowLedge,
};

const TIMER_TICK_ID: usize = 1;
const TIMER_TICK_MS: u32 = 16; // ~60 FPS
const WM_TRAY_ICON: u32 = WM_APP + 1;
const TRAY_UID: u32 = 1001;

const WM_MOUSELEAVE: u32 = 0x02A3;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Superficie GDI DIBSection 32-bit top-down para `UpdateLayeredWindow`.
pub struct Surface {
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u32,
    pub width: i32,
    pub height: i32,
}

impl Surface {
    pub fn new(width: i32, height: i32) -> Result<Self, String> {
        let width = width.max(1);
        let height = height.max(1);
        unsafe {
            let screen_dc = GetDC(null_mut());
            let mem_dc = CreateCompatibleDC(screen_dc);
            ReleaseDC(null_mut(), screen_dc);
            if mem_dc.is_null() {
                return Err("CreateCompatibleDC failed".into());
            }

            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };

            let mut bits_ptr: *mut core::ffi::c_void = null_mut();
            let bitmap = CreateDIBSection(
                mem_dc,
                &bmi,
                DIB_RGB_COLORS,
                &mut bits_ptr,
                null_mut(),
                0,
            );
            if bitmap.is_null() || bits_ptr.is_null() {
                DeleteDC(mem_dc);
                return Err("CreateDIBSection failed".into());
            }

            let old_obj = SelectObject(mem_dc, bitmap);
            Ok(Self {
                mem_dc,
                bitmap,
                old_obj,
                bits: bits_ptr.cast::<u32>(),
                width,
                height,
            })
        }
    }

    pub fn dc(&self) -> HDC {
        self.mem_dc
    }

    pub fn bits_mut(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize) }
    }

    pub fn present(&self, hwnd: HWND, x: i32, y: i32, pixels: &[u32]) {
        let expected = (self.width * self.height) as usize;
        if pixels.len() < expected || hwnd.is_null() {
            return;
        }
        unsafe {
            copy_nonoverlapping(pixels.as_ptr(), self.bits, expected);
        }
        self.present_current(hwnd, x, y);
    }

    /// Presenta lo que ya hay en el DIB (útil cuando se ha dibujado encima con GDI).
    pub fn present_current(&self, hwnd: HWND, x: i32, y: i32) {
        if hwnd.is_null() {
            return;
        }
        unsafe {

            let dst_pt = POINT { x, y };
            let win_size = SIZE {
                cx: self.width,
                cy: self.height,
            };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };

            UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &dst_pt,
                &win_size,
                self.mem_dc,
                &src_pt,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            if !self.mem_dc.is_null() {
                if !self.old_obj.is_null() {
                    SelectObject(self.mem_dc, self.old_obj);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                }
                DeleteDC(self.mem_dc);
            }
        }
    }
}

pub fn create_tray_hicon(skin: CatSkin) -> Result<HICON, String> {
    let bgra = render_tray_icon_bgra(skin);
    let mask_bytes = [0u8; 32];
    unsafe {
        let hbm_color = CreateBitmap(16, 16, 1, 32, bgra.as_ptr().cast());
        let hbm_mask = CreateBitmap(16, 16, 1, 1, mask_bytes.as_ptr().cast());
        if hbm_color.is_null() || hbm_mask.is_null() {
            if !hbm_color.is_null() {
                DeleteObject(hbm_color);
            }
            if !hbm_mask.is_null() {
                DeleteObject(hbm_mask);
            }
            return Err("CreateBitmap for tray icon failed".into());
        }

        let info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let icon = CreateIconIndirect(&info);
        DeleteObject(hbm_color);
        DeleteObject(hbm_mask);

        if icon.is_null() {
            return Err("CreateIconIndirect failed".into());
        }
        Ok(icon)
    }
}

struct TrayIcon {
    hwnd: HWND,
    hicon: HICON,
    added: bool,
}

impl TrayIcon {
    fn new(hwnd: HWND, skin: CatSkin) -> Self {
        let hicon = create_tray_hicon(skin).unwrap_or(null_mut());
        let mut tray = Self {
            hwnd,
            hicon,
            added: false,
        };
        tray.add_or_modify(skin, false);
        tray
    }

    fn update_skin(&mut self, skin: CatSkin) {
        if let Ok(new_icon) = create_tray_hicon(skin) {
            let old = self.hicon;
            self.hicon = new_icon;
            self.add_or_modify(skin, self.added);
            if !old.is_null() {
                unsafe {
                    DestroyIcon(old);
                }
            }
        }
    }

    fn add_or_modify(&mut self, skin: CatSkin, modify: bool) {
        let mut nid = NOTIFYICONDATAW::default();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_UID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_ICON;
        nid.hIcon = self.hicon;

        let tip = format!("Milu ({}) - Clic derecho para personalizar", skin.display_name());
        let wide_tip = to_wide(&tip);
        let copy_len = wide_tip.len().min(nid.szTip.len());
        nid.szTip[..copy_len].copy_from_slice(&wide_tip[..copy_len]);
        if copy_len == nid.szTip.len() {
            nid.szTip[nid.szTip.len() - 1] = 0;
        }

        unsafe {
            let msg = if modify { NIM_MODIFY } else { NIM_ADD };
            if Shell_NotifyIconW(msg, &nid) != 0 {
                self.added = true;
            }
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            if self.added {
                let mut nid = NOTIFYICONDATAW::default();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = self.hwnd;
                nid.uID = TRAY_UID;
                Shell_NotifyIconW(NIM_DELETE, &nid);
                self.added = false;
            }
            if !self.hicon.is_null() {
                DestroyIcon(self.hicon);
                self.hicon = null_mut();
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PropKind {
    Bed,
    Bowls,
    Scratcher,
}

struct PropDrag {
    start_cursor_x: i32,
    grab_offset_x: i32,
    moved: bool,
}

struct PropCtx {
    app_ptr: *mut AppState,
    kind: PropKind,
    drag: Option<PropDrag>,
}

struct DragSession {
    start_cursor: (i32, i32),
    grab_offset: (i32, i32),
    moved: bool,
}

struct AppState {
    hwnd: HWND,
    bed_hwnd: HWND,
    bowls_hwnd: HWND,
    scratcher_hwnd: HWND,
    config: Config,
    bounds: TaskbarBounds,
    pet: PetState,
    surface: Surface,
    bed_surface: Surface,
    bowls_surface: Surface,
    scratcher_surface: Surface,
    pixel_buf: Vec<u32>,
    prop_buf: Vec<u32>,
    stations: StationLayout,
    ledges: Vec<WindowLedge>,
    tracked_ledge_rect: Option<(usize, RECT)>,
    tray: TrayIcon,
    last_tick: Instant,
    bounds_refresh_counter: u32,
    ledges_refresh_counter: u32,
    scratcher_wiggle_timer: f32,
    scratcher_anim_timer: f32,
    scratcher_frame_idx: usize,
    scratcher_was_active: bool,
    drag: Option<DragSession>,
    menu: Menu,
    menu_tick: u32,
}

fn default_station_positions(
    bounds: TaskbarBounds,
    prop_w: i32,
    scratcher_w: i32,
) -> (i32, i32, i32) {
    let max_prop_x = (bounds.screen_w - prop_w).max(bounds.min_x);
    let max_scr_x = (bounds.screen_w - scratcher_w).max(bounds.min_x);
    let bowls_x = (bounds.max_x - prop_w - 8).clamp(bounds.min_x, max_prop_x);
    let bed_x = (bowls_x - prop_w - 24).clamp(bounds.min_x, max_prop_x);
    let scratcher_x = (bed_x - scratcher_w - 20).clamp(bounds.min_x, max_scr_x);
    (bed_x, bowls_x, scratcher_x)
}

fn resolve_stations(config: &Config, bounds: TaskbarBounds) -> StationLayout {
    let (prop_w, _) = config.scale.prop_size();
    let (scratcher_w, _) = config.scale.scratcher_size();
    let max_prop_x = (bounds.screen_w - prop_w).max(bounds.min_x);
    let max_scr_x = (bounds.screen_w - scratcher_w).max(bounds.min_x);
    let (def_bed, def_bowls, def_scratcher) =
        default_station_positions(bounds, prop_w, scratcher_w);
    let bed_x = config.bed_x.unwrap_or(def_bed).clamp(bounds.min_x, max_prop_x);
    let bowls_x = config
        .bowls_x
        .unwrap_or(def_bowls)
        .clamp(bounds.min_x, max_prop_x);
    let scratcher_x = config
        .scratcher_x
        .unwrap_or(def_scratcher)
        .clamp(bounds.min_x, max_scr_x);
    StationLayout {
        bed_x,
        bowls_x,
        scratcher_x,
        prop_w,
        scratcher_w,
        scale: config.scale.factor(),
    }
}

impl AppState {
    fn current_look(&self) -> CatLook {
        CatLook {
            skin: self.config.skin,
            eye_color: self.config.eye_color,
            body_build: self.config.body_build,
            accessory: self.config.accessory,
        }
    }

    fn flush_pending_sound(&mut self) {
        if let Some(effect) = self.pet.take_pending_sound() {
            play_sound(effect, self.config.sound_enabled);
        }
    }

    fn render_now(&mut self) {
        let scale = self.config.scale.factor();
        let fx = self.pet.render_fx(scale);
        let look = self.current_look();
        render_cat_frame_custom(
            look,
            self.pet.anim_kind(),
            self.pet.frame_idx,
            self.pet.facing_right,
            fx,
            scale as usize,
            &mut self.pixel_buf,
        );
        let (x, y) = self.pet.int_pos();
        self.surface.present(self.hwnd, x, y, &self.pixel_buf);
    }

    fn render_bed(&mut self) {
        let scale = self.config.scale.factor() as usize;
        render_bed_frame(scale, &mut self.prop_buf);
        self.bed_surface.present(
            self.bed_hwnd,
            self.stations.bed_x,
            self.bounds.ground_y,
            &self.prop_buf,
        );
    }

    fn render_bowls(&mut self) {
        let scale = self.config.scale.factor() as usize;
        render_bowls_frame(
            self.pet.food_level,
            self.pet.water_level,
            scale,
            &mut self.prop_buf,
        );
        self.bowls_surface.present(
            self.bowls_hwnd,
            self.stations.bowls_x,
            self.bounds.ground_y,
            &self.prop_buf,
        );
    }

    fn scratcher_y(&self) -> i32 {
        (self.bounds.ground_y + self.config.scale.pixel_size() - self.scratcher_surface.height)
            .max(0)
    }

    fn render_scratcher(&mut self, frame: usize) {
        let scale = self.config.scale.factor() as usize;
        let sy = self.scratcher_y();
        let (_, cat_faces_right) = self
            .stations
            .scratcher_spot(self.config.scale.pixel_size(), self.bounds);
        let flip_scratcher = !cat_faces_right;
        render_scratcher_frame(frame, flip_scratcher, scale, &mut self.prop_buf);
        self.scratcher_surface.present(
            self.scratcher_hwnd,
            self.stations.scratcher_x,
            sy,
            &self.prop_buf,
        );
    }

    fn ensure_z_order(&self) {
        unsafe {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            if !self.bed_hwnd.is_null() {
                SetWindowPos(self.bed_hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
            }
            if !self.bowls_hwnd.is_null() {
                SetWindowPos(self.bowls_hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
            }
            if !self.scratcher_hwnd.is_null() {
                SetWindowPos(self.scratcher_hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
            }
            if !self.hwnd.is_null() {
                SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
            }
        }
    }

    fn set_skin(&mut self, skin: CatSkin) {
        self.config.skin = skin;
        self.tray.update_skin(skin);
        let _ = self.config.save();
        play_sound(SoundEffect::Chirp, self.config.sound_enabled);
        self.render_menu();
        self.render_now();
    }

    fn set_eye_color(&mut self, eye: EyeColor) {
        self.config.eye_color = eye;
        let _ = self.config.save();
        play_sound(SoundEffect::Chirp, self.config.sound_enabled);
        self.render_menu();
        self.render_now();
    }

    fn set_body_build(&mut self, build: BodyBuild) {
        self.config.body_build = build;
        let _ = self.config.save();
        play_sound(SoundEffect::Chirp, self.config.sound_enabled);
        self.render_menu();
        self.render_now();
    }

    fn set_accessory(&mut self, acc: CatAccessory) {
        self.config.accessory = acc;
        let pet_size = self.config.scale.pixel_size();
        self.pet.set_propeller_hat(
            acc == CatAccessory::PropellerHat,
            self.bounds,
            pet_size,
        );
        let _ = self.config.save();
        play_sound(SoundEffect::Chirp, self.config.sound_enabled);
        self.render_menu();
        self.render_now();
    }

    fn toggle_skin(&mut self) {
        let next = self.config.skin.toggle();
        self.set_skin(next);
    }

    fn send_cat_to_bed(&mut self) {
        self.pet.send_to_bed(self.bounds);
        self.flush_pending_sound();
        self.render_now();
    }

    fn send_cat_to_eat(&mut self, refill: bool) {
        self.pet.send_to_eat(refill, self.bounds);
        if self.pet.bowls_dirty {
            self.pet.bowls_dirty = false;
            self.render_bowls();
        }
        self.flush_pending_sound();
        self.render_menu();
        self.render_now();
    }

    fn send_cat_to_drink(&mut self, refill: bool) {
        self.pet.send_to_drink(refill, self.bounds);
        if self.pet.bowls_dirty {
            self.pet.bowls_dirty = false;
            self.render_bowls();
        }
        self.flush_pending_sound();
        self.render_menu();
        self.render_now();
    }

    fn refill_all_bowls(&mut self) {
        self.pet.refill_bowls(self.bounds);
        if self.pet.bowls_dirty {
            self.pet.bowls_dirty = false;
            self.render_bowls();
        }
        self.flush_pending_sound();
        self.render_menu();
        self.render_now();
    }

    fn send_cat_to_scratch(&mut self) {
        self.scratcher_wiggle_timer = 1.0;
        self.pet.send_to_scratch(self.bounds);
        self.render_now();
    }

    fn climb_onto_scratcher_top(&mut self) {
        let pet_size = self.config.scale.pixel_size();
        let top_ledge = self.stations.scratcher_top_ledge(pet_size, self.bounds);
        self.pet.current_ledge = Some(SCRATCHER_LEDGE_ID);
        self.pet.x = (self.stations.scratcher_x
            + (self.stations.scratcher_w - pet_size) / 2) as f32;
        self.pet.y = top_ledge.ground_y as f32;
        self.pet.vx = 0.0;
        self.pet.vy = 0.0;
        self.pet.squash = -0.18;
        self.pet.behavior = BehaviorState::Sitting;
        self.pet.state_timer = 4.0;
        play_sound(SoundEffect::Purr, self.config.sound_enabled);
        self.render_now();
    }

    fn reset_stations(&mut self) {
        self.config.bed_x = None;
        self.config.bowls_x = None;
        self.config.scratcher_x = None;
        self.stations = resolve_stations(&self.config, self.bounds);
        let _ = self.config.save();
        self.render_bed();
        self.render_bowls();
        self.render_scratcher(0);
        self.render_now();
        self.ensure_z_order();
    }

    fn set_scale(&mut self, scale: PetScale) {
        if self.config.scale == scale {
            return;
        }
        self.config.scale = scale;
        let new_size = scale.pixel_size();
        let (prop_w, prop_h) = scale.prop_size();
        let (scr_w, scr_h) = scale.scratcher_size();
        if let Ok(new_surface) = Surface::new(new_size, new_size) {
            self.surface = new_surface;
        }
        if let Ok(new_bed) = Surface::new(prop_w, prop_h) {
            self.bed_surface = new_bed;
        }
        if let Ok(new_bowls) = Surface::new(prop_w, prop_h) {
            self.bowls_surface = new_bowls;
        }
        if let Ok(new_scr) = Surface::new(scr_w, scr_h) {
            self.scratcher_surface = new_scr;
        }
        self.bounds = TaskbarBounds::detect(new_size);
        self.stations = resolve_stations(&self.config, self.bounds);
        self.ledges = detect_window_ledges(new_size, self.bounds);
        if self.pet.behavior == BehaviorState::Sleeping {
            self.pet.x = self.stations.bed_sleep_x(new_size, self.bounds);
            self.pet.y = self.stations.bed_sleep_y(self.bounds);
        } else if let Some(id) = self.pet.current_ledge {
            if id == SCRATCHER_LEDGE_ID {
                let seg = self.stations.scratcher_top_ledge(new_size, self.bounds);
                self.pet.y = seg.ground_y as f32;
                self.pet.x = self
                    .pet
                    .x
                    .clamp(seg.left as f32, (seg.right - new_size).max(seg.left) as f32);
            } else if let Some(seg) = self.ledges.iter().find(|l| l.hwnd_id == id) {
                self.pet.y = seg.ground_y as f32;
                self.pet.x = self
                    .pet
                    .x
                    .clamp(seg.left as f32, (seg.right - new_size).max(seg.left) as f32);
            } else {
                self.pet.current_ledge = None;
                self.pet.y = self.bounds.ground_y as f32;
            }
        } else {
            self.pet.y = self.bounds.ground_y as f32;
            self.pet.x = self
                .pet
                .x
                .clamp(self.bounds.min_x as f32, self.bounds.max_x as f32);
        }
        self.sync_tracked_ledge_rect();
        let _ = self.config.save();
        self.render_menu();
        self.render_bed();
        self.render_bowls();
        self.render_scratcher(0);
        self.render_now();
        self.ensure_z_order();
    }

    fn sync_tracked_ledge_rect(&mut self) {
        self.tracked_ledge_rect = self.pet.current_ledge.and_then(|id| {
            if id == SCRATCHER_LEDGE_ID {
                None
            } else {
                query_single_window_rect(id).map(|r| (id, r))
            }
        });
    }

    fn refresh_bounds(&mut self) {
        let pet_size = self.config.scale.pixel_size();
        let new_bounds = TaskbarBounds::detect(pet_size);
        let changed = new_bounds != self.bounds;
        self.bounds = new_bounds;
        self.stations = resolve_stations(&self.config, self.bounds);
        if changed {
            self.render_bed();
            self.render_bowls();
            self.render_scratcher(0);
        }
        self.ensure_z_order();
    }

    fn all_ledges_with_scratcher(&self) -> Vec<WindowLedge> {
        let pet_size = self.config.scale.pixel_size();
        let mut all = self.ledges.clone();
        all.push(self.stations.scratcher_top_ledge(pet_size, self.bounds));
        all
    }

    fn on_tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().clamp(0.001, 0.1);
        self.last_tick = now;

        let pet_size = self.config.scale.pixel_size();

        self.bounds_refresh_counter += 1;
        if self.bounds_refresh_counter >= 60 {
            self.bounds_refresh_counter = 0;
            self.refresh_bounds();
        }

        self.ledges_refresh_counter += 1;
        if self.ledges_refresh_counter >= 20 {
            self.ledges_refresh_counter = 0;
            self.ledges = detect_window_ledges(pet_size, self.bounds);
            self.sync_tracked_ledge_rect();
        } else if let Some(id) = self.pet.current_ledge {
            if id != SCRATCHER_LEDGE_ID {
                match query_single_window_rect(id) {
                    Some(new_rect) => {
                        if let Some((prev_id, prev_rect)) = self.tracked_ledge_rect {
                            if prev_id == id {
                                let dx = new_rect.left - prev_rect.left;
                                let dy = new_rect.top - prev_rect.top;
                                if dx != 0 || dy != 0 {
                                    for l in &mut self.ledges {
                                        if l.hwnd_id == id {
                                            l.left += dx;
                                            l.right += dx;
                                            l.top_y += dy;
                                            l.ground_y += dy;
                                        }
                                    }
                                    self.pet.x += dx as f32;
                                    self.pet.y += dy as f32;
                                }
                            }
                        }
                        self.tracked_ledge_rect = Some((id, new_rect));
                    }
                    None => {
                        self.ledges.retain(|l| l.hwnd_id != id);
                        self.tracked_ledge_rect = None;
                    }
                }
            }
        } else {
            self.tracked_ledge_rect = None;
        }

        let cursor_x = if self.config.follow_mouse {
            current_cursor_pos().map(|(x, _)| x)
        } else {
            None
        };

        self.pet.tick(
            dt,
            self.bounds,
            pet_size,
            self.stations,
            &self.ledges,
            self.config.climb_windows,
            self.config.follow_mouse,
            cursor_x,
        );

        self.flush_pending_sound();

        if self.pet.bowls_dirty {
            self.pet.bowls_dirty = false;
            self.render_bowls();
            self.render_menu();
        }

        if self.scratcher_wiggle_timer > 0.0 {
            self.scratcher_wiggle_timer = (self.scratcher_wiggle_timer - dt).max(0.0);
        }
        let scratcher_active =
            self.pet.behavior == BehaviorState::Scratching || self.scratcher_wiggle_timer > 0.0;
        if scratcher_active {
            self.scratcher_anim_timer += dt;
            let mut stepped = !self.scratcher_was_active;
            while self.scratcher_anim_timer >= 0.10 {
                self.scratcher_anim_timer -= 0.10;
                self.scratcher_frame_idx = (self.scratcher_frame_idx + 1) % 4;
                stepped = true;
            }
            if stepped {
                const SWING_SEQ: [usize; 4] = [1, 2, 3, 2];
                self.render_scratcher(SWING_SEQ[self.scratcher_frame_idx]);
            }
            self.scratcher_was_active = true;
        } else if self.scratcher_was_active {
            self.scratcher_was_active = false;
            self.scratcher_anim_timer = 0.0;
            self.scratcher_frame_idx = 0;
            self.render_scratcher(0);
        }

        self.render_now();

        if self.menu.open {
            self.menu_tick += 1;
            if self.menu_tick >= 6 {
                self.menu_tick = 0;
                self.render_menu();
            }
        }
    }

    fn menu_model(&self) -> MenuModel {
        MenuModel {
            look: self.current_look(),
            scale: self.config.scale,
            sound: self.config.sound_enabled,
            follow_mouse: self.config.follow_mouse,
            climb_windows: self.config.climb_windows,
            behavior: self.pet.behavior,
            food_level: self.pet.food_level,
            water_level: self.pet.water_level,
            on_scratcher: self.pet.current_ledge == Some(SCRATCHER_LEDGE_ID),
            anim: self.pet.anim_kind(),
            frame_idx: self.pet.frame_idx,
            facing_right: self.pet.facing_right,
            propeller_phase: self.pet.propeller_phase,
            animate: animations_enabled(),
        }
    }

    fn render_menu(&mut self) {
        if self.menu.open {
            let model = self.menu_model();
            self.menu.render(&model);
        }
    }

    fn open_menu(&mut self) {
        let (cx, cy) = current_cursor_pos().unwrap_or_else(|| self.pet.int_pos());
        self.menu.place_near(cx, cy);
        self.menu.open = true;
        self.menu_tick = 0;
        self.render_menu();
        unsafe {
            ShowWindow(self.menu.hwnd, SW_SHOW);
            SetWindowPos(
                self.menu.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE,
            );
            SetForegroundWindow(self.menu.hwnd);
        }
    }

    fn close_menu(&mut self) {
        if self.menu.open {
            self.menu.open = false;
            self.menu.mouse_tracked = false;
            unsafe {
                ShowWindow(self.menu.hwnd, SW_HIDE);
            }
        }
    }

    fn apply_action(&mut self, action: MenuAction) {
        if action.closes_menu() {
            self.close_menu();
        }
        match action {
            MenuAction::Tab(t) => self.menu.set_tab(t),
            MenuAction::Skin(skin) => self.set_skin(skin),
            MenuAction::Eyes(eye) => self.set_eye_color(eye),
            MenuAction::Build(build) => self.set_body_build(build),
            MenuAction::Accessory(acc) => self.set_accessory(acc),
            MenuAction::Scale(scale) => self.set_scale(scale),
            MenuAction::Eat => self.send_cat_to_eat(false),
            MenuAction::Drink => self.send_cat_to_drink(false),
            MenuAction::Refill => self.refill_all_bowls(),
            MenuAction::Scratch => self.send_cat_to_scratch(),
            MenuAction::ClimbScratcher => self.climb_onto_scratcher_top(),
            MenuAction::ToggleSleep => {
                self.pet.toggle_sleep(self.bounds);
                self.flush_pending_sound();
                self.render_now();
            }
            MenuAction::Sound => {
                self.config.sound_enabled = !self.config.sound_enabled;
                let _ = self.config.save();
                if self.config.sound_enabled {
                    play_sound(SoundEffect::Purr, true);
                }
            }
            MenuAction::FollowMouse => {
                self.config.follow_mouse = !self.config.follow_mouse;
                let _ = self.config.save();
            }
            MenuAction::ClimbWindows => {
                self.config.climb_windows = !self.config.climb_windows;
                let _ = self.config.save();
            }
            MenuAction::ResetProps => self.reset_stations(),
            // Se cierra con un mensaje para no destruir el estado mientras aún se está usando.
            MenuAction::Exit => unsafe {
                PostMessageW(self.hwnd, WM_CLOSE, 0, 0);
            },
        }
        self.render_menu();
    }
}

/// Respeta "Mostrar animaciones en Windows" (accesibilidad): si está apagado el panel no se anima.
fn animations_enabled() -> bool {
    let mut enabled: i32 = 1;
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        );
    }
    enabled != 0
}

fn lparam_point(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

unsafe extern "system" fn menu_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if state_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *state_ptr;

    match msg {
        WM_MOUSEMOVE => {
            if !state.menu.mouse_tracked {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
                state.menu.mouse_tracked = true;
            }
            let (x, y) = lparam_point(lparam);
            let hit = state.menu.hit(x, y);
            if state.menu.set_hover(hit) {
                state.render_menu();
            }
            0
        }
        WM_MOUSELEAVE => {
            state.menu.mouse_tracked = false;
            if state.menu.set_hover(None) {
                state.render_menu();
            }
            0
        }
        WM_SETCURSOR => {
            let cursor = if state.menu.hovering() { IDC_HAND } else { IDC_ARROW };
            SetCursor(LoadCursorW(null_mut(), cursor));
            1
        }
        WM_LBUTTONUP => {
            let (x, y) = lparam_point(lparam);
            if let Some(action) = state.menu.hit(x, y).and_then(|i| state.menu.action(i)) {
                state.apply_action(action);
            }
            0
        }
        WM_RBUTTONUP => 0,
        WM_KEYDOWN => {
            match wparam as u16 {
                VK_ESCAPE => state.close_menu(),
                VK_UP | VK_LEFT => {
                    state.menu.move_focus(-1);
                    state.render_menu();
                }
                VK_DOWN | VK_RIGHT | VK_TAB => {
                    state.menu.move_focus(1);
                    state.render_menu();
                }
                VK_RETURN | VK_SPACE => {
                    if let Some(action) = state.menu.focused().and_then(|i| state.menu.action(i)) {
                        state.apply_action(action);
                    }
                }
                _ => {}
            }
            0
        }
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) as u32 == WA_INACTIVE {
                state.close_menu();
            }
            0
        }
        WM_DESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if state_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *state_ptr;

    match msg {
        WM_TIMER => {
            if wparam == TIMER_TICK_ID {
                state.on_tick();
            }
            0
        }
        WM_LBUTTONDOWN => {
            if let Some((cx, cy)) = current_cursor_pos() {
                let (px, py) = state.pet.int_pos();
                state.drag = Some(DragSession {
                    start_cursor: (cx, cy),
                    grab_offset: (cx - px, cy - py),
                    moved: false,
                });
                SetCapture(hwnd);
            }
            0
        }
        WM_MOUSEMOVE => {
            if let Some(ref mut drag) = state.drag {
                if let Some((cx, cy)) = current_cursor_pos() {
                    let dx = cx - drag.start_cursor.0;
                    let dy = cy - drag.start_cursor.1;
                    if !drag.moved && (dx.abs() > 4 || dy.abs() > 4) {
                        drag.moved = true;
                        state.pet.start_drag();
                    }
                    if drag.moved {
                        let nx = cx - drag.grab_offset.0;
                        let ny = cy - drag.grab_offset.1;
                        state.pet.drag_to(
                            nx,
                            ny,
                            state.bounds,
                            state.config.scale.pixel_size(),
                        );
                        state.render_now();
                    }
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(drag) = state.drag.take() {
                ReleaseCapture();
                if drag.moved {
                    let pet_size = state.config.scale.pixel_size();
                    state.ledges = detect_window_ledges(pet_size, state.bounds);
                    let all_ledges = state.all_ledges_with_scratcher();
                    state.pet.end_drag(state.bounds, &all_ledges, pet_size);
                    state.sync_tracked_ledge_rect();
                } else {
                    state.pet.pet_click(state.bounds);
                }
                state.flush_pending_sound();
                state.render_now();
            }
            0
        }
        WM_LBUTTONDBLCLK | WM_MBUTTONUP => {
            state.toggle_skin();
            0
        }
        WM_RBUTTONUP => {
            state.open_menu();
            0
        }
        WM_TRAY_ICON => {
            let event = (lparam as u32) & 0xFFFF;
            if event == WM_RBUTTONUP || event == WM_CONTEXTMENU || event == WM_LBUTTONDBLCLK {
                state.open_menu();
            }
            0
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            state.refresh_bounds();
            state.render_now();
            0
        }
        WM_DESTROY => {
            let bed_hwnd = state.bed_hwnd;
            let bowls_hwnd = state.bowls_hwnd;
            let scratcher_hwnd = state.scratcher_hwnd;
            let menu_hwnd = state.menu.hwnd;
            state.bed_hwnd = null_mut();
            state.bowls_hwnd = null_mut();
            state.scratcher_hwnd = null_mut();
            state.menu.hwnd = null_mut();
            if !menu_hwnd.is_null() {
                DestroyWindow(menu_hwnd);
            }
            if !bed_hwnd.is_null() {
                DestroyWindow(bed_hwnd);
            }
            if !bowls_hwnd.is_null() {
                DestroyWindow(bowls_hwnd);
            }
            if !scratcher_hwnd.is_null() {
                DestroyWindow(scratcher_hwnd);
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(state_ptr));
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn prop_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ctx_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PropCtx;
    if ctx_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let ctx = &mut *ctx_ptr;

    match msg {
        WM_LBUTTONDOWN => {
            if !ctx.app_ptr.is_null() {
                let state = &*ctx.app_ptr;
                if let Some((cx, _)) = current_cursor_pos() {
                    let prop_x = match ctx.kind {
                        PropKind::Bed => state.stations.bed_x,
                        PropKind::Bowls => state.stations.bowls_x,
                        PropKind::Scratcher => state.stations.scratcher_x,
                    };
                    ctx.drag = Some(PropDrag {
                        start_cursor_x: cx,
                        grab_offset_x: cx - prop_x,
                        moved: false,
                    });
                    SetCapture(hwnd);
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if !ctx.app_ptr.is_null() {
                if let Some(ref mut drag) = ctx.drag {
                    if let Some((cx, _)) = current_cursor_pos() {
                        if !drag.moved && (cx - drag.start_cursor_x).abs() > 4 {
                            drag.moved = true;
                        }
                        if drag.moved {
                            let state = &mut *ctx.app_ptr;
                            let width = match ctx.kind {
                                PropKind::Scratcher => state.stations.scratcher_w,
                                _ => state.stations.prop_w,
                            };
                            let max_x = (state.bounds.screen_w - width).max(state.bounds.min_x);
                            let nx = (cx - drag.grab_offset_x).clamp(state.bounds.min_x, max_x);
                            match ctx.kind {
                                PropKind::Bed => {
                                    state.stations.bed_x = nx;
                                    state.config.bed_x = Some(nx);
                                    state.render_bed();
                                    if state.pet.behavior == BehaviorState::Sleeping {
                                        state.pet.x = state
                                            .stations
                                            .bed_sleep_x(state.config.scale.pixel_size(), state.bounds);
                                        state.render_now();
                                    }
                                }
                                PropKind::Bowls => {
                                    state.stations.bowls_x = nx;
                                    state.config.bowls_x = Some(nx);
                                    state.render_bowls();
                                }
                                PropKind::Scratcher => {
                                    let dx = nx - state.stations.scratcher_x;
                                    state.stations.scratcher_x = nx;
                                    state.config.scratcher_x = Some(nx);
                                    state.render_scratcher(0);
                                    // Si Milu está subido encima del rascador, se mueve con él
                                    if state.pet.current_ledge == Some(SCRATCHER_LEDGE_ID) && dx != 0
                                    {
                                        state.pet.x += dx as f32;
                                        state.render_now();
                                    }
                                }
                            }
                        }
                    }
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(drag) = ctx.drag.take() {
                ReleaseCapture();
                if !ctx.app_ptr.is_null() {
                    let state = &mut *ctx.app_ptr;
                    if drag.moved {
                        let _ = state.config.save();
                        state.ensure_z_order();
                    } else {
                        match ctx.kind {
                            PropKind::Bed => state.send_cat_to_bed(),
                            PropKind::Bowls => {
                                // Clic sobre los cuencos rellena comida y agua y atiende a Milu si estaba pidiendo
                                let was_begging =
                                    matches!(state.pet.behavior, BehaviorState::Begging { .. });
                                state.refill_all_bowls();
                                if !was_begging {
                                    state.send_cat_to_eat(false);
                                }
                            }
                            PropKind::Scratcher => state.send_cat_to_scratch(),
                        }
                    }
                }
            }
            0
        }
        WM_RBUTTONUP => {
            if !ctx.app_ptr.is_null() {
                let state = &mut *ctx.app_ptr;
                state.open_menu();
            }
            0
        }
        WM_DESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ctx_ptr));
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Comprobación rápida sin bucle bloqueante para verificar sprites, rascador, cama, cuencos, sonidos, física y GDI.
pub fn run_self_check() -> Result<(), String> {
    let cfg = Config::default();
    let pet_size = cfg.scale.pixel_size();
    let (prop_w, prop_h) = cfg.scale.prop_size();
    let (scr_w, scr_h) = cfg.scale.scratcher_size();
    let bounds = TaskbarBounds::detect(pet_size);
    let stations = resolve_stations(&cfg, bounds);

    // Verificar síntesis WAV en memoria
    for eff in [
        SoundEffect::Purr,
        SoundEffect::MeowBeg,
        SoundEffect::MeowAngry,
        SoundEffect::Chirp,
    ] {
        if crate::sound::wav_bytes(eff).len() < 512 {
            return Err("Synthesized WAV buffer unexpectedly small".into());
        }
    }

    let mut buf = Vec::new();
    let fx = RenderFx {
        squash: -0.1,
        drag_sway_px: 1.5,
        heart_progress: Some(0.4),
        sleep_phase: Some(0.3),
        airborne_vy: None,
        beg_for_water: Some(false),
        dizzy_phase: Some(0.2),
        angry_phase: Some(0.5),
        propeller_phase: 0.25,
    };
    for skin in CatSkin::ALL {
        let look = CatLook {
            skin,
            eye_color: EyeColor::Heterochromia,
            body_build: BodyBuild::Fluffy,
            accessory: CatAccessory::PropellerHat,
        };
        for (anim, frames) in [
            (AnimKind::Walk, 8),
            (AnimKind::Idle, 16),
            (AnimKind::Groom, 8),
            (AnimKind::Eat, 6),
            (AnimKind::Drink, 6),
            (AnimKind::Scratch, 8),
            (AnimKind::Sleep, 6),
            (AnimKind::Drag, 6),
            (AnimKind::Fall, 4),
            (AnimKind::Beg, 6),
            (AnimKind::Dizzy, 2),
            (AnimKind::Angry, 2),
        ] {
            for f in 0..frames {
                render_cat_frame_custom(
                    look,
                    anim,
                    f,
                    true,
                    fx,
                    cfg.scale.factor() as usize,
                    &mut buf,
                );
                render_cat_frame_custom(
                    look,
                    anim,
                    f,
                    false,
                    RenderFx::default(),
                    cfg.scale.factor() as usize,
                    &mut buf,
                );
                if buf.len() != (pet_size * pet_size) as usize {
                    return Err("Unexpected rendered cat buffer size".into());
                }
            }
        }
        let icon = create_tray_hicon(skin)?;
        unsafe {
            DestroyIcon(icon);
        }
    }

    render_bed_frame(cfg.scale.factor() as usize, &mut buf);
    if buf.len() != (prop_w * prop_h) as usize {
        return Err("Unexpected rendered bed buffer size".into());
    }
    for food_lvl in 0..=3 {
        for water_lvl in 0..=3 {
            render_bowls_frame(food_lvl, water_lvl, cfg.scale.factor() as usize, &mut buf);
            if buf.len() != (prop_w * prop_h) as usize {
                return Err("Unexpected rendered bowls buffer size".into());
            }
        }
    }
    for f in 0..4 {
        render_scratcher_frame(f, false, cfg.scale.factor() as usize, &mut buf);
        if buf.len() != (scr_w * scr_h) as usize {
            return Err("Unexpected rendered scratcher buffer size".into());
        }
    }

    let _cat_surface = Surface::new(pet_size, pet_size)?;
    let _bed_surface = Surface::new(prop_w, prop_h)?;
    let _bowls_surface = Surface::new(prop_w, prop_h)?;
    let _scratcher_surface = Surface::new(scr_w, scr_h)?;

    let ledges = detect_window_ledges(pet_size, bounds);
    let mut pet = PetState::new(bounds, pet_size);
    pet.send_to_eat(true, bounds);
    for _ in 0..400 {
        pet.tick(
            0.016,
            bounds,
            pet_size,
            stations,
            &ledges,
            cfg.climb_windows,
            false,
            None,
        );
    }
    pet.send_to_scratch(bounds);
    for _ in 0..400 {
        pet.tick(
            0.016,
            bounds,
            pet_size,
            stations,
            &ledges,
            cfg.climb_windows,
            false,
            None,
        );
    }
    pet.send_to_bed(bounds);
    for _ in 0..400 {
        pet.tick(
            0.016,
            bounds,
            pet_size,
            stations,
            &ledges,
            cfg.climb_windows,
            false,
            None,
        );
    }

    println!(
        "CHECK OK (screen={}x{}, ground_y={}, bed_x={}, bowls_x={}, scratcher_x={}, ledges={})",
        bounds.screen_w,
        bounds.screen_h,
        bounds.ground_y,
        stations.bed_x,
        stations.bowls_x,
        stations.scratcher_x,
        ledges.len()
    );
    Ok(())
}

pub fn run_app() -> Result<(), String> {
    let config = Config::load();
    let pet_size = config.scale.pixel_size();
    let (prop_w, prop_h) = config.scale.prop_size();
    let (scr_w, scr_h) = config.scale.scratcher_size();
    let bounds = TaskbarBounds::detect(pet_size);
    let stations = resolve_stations(&config, bounds);
    let ledges = detect_window_ledges(pet_size, bounds);
    let mut pet = PetState::new(bounds, pet_size);
    if config.accessory == CatAccessory::PropellerHat {
        pet.set_propeller_hat(true, bounds, pet_size);
    }

    let surface = Surface::new(pet_size, pet_size)?;
    let bed_surface = Surface::new(prop_w, prop_h)?;
    let bowls_surface = Surface::new(prop_w, prop_h)?;
    let scratcher_surface = Surface::new(scr_w, scr_h)?;

    unsafe {
        let hinstance = GetModuleHandleW(null());
        let cat_class = to_wide("MiluTaskbarPetWindow");
        let prop_class = to_wide("MiluTaskbarPropWindow");
        let title = to_wide("Milu");
        let bed_title = to_wide("MiluCama");
        let bowls_title = to_wide("MiluCuencos");
        let scratcher_title = to_wide("MiluRascador");

        let legacy_class = to_wide("GatoTaskbarPetWindow");
        for prev_hwnd in [
            FindWindowW(cat_class.as_ptr(), null()),
            FindWindowW(legacy_class.as_ptr(), null()),
        ] {
            if !prev_hwnd.is_null() {
                PostMessageW(prev_hwnd, WM_CLOSE, 0, 0);
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
        }

        let hand_cursor = LoadCursorW(null_mut(), IDC_HAND);

        let wc_cat = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: hand_cursor,
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: cat_class.as_ptr(),
            hIconSm: null_mut(),
        };
        if RegisterClassExW(&wc_cat) == 0 {
            return Err("RegisterClassExW (cat) failed".into());
        }

        let wc_prop = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(prop_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: hand_cursor,
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: prop_class.as_ptr(),
            hIconSm: null_mut(),
        };
        if RegisterClassExW(&wc_prop) == 0 {
            return Err("RegisterClassExW (prop) failed".into());
        }

        let menu_class = to_wide("MiluMenuPanel");
        let wc_menu = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(menu_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: menu_class.as_ptr(),
            hIconSm: null_mut(),
        };
        if RegisterClassExW(&wc_menu) == 0 {
            return Err("RegisterClassExW (menu) failed".into());
        }

        let ex_style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;

        let menu_title = to_wide("Milu");
        let menu_hwnd = CreateWindowExW(
            ex_style,
            menu_class.as_ptr(),
            menu_title.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if menu_hwnd.is_null() {
            return Err("CreateWindowExW (menu) failed".into());
        }

        let bed_hwnd = CreateWindowExW(
            ex_style,
            prop_class.as_ptr(),
            bed_title.as_ptr(),
            WS_POPUP,
            stations.bed_x,
            bounds.ground_y,
            prop_w,
            prop_h,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if bed_hwnd.is_null() {
            return Err("CreateWindowExW (bed) failed".into());
        }

        let bowls_hwnd = CreateWindowExW(
            ex_style,
            prop_class.as_ptr(),
            bowls_title.as_ptr(),
            WS_POPUP,
            stations.bowls_x,
            bounds.ground_y,
            prop_w,
            prop_h,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if bowls_hwnd.is_null() {
            DestroyWindow(bed_hwnd);
            return Err("CreateWindowExW (bowls) failed".into());
        }

        let scratcher_y = (bounds.ground_y + pet_size - scr_h).max(0);
        let scratcher_hwnd = CreateWindowExW(
            ex_style,
            prop_class.as_ptr(),
            scratcher_title.as_ptr(),
            WS_POPUP,
            stations.scratcher_x,
            scratcher_y,
            scr_w,
            scr_h,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if scratcher_hwnd.is_null() {
            DestroyWindow(bed_hwnd);
            DestroyWindow(bowls_hwnd);
            return Err("CreateWindowExW (scratcher) failed".into());
        }

        let (start_x, start_y) = pet.int_pos();
        let hwnd = CreateWindowExW(
            ex_style,
            cat_class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            start_x,
            start_y,
            pet_size,
            pet_size,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if hwnd.is_null() {
            DestroyWindow(bed_hwnd);
            DestroyWindow(bowls_hwnd);
            DestroyWindow(scratcher_hwnd);
            return Err("CreateWindowExW (cat) failed".into());
        }

        let tray = TrayIcon::new(hwnd, config.skin);
        let mut state = Box::new(AppState {
            hwnd,
            bed_hwnd,
            bowls_hwnd,
            scratcher_hwnd,
            config,
            bounds,
            pet,
            surface,
            bed_surface,
            bowls_surface,
            scratcher_surface,
            pixel_buf: Vec::with_capacity((pet_size * pet_size) as usize),
            prop_buf: Vec::with_capacity((prop_w * prop_h).max(scr_w * scr_h) as usize),
            stations,
            ledges,
            tracked_ledge_rect: None,
            tray,
            last_tick: Instant::now(),
            bounds_refresh_counter: 0,
            ledges_refresh_counter: 0,
            scratcher_wiggle_timer: 0.0,
            scratcher_anim_timer: 0.0,
            scratcher_frame_idx: 0,
            scratcher_was_active: false,
            drag: None,
            menu: Menu::new(menu_hwnd),
            menu_tick: 0,
        });
        state.render_bed();
        state.render_bowls();
        state.render_scratcher(0);
        state.render_now();

        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        SetWindowLongPtrW(menu_hwnd, GWLP_USERDATA, state_ptr as isize);

        let bed_ctx = Box::into_raw(Box::new(PropCtx {
            app_ptr: state_ptr,
            kind: PropKind::Bed,
            drag: None,
        }));
        SetWindowLongPtrW(bed_hwnd, GWLP_USERDATA, bed_ctx as isize);

        let bowls_ctx = Box::into_raw(Box::new(PropCtx {
            app_ptr: state_ptr,
            kind: PropKind::Bowls,
            drag: None,
        }));
        SetWindowLongPtrW(bowls_hwnd, GWLP_USERDATA, bowls_ctx as isize);

        let scratcher_ctx = Box::into_raw(Box::new(PropCtx {
            app_ptr: state_ptr,
            kind: PropKind::Scratcher,
            drag: None,
        }));
        SetWindowLongPtrW(scratcher_hwnd, GWLP_USERDATA, scratcher_ctx as isize);

        ShowWindow(bed_hwnd, SW_SHOWNOACTIVATE);
        ShowWindow(bowls_hwnd, SW_SHOWNOACTIVATE);
        ShowWindow(scratcher_hwnd, SW_SHOWNOACTIVATE);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        (&*state_ptr).ensure_z_order();

        SetTimer(hwnd, TIMER_TICK_ID, TIMER_TICK_MS, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    Ok(())
}
