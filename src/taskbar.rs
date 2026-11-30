use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetClassNameW, GetCursorPos, GetSystemMetrics, GetWindowLongW,
    GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed,
    SystemParametersInfoW, GWL_EXSTYLE, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

/// Límites horizontales y coordenada Y donde apoya la mascota en la barra de tareas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskbarBounds {
    pub min_x: i32,
    pub max_x: i32,
    pub ground_y: i32,
    pub screen_w: i32,
    pub screen_h: i32,
}

/// Segmento superior visible de una ventana sobre el que el gato puede caminar o posarse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowLedge {
    pub hwnd_id: usize,
    pub left: i32,
    pub right: i32,
    pub top_y: i32,
    pub ground_y: i32,
}

/// Ventana candidata en orden Z (delante hacia atrás) antes de calcular oclusiones.
#[derive(Clone, Copy)]
pub struct RawWindowCandidate {
    pub hwnd_id: usize,
    pub rect: RECT,
    pub is_maximized: bool,
    pub can_be_ledge: bool,
}

impl TaskbarBounds {
    /// Detecta la posición real de la barra de tareas y el área de trabajo de Windows.
    pub fn detect(pet_size: i32) -> Self {
        unsafe {
            let screen_w = GetSystemMetrics(SM_CXSCREEN).max(320);
            let screen_h = GetSystemMetrics(SM_CYSCREEN).max(240);

            let mut work_rect = RECT {
                left: 0,
                top: 0,
                right: screen_w,
                bottom: screen_h,
            };
            let _ = SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                (&mut work_rect as *mut RECT).cast(),
                0,
            );

            let tray_class: [u16; 14] = [
                b'S' as u16,
                b'h' as u16,
                b'e' as u16,
                b'l' as u16,
                b'l' as u16,
                b'_' as u16,
                b'T' as u16,
                b'r' as u16,
                b'a' as u16,
                b'y' as u16,
                b'W' as u16,
                b'n' as u16,
                b'd' as u16,
                0,
            ];
            let tray_hwnd = FindWindowW(tray_class.as_ptr(), std::ptr::null());
            let tray_rect = if !tray_hwnd.is_null() {
                let mut r = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if GetWindowRect(tray_hwnd, &mut r) != 0 {
                    Some(r)
                } else {
                    None
                }
            } else {
                None
            };

            Self::compute_from_rects(screen_w, screen_h, work_rect, tray_rect, pet_size)
        }
    }

    pub fn compute_from_rects(
        screen_w: i32,
        screen_h: i32,
        work_rect: RECT,
        tray_rect: Option<RECT>,
        pet_size: i32,
    ) -> Self {
        let pet_size = pet_size.max(1);

        if let Some(tray) = tray_rect {
            let tray_w = tray.right - tray.left;
            let tray_h = tray.bottom - tray.top;
            let is_bottom_horizontal =
                tray_w > tray_h && tray.bottom >= screen_h - 4 && tray.top > screen_h / 2;

            if is_bottom_horizontal && tray_w > 0 {
                let min_x = tray.left;
                let max_x = (tray.right - pet_size).max(min_x);
                let ground_y = (tray.top - pet_size).max(0);
                return Self {
                    min_x,
                    max_x,
                    ground_y,
                    screen_w,
                    screen_h,
                };
            }
        }

        let min_x = work_rect.left;
        let max_x = (work_rect.right - pet_size).max(min_x);
        let ground_y = (work_rect.bottom - pet_size).max(0);
        Self {
            min_x,
            max_x,
            ground_y,
            screen_w,
            screen_h,
        }
    }
}

/// Calcula los tramos superiores visibles de cada ventana teniendo en cuenta oclusiones Z-order.
pub fn compute_visible_ledges(
    candidates: &[RawWindowCandidate],
    pet_size: i32,
    bounds: TaskbarBounds,
) -> Vec<WindowLedge> {
    let pet_size = pet_size.max(1);
    let min_top_y = (pet_size * 3) / 4;
    let max_top_y = bounds.ground_y + pet_size - 16;

    let mut occluders: Vec<RECT> = Vec::with_capacity(candidates.len());
    let mut ledges = Vec::new();

    for c in candidates {
        if c.can_be_ledge
            && !c.is_maximized
            && c.rect.top >= min_top_y
            && c.rect.top <= max_top_y
        {
            let start_l = c.rect.left.max(0);
            let start_r = c.rect.right.min(bounds.screen_w);
            if start_r - start_l >= pet_size {
                let mut intervals = vec![(start_l, start_r)];

                for occ in &occluders {
                    if occ.top <= c.rect.top && occ.bottom > c.rect.top {
                        let mut next = Vec::with_capacity(intervals.len());
                        for (l, r) in intervals {
                            if occ.right <= l || occ.left >= r {
                                next.push((l, r));
                            } else {
                                if occ.left > l {
                                    next.push((l, occ.left));
                                }
                                if occ.right < r {
                                    next.push((occ.right, r));
                                }
                            }
                        }
                        intervals = next;
                        if intervals.is_empty() {
                            break;
                        }
                    }
                }

                for (l, r) in intervals {
                    if r - l >= pet_size {
                        ledges.push(WindowLedge {
                            hwnd_id: c.hwnd_id,
                            left: l,
                            right: r,
                            top_y: c.rect.top,
                            ground_y: c.rect.top - pet_size,
                        });
                    }
                }
            }
        }

        occluders.push(c.rect);
    }

    ledges
}

struct EnumCollector {
    self_pid: u32,
    candidates: Vec<RawWindowCandidate>,
}

unsafe fn window_visual_rect(hwnd: HWND) -> Option<RECT> {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let hr = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS as u32,
        (&mut rect as *mut RECT).cast(),
        std::mem::size_of::<RECT>() as u32,
    );
    if hr == 0 {
        return Some(rect);
    }
    if GetWindowRect(hwnd, &mut rect) != 0 {
        Some(rect)
    } else {
        None
    }
}

unsafe fn is_cloaked_window(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    let hr = DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED as u32,
        (&mut cloaked as *mut u32).cast(),
        std::mem::size_of::<u32>() as u32,
    );
    hr == 0 && cloaked != 0
}

unsafe fn is_ignored_shell_class(hwnd: HWND) -> bool {
    let mut buf = [0u16; 64];
    let len = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if len <= 0 {
        return false;
    }
    let name = String::from_utf16_lossy(&buf[..len as usize]);
    matches!(
        name.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let collector = &mut *(lparam as *mut EnumCollector);

    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == collector.self_pid {
        return 1;
    }

    if is_cloaked_window(hwnd) || is_ignored_shell_class(hwnd) {
        return 1;
    }

    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if (ex_style & (WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE)) != 0 {
        return 1;
    }

    let Some(rect) = window_visual_rect(hwnd) else {
        return 1;
    };

    if rect.right - rect.left < 40 || rect.bottom - rect.top < 40 {
        return 1;
    }

    collector.candidates.push(RawWindowCandidate {
        hwnd_id: hwnd as usize,
        rect,
        is_maximized: IsZoomed(hwnd) != 0,
        can_be_ledge: true,
    });

    1
}

/// Enumera las ventanas abiertas visibles y devuelve los bordes superiores disponibles para el gato.
pub fn detect_window_ledges(pet_size: i32, bounds: TaskbarBounds) -> Vec<WindowLedge> {
    let mut collector = EnumCollector {
        self_pid: std::process::id(),
        candidates: Vec::with_capacity(32),
    };
    unsafe {
        EnumWindows(
            Some(enum_windows_cb),
            (&mut collector as *mut EnumCollector) as LPARAM,
        );
    }
    compute_visible_ledges(&collector.candidates, pet_size, bounds)
}

/// Consulta rápidamente el rectángulo actual de la ventana sobre la que está posado el gato.
pub fn query_single_window_rect(hwnd_id: usize) -> Option<RECT> {
    if hwnd_id == 0 {
        return None;
    }
    let hwnd = hwnd_id as HWND;
    unsafe {
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
            return None;
        }
        if is_cloaked_window(hwnd) {
            return None;
        }
        window_visual_rect(hwnd)
    }
}

/// Obtiene la posición actual del cursor en coordenadas de pantalla.
pub fn current_cursor_pos() -> Option<(i32, i32)> {
    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            Some((pt.x, pt.y))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bounds() -> TaskbarBounds {
        TaskbarBounds {
            min_x: 0,
            max_x: 1860,
            ground_y: 972,
            screen_w: 1920,
            screen_h: 1080,
        }
    }

    #[test]
    fn bottom_taskbar_places_pet_right_on_top_of_tray() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let tray = RECT {
            left: 0,
            top: 1032,
            right: 1920,
            bottom: 1080,
        };
        let bounds = TaskbarBounds::compute_from_rects(1920, 1080, work, Some(tray), 60);
        assert_eq!(bounds.min_x, 0);
        assert_eq!(bounds.max_x, 1860);
        assert_eq!(bounds.ground_y, 972);
    }

    #[test]
    fn top_or_missing_taskbar_falls_back_to_work_area_bottom() {
        let work = RECT {
            left: 0,
            top: 48,
            right: 1920,
            bottom: 1080,
        };
        let top_tray = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 48,
        };
        let bounds = TaskbarBounds::compute_from_rects(1920, 1080, work, Some(top_tray), 60);
        assert_eq!(bounds.ground_y, 1020);
        assert_eq!(bounds.max_x, 1860);

        let no_tray = TaskbarBounds::compute_from_rects(1920, 1080, work, None, 60);
        assert_eq!(no_tray.ground_y, 1020);
    }

    #[test]
    fn visible_ledge_is_computed_for_normal_window() {
        let bounds = sample_bounds();
        let candidates = [RawWindowCandidate {
            hwnd_id: 101,
            rect: RECT {
                left: 200,
                top: 300,
                right: 900,
                bottom: 800,
            },
            is_maximized: false,
            can_be_ledge: true,
        }];
        let ledges = compute_visible_ledges(&candidates, 60, bounds);
        assert_eq!(
            ledges,
            vec![WindowLedge {
                hwnd_id: 101,
                left: 200,
                right: 900,
                top_y: 300,
                ground_y: 240,
            }]
        );
    }

    #[test]
    fn maximized_front_window_occludes_windows_behind_it() {
        let bounds = sample_bounds();
        let candidates = [
            RawWindowCandidate {
                hwnd_id: 1,
                rect: RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1032,
                },
                is_maximized: true,
                can_be_ledge: true,
            },
            RawWindowCandidate {
                hwnd_id: 2,
                rect: RECT {
                    left: 300,
                    top: 400,
                    right: 800,
                    bottom: 700,
                },
                is_maximized: false,
                can_be_ledge: true,
            },
        ];
        let ledges = compute_visible_ledges(&candidates, 60, bounds);
        assert!(ledges.is_empty());
    }

    #[test]
    fn front_window_splits_partially_occluded_back_ledge() {
        let bounds = sample_bounds();
        let candidates = [
            RawWindowCandidate {
                hwnd_id: 10,
                rect: RECT {
                    left: 400,
                    top: 200,
                    right: 600,
                    bottom: 600,
                },
                is_maximized: false,
                can_be_ledge: true,
            },
            RawWindowCandidate {
                hwnd_id: 20,
                rect: RECT {
                    left: 100,
                    top: 350,
                    right: 900,
                    bottom: 700,
                },
                is_maximized: false,
                can_be_ledge: true,
            },
        ];
        let ledges = compute_visible_ledges(&candidates, 60, bounds);
        assert_eq!(ledges.len(), 3);
        assert_eq!(ledges[0].hwnd_id, 10);
        assert_eq!((ledges[1].hwnd_id, ledges[1].left, ledges[1].right), (20, 100, 400));
        assert_eq!((ledges[2].hwnd_id, ledges[2].left, ledges[2].right), (20, 600, 900));
    }
}
