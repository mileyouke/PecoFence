//! 桌面图钉照片: photos pinned to the desktop as white-bordered paper under a pin.
//! Independent of fences and themes: one layered window per photo, static bitmap
//! composed once per change (no animation, no per-frame work). The white border is
//! the same width on all four sides. Drag moves, wheel resizes, right-click menu
//! rotates / deletes / opens the original; edits persist through the command queue.

use super::App;
use crate::commands::{Command, CommandQueue};
use pecofence_core::model::PinnedPhoto;
use pecofence_platform::layered::LayeredImage;
use pecofence_platform::tray::PopupMenu;
use pecofence_platform::window::{self, ClassOptions, Window, WindowBuilder, WindowClass, ZOrder};
use pecofence_platform::{HWND, msg, wallpaper};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use uuid::Uuid;

const CLASS: &str = "PecoFence.PinnedPhoto";
const MENU_ROTATE_LEFT: u32 = 1;
const MENU_ROTATE_RIGHT: u32 = 2;
const MENU_ROTATE_RESET: u32 = 3;
const MENU_OPEN: u32 = 4;
const MENU_DELETE: u32 = 5;

/// One photo's runtime state, shared with its window handler.
struct PinState {
    photo: PinnedPhoto,
    /// Decoded source (premultiplied BGRA), cached; downsampled once.
    image: Option<wallpaper::DecodedImage>,
    /// Pointer offset inside the window while dragging (screen px).
    drag: Option<(i32, i32)>,
    moved: bool,
}

pub struct PinnedPhotos {
    class: Option<WindowClass>,
    windows: HashMap<Uuid, Window>,
}

impl Default for PinnedPhotos {
    fn default() -> Self {
        Self {
            class: None,
            windows: HashMap::new(),
        }
    }
}

/// Composes the paper bitmap: equal white border on all sides, the photo inside,
/// the whole sheet rotated by `rotation` degrees, a soft shadow under it and a
/// red pin at the top centre. Returns (width, height, premultiplied BGRA).
fn compose(photo: &PinnedPhoto, image: &wallpaper::DecodedImage, dpi: u32) -> (i32, i32, Vec<u8>) {
    let scale = dpi.max(96) as f32 / 96.0;
    let paper_w = (photo.width * scale).round().max(40.0);
    let border = (paper_w * 0.045).clamp(6.0, 28.0);
    let inner_w = paper_w - border * 2.0;
    let inner_h = inner_w * image.height as f32 / image.width.max(1) as f32;
    let paper_h = inner_h + border * 2.0;
    let rad = photo.rotation.to_radians();
    let (sin, cos) = (rad.sin().abs(), rad.cos().abs());
    let pad = 18.0 * scale; // shadow room
    let out_w = (paper_w * cos + paper_h * sin + pad * 2.0).ceil() as i32;
    let out_h = (paper_w * sin + paper_h * cos + pad * 2.0).ceil() as i32;
    let mut bgra = vec![0u8; (out_w * out_h * 4) as usize];
    let (cx, cy) = (out_w as f32 / 2.0, out_h as f32 / 2.0);
    let (s, c) = (rad.sin(), rad.cos());
    let sample = |x: f32, y: f32| -> [u8; 4] {
        // Inverse-rotate into paper space.
        let (dx, dy) = (x - cx, y - cy);
        let px = dx * c + dy * s + paper_w / 2.0;
        let py = -dx * s + dy * c + paper_h / 2.0;
        if !(0.0..paper_w).contains(&px) || !(0.0..paper_h).contains(&py) {
            // Shadow: the paper shape shifted down, blurred by distance falloff.
            let sx = px;
            let sy = py - 6.0 * scale;
            let d = (-sx).max(sx - paper_w).max(-sy).max(sy - paper_h);
            if d < 12.0 * scale {
                let a = (70.0 * (1.0 - d.max(0.0) / (12.0 * scale))) as u8;
                return [0, 0, 0, a];
            }
            return [0, 0, 0, 0];
        }
        let (ix, iy) = (px - border, py - border);
        if !(0.0..inner_w).contains(&ix) || !(0.0..inner_h).contains(&iy) {
            return [255, 255, 255, 255]; // white border, equal on all sides
        }
        let u = (ix / inner_w * image.width as f32) as u32;
        let v = (iy / inner_h * image.height as f32) as u32;
        let i = ((v.min(image.height - 1) * image.width + u.min(image.width - 1)) * 4) as usize;
        let mut px4 = [
            image.bgra[i],
            image.bgra[i + 1],
            image.bgra[i + 2],
            image.bgra[i + 3],
        ];
        if px4[3] < 255 {
            // Composite translucent source pixels over the white paper.
            let a = px4[3] as u32;
            for ch in px4.iter_mut().take(3) {
                *ch = (*ch as u32 + 255 * (255 - a) / 255).min(255) as u8;
            }
            px4[3] = 255;
        }
        px4
    };
    for y in 0..out_h {
        for x in 0..out_w {
            let p = sample(x as f32, y as f32);
            let i = ((y * out_w + x) * 4) as usize;
            bgra[i..i + 4].copy_from_slice(&p);
        }
    }
    // Pin at the paper's top centre, in output space.
    let pin_r = 9.0 * scale;
    let (lx, ly) = (0.0, -paper_h / 2.0 + border * 0.6);
    let pin_x = cx + lx * c - ly * s;
    let pin_y = cy + lx * s + ly * c;
    for y in 0..out_h {
        for x in 0..out_w {
            let (dx, dy) = (x as f32 - pin_x, y as f32 - pin_y);
            let d = (dx * dx + dy * dy).sqrt();
            if d <= pin_r {
                let t = d / pin_r;
                let hi = ((dx + pin_r * 0.35).powi(2) + (dy + pin_r * 0.35).powi(2)).sqrt()
                    < pin_r * 0.35;
                let (r, g, b) = if hi {
                    (255, 190, 190)
                } else {
                    (
                        (225.0 - 75.0 * t) as u8,
                        (45.0 - 25.0 * t) as u8,
                        (55.0 - 25.0 * t) as u8,
                    )
                };
                let i = ((y * out_w + x) * 4) as usize;
                bgra[i..i + 4].copy_from_slice(&[b, g, r, 255]);
            }
        }
    }
    (out_w, out_h, bgra)
}

fn present(hwnd: HWND, state: &PinState) {
    let Some(image) = &state.image else { return };
    let dpi = window::dpi_of(hwnd);
    let (w, h, bgra) = compose(&state.photo, image, dpi);
    let scale = dpi.max(96) as f32 / 96.0;
    let x = (state.photo.x * scale).round() as i32;
    let y = (state.photo.y * scale).round() as i32;
    if let Ok(img) = LayeredImage::new(w, h, &bgra)
        && let Err(e) = img.present(hwnd, x, y, 255)
    {
        tracing::warn!(error = %e, "pinned photo present failed");
    }
}

impl PinnedPhotos {
    /// Makes windows match `photos`: creates new ones, drops removed ones.
    pub fn sync(&mut self, photos: &[PinnedPhoto], queue: &CommandQueue) {
        let wanted: Vec<Uuid> = photos.iter().map(|p| p.id).collect();
        self.windows.retain(|id, _| wanted.contains(id));
        for photo in photos {
            if self.windows.contains_key(&photo.id) {
                continue;
            }
            match self.create(photo.clone(), queue.clone()) {
                Ok(win) => {
                    win.show_no_activate();
                    let _ = win.set_bounds_z(
                        0,
                        0,
                        0,
                        0,
                        ZOrder::Bottom,
                        window::swp::NOMOVE | window::swp::NOSIZE,
                    );
                    self.windows.insert(photo.id, win);
                }
                Err(e) => {
                    tracing::warn!(error = %e, path = %photo.path.display(), "pinned photo window failed")
                }
            }
        }
    }

    fn create(&mut self, photo: PinnedPhoto, queue: CommandQueue) -> windows_core::Result<Window> {
        if self.class.is_none() {
            self.class = Some(WindowClass::register(
                CLASS,
                ClassOptions {
                    double_clicks: true,
                    background: None,
                },
            )?);
        }
        let image = wallpaper::decode_scaled(&photo.path, 1600, 1600).ok();
        if image.is_none() {
            tracing::warn!(path = %photo.path.display(), "pinned photo image unreadable");
        }
        let state = Rc::new(RefCell::new(PinState {
            photo,
            image,
            drag: None,
            moved: false,
        }));
        let handler_state = state.clone();
        let win = WindowBuilder::new(self.class.as_ref().expect("class registered"))
            .title("图钉照片")
            .style(window::style::POPUP)
            .ex_style(
                window::style::EX_LAYERED
                    | window::style::EX_TOOLWINDOW
                    | window::style::EX_NOACTIVATE,
            )
            .bounds(0, 0, 10, 10)
            .create(Box::new(move |hwnd, message, wparam, lparam| {
                handle(hwnd, message, wparam, lparam, &handler_state, &queue)
            }))?;
        present(win.hwnd(), &state.borrow());
        Ok(win)
    }
}

fn handle(
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
    state: &Rc<RefCell<PinState>>,
    queue: &CommandQueue,
) -> Option<isize> {
    match message {
        msg::WM_LBUTTONDOWN => {
            let cursor = window::cursor_pos();
            let rect = window::window_rect_of(hwnd);
            let mut st = state.borrow_mut();
            st.drag = Some((cursor.x - rect.left, cursor.y - rect.top));
            st.moved = false;
            drop(st);
            window::set_capture(hwnd);
            Some(0)
        }
        msg::WM_MOUSEMOVE => {
            let offset = state.borrow().drag;
            if let Some((ox, oy)) = offset {
                let cursor = window::cursor_pos();
                let rect = window::window_rect_of(hwnd);
                let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
                let _ = window::set_bounds(hwnd, cursor.x - ox, cursor.y - oy, w, h);
                state.borrow_mut().moved = true;
            }
            Some(0)
        }
        msg::WM_LBUTTONUP => {
            let mut st = state.borrow_mut();
            if st.drag.take().is_some() {
                drop(st);
                window::release_capture();
                let rect = window::window_rect_of(hwnd);
                let dpi = window::dpi_of(hwnd).max(96) as f32 / 96.0;
                let mut st = state.borrow_mut();
                st.photo.x = rect.left as f32 / dpi;
                st.photo.y = rect.top as f32 / dpi;
                if st.moved {
                    queue.push(Command::PinnedPhotoChanged(st.photo.clone()));
                }
            }
            Some(0)
        }
        msg::WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as u16 as i16) as f32;
            let mut st = state.borrow_mut();
            st.photo.width *= 1.0 + delta / 1200.0;
            st.photo.clamp();
            let photo = st.photo.clone();
            present(hwnd, &st);
            drop(st);
            queue.push(Command::PinnedPhotoChanged(photo));
            Some(0)
        }
        msg::WM_RBUTTONUP => {
            let cursor = window::cursor_pos();
            let menu = PopupMenu::new();
            menu.item(
                MENU_ROTATE_LEFT,
                pecofence_core::i18n::text("向左转一点"),
                false,
                false,
            )
            .item(
                MENU_ROTATE_RIGHT,
                pecofence_core::i18n::text("向右转一点"),
                false,
                false,
            )
            .item(
                MENU_ROTATE_RESET,
                pecofence_core::i18n::text("摆正"),
                false,
                false,
            )
            .separator()
            .item(
                MENU_OPEN,
                pecofence_core::i18n::text("打开原图"),
                false,
                false,
            )
            .separator()
            .item(
                MENU_DELETE,
                pecofence_core::i18n::text("取下这张照片"),
                false,
                false,
            );
            menu.windows_11_look();
            let cmd = menu.show(hwnd, cursor.x, cursor.y);
            match cmd {
                MENU_ROTATE_LEFT | MENU_ROTATE_RIGHT | MENU_ROTATE_RESET => {
                    let mut st = state.borrow_mut();
                    st.photo.rotation = match cmd {
                        MENU_ROTATE_LEFT => st.photo.rotation - 2.0,
                        MENU_ROTATE_RIGHT => st.photo.rotation + 2.0,
                        _ => 0.0,
                    };
                    st.photo.clamp();
                    let photo = st.photo.clone();
                    present(hwnd, &st);
                    drop(st);
                    queue.push(Command::PinnedPhotoChanged(photo));
                }
                MENU_OPEN => {
                    let path = state.borrow().photo.path.clone();
                    let _ = pecofence_platform::shell::shell_execute(&path, None, Some(hwnd));
                }
                MENU_DELETE => {
                    queue.push(Command::PinnedPhotoRemoved(state.borrow().photo.id));
                }
                _ => {}
            }
            Some(0)
        }
        msg::WM_LBUTTONDBLCLK => {
            let path = state.borrow().photo.path.clone();
            let _ = pecofence_platform::shell::shell_execute(&path, None, Some(hwnd));
            Some(0)
        }
        _ => {
            let _ = lparam;
            None
        }
    }
}

impl App {
    /// Tray entry 「贴一张图钉照片…」: pick an image, copy it into the config
    /// folder's `pinned/` (so deleting the original keeps the photo), pin it.
    pub(super) fn add_pinned_photo(&mut self, x: i32, y: i32) {
        let title = pecofence_core::i18n::text("贴一张图钉照片…");
        let picked = pecofence_platform::filedialog::open_file_of(
            Some(self.control.hwnd()),
            title,
            "*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.webp",
        );
        let Ok(Some(source)) = picked else { return };
        let dir = self.state.config_dir().join("pinned");
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "photo.png".into());
        let mut dest = dir.join(&name);
        let mut n = 1;
        while dest.exists() {
            let stem = source
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let ext = source
                .extension()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            dest = dir.join(format!("{stem}-{n}.{ext}"));
            n += 1;
        }
        if let Err(e) = std::fs::copy(&source, &dest) {
            tracing::warn!(error = %e, "pinned photo copy failed");
            return;
        }
        let dpi = self.control.dpi().max(96) as f32 / 96.0;
        let photo = PinnedPhoto::new(
            dest,
            x as f32 / dpi - 130.0,
            (y as f32 / dpi - 340.0).max(20.0),
        );
        self.state.config.pinned_photos.push(photo);
        self.state.mark_dirty();
        self.sync_pinned_photos();
    }

    pub(super) fn sync_pinned_photos(&mut self) {
        let photos = self.state.config.pinned_photos.clone();
        let queue = self.queue.clone();
        self.pinned.sync(&photos, &queue);
    }
}
