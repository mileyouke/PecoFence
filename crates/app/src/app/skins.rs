//! 皮肤主题包 (小智桌面式美化): built-in skin packs — frame pictures per fence, a title
//! ornament, colours, and (整套 mode) a wallpaper. Pictures are embedded, written out to the
//! configuration folder once, decoded once and cached; drawing only uploads by key.

use super::skins_assets_1::*;
use super::skins_assets_2::*;
use super::skins_assets_3::*;
use super::skins_assets_4::*;
use super::skins_assets_5::*;
use super::skins_assets_6::*;
use super::skins_assets_7::*;
use super::skins_assets_8::*;
use super::skins_assets_9::*;
use super::skins_assets_10::*;
use super::skins_assets_11::*;
use super::skins_assets_12::*;
use super::skins_assets_13::*;
use super::skins_assets_14::*;
use super::skins_assets_15::*;
use super::skins_assets_16::*;
use super::skins_assets_17::*;
use super::skins_assets_18::*;
use super::skins_assets_19::*;
use super::skins_assets_20::*;
use super::skins_assets_21::*;
use super::skins_assets_22::*;
use super::skins_assets_23::*;
use super::skins_assets_24::*;
use super::*;
use crate::fence_window::SkinImages;

pub struct SkinPack {
    pub id: &'static str,
    pub name: &'static str,
    pub border: [u8; 3],
    pub theme_json: String,
    pub frames: &'static [&'static str],
    pub ornament: &'static str,
    pub wallpaper: Option<&'static str>,
}

const LAVENDER_FRAMES: &[&str] = &[
    LAVENDER_FRAME0,
    LAVENDER_FRAME1,
    LAVENDER_FRAME2,
    LAVENDER_FRAME3,
    LAVENDER_FRAME4,
    LAVENDER_FRAME5,
    LAVENDER_FRAME6,
    LAVENDER_FRAME7,
];
fn lavender() -> SkinPack {
    SkinPack {
        id: "lavender",
        name: "1 薰衣草涂鸦",
        border: [180, 156, 186],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#B49CBA","titleColor":"#4A3560","light":{"tint":"#B49CBA55","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#4A3560","stroke":"#B49CBAAA"},"dark":{"tint":"#B49CBA44","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#B49CBAAA"}}"##.to_string(),
        frames: LAVENDER_FRAMES,
        ornament: LAVENDER_ORNAMENT,
        wallpaper: Some(LAVENDER_PREVIEW_WALLPAPER),
    }
}
const SAGE_FRAMES: &[&str] = &[
    SAGE_FRAME0,
    SAGE_FRAME1,
    SAGE_FRAME2,
    SAGE_FRAME3,
    SAGE_FRAME4,
    SAGE_FRAME5,
    SAGE_FRAME6,
    SAGE_FRAME7,
];
fn sage() -> SkinPack {
    SkinPack {
        id: "sage",
        name: "2 鼠尾草花砖",
        border: [157, 179, 128],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#9DB380","titleColor":"#3E4A2E","light":{"tint":"#9DB38055","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#3E4A2E","stroke":"#9DB380AA"},"dark":{"tint":"#9DB38044","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#9DB380AA"}}"##.to_string(),
        frames: SAGE_FRAMES,
        ornament: SAGE_ORNAMENT,
        wallpaper: Some(SAGE_PREVIEW_WALLPAPER),
    }
}
const MISTBLUE_FRAMES: &[&str] = &[MISTBLUE_FRAME0];
fn mistblue() -> SkinPack {
    SkinPack {
        id: "mistblue",
        name: "3 雾蓝小角色",
        border: [143, 176, 196],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#8FB0C4","titleColor":"#2E4A5E","light":{"tint":"#8FB0C455","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#2E4A5E","stroke":"#8FB0C4AA"},"dark":{"tint":"#8FB0C444","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#8FB0C4AA"}}"##.to_string(),
        frames: MISTBLUE_FRAMES,
        ornament: MISTBLUE_ORNAMENT,
        wallpaper: Some(MISTBLUE_PREVIEW_WALLPAPER),
    }
}
const FISH_FRAMES: &[&str] = &[FISH_FRAME0];
fn fish() -> SkinPack {
    SkinPack {
        id: "fish",
        name: "4 奶油黄小鱼",
        border: [232, 200, 106],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#E8C86A","titleColor":"#6B5518","light":{"tint":"#E8C86A55","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#6B5518","stroke":"#E8C86AAA"},"dark":{"tint":"#E8C86A44","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#E8C86AAA"}}"##.to_string(),
        frames: FISH_FRAMES,
        ornament: FISH_ORNAMENT,
        wallpaper: Some(FISH_PREVIEW_WALLPAPER),
    }
}
const PINKHOUSE_FRAMES: &[&str] = &[PINKHOUSE_FRAME0];
fn pinkhouse() -> SkinPack {
    SkinPack {
        id: "pinkhouse",
        name: "5 粉色小屋",
        border: [229, 107, 156],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#E56B9C","titleColor":"#7A2348","light":{"tint":"#E56B9C55","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#7A2348","stroke":"#E56B9CAA"},"dark":{"tint":"#E56B9C44","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#E56B9CAA"}}"##.to_string(),
        frames: PINKHOUSE_FRAMES,
        ornament: PINKHOUSE_ORNAMENT,
        wallpaper: Some(PINKHOUSE_PREVIEW_WALLPAPER),
    }
}
const BLACKCAT_FRAMES: &[&str] = &[BLACKCAT_FRAME0];
fn blackcat() -> SkinPack {
    SkinPack {
        id: "blackcat",
        name: "6 粉色黑猫小狗",
        border: [232, 160, 184],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#E8A0B8","titleColor":"#6B2E44","light":{"tint":"#E8A0B855","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#6B2E44","stroke":"#E8A0B8AA"},"dark":{"tint":"#E8A0B844","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#E8A0B8AA"}}"##.to_string(),
        frames: BLACKCAT_FRAMES,
        ornament: BLACKCAT_ORNAMENT,
        wallpaper: Some(BLACKCAT_PREVIEW_WALLPAPER),
    }
}
const TICKET_FRAMES: &[&str] = &[TICKET_FRAME0];
fn ticket() -> SkinPack {
    SkinPack {
        id: "ticket",
        name: "7 玫粉票据",
        border: [232, 67, 147],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#E84393","titleColor":"#7A1450","light":{"tint":"#E8439355","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#7A1450","stroke":"#E84393AA"},"dark":{"tint":"#E8439344","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#E84393AA"}}"##.to_string(),
        frames: TICKET_FRAMES,
        ornament: TICKET_ORNAMENT,
        wallpaper: Some(TICKET_PREVIEW_WALLPAPER),
    }
}
const AUTUMNCAT_FRAMES: &[&str] = &[AUTUMNCAT_FRAME0];
fn autumncat() -> SkinPack {
    SkinPack {
        id: "autumncat",
        name: "8 秋日窗边猫",
        border: [138, 154, 122],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#8A9A7A","titleColor":"#3E4A34","light":{"tint":"#8A9A7A55","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#3E4A34","stroke":"#8A9A7AAA"},"dark":{"tint":"#8A9A7A44","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#8A9A7AAA"}}"##.to_string(),
        frames: AUTUMNCAT_FRAMES,
        ornament: AUTUMNCAT_ORNAMENT,
        wallpaper: Some(AUTUMNCAT_PREVIEW_WALLPAPER),
    }
}
const ORCHID_FRAMES: &[&str] = &[ORCHID_FRAME0, ORCHID_FRAME1, ORCHID_FRAME2];
fn orchid() -> SkinPack {
    SkinPack {
        id: "orchid",
        name: "10 粉绿油画",
        border: [168, 196, 160],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#A8C4A0","titleColor":"#3A5A34","light":{"tint":"#A8C4A055","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#3A5A34","stroke":"#A8C4A0AA"},"dark":{"tint":"#A8C4A044","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#A8C4A0AA"}}"##.to_string(),
        frames: ORCHID_FRAMES,
        ornament: ORCHID_ORNAMENT,
        wallpaper: Some(ORCHID_PREVIEW_WALLPAPER),
    }
}
const POPCAT_FRAMES: &[&str] = &[
    POPCAT_FRAME0,
    POPCAT_FRAME1,
    POPCAT_FRAME2,
    POPCAT_FRAME3,
    POPCAT_FRAME4,
];
fn popcat() -> SkinPack {
    SkinPack {
        id: "popcat",
        name: "11 撞色黑猫",
        border: [232, 67, 147],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#E84393","titleColor":"#333333","light":{"tint":"#E8439355","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#333333","stroke":"#E84393AA"},"dark":{"tint":"#E8439344","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#E84393AA"}}"##.to_string(),
        frames: POPCAT_FRAMES,
        ornament: POPCAT_ORNAMENT,
        wallpaper: Some(POPCAT_PREVIEW_WALLPAPER),
    }
}
const ANIMALS_FRAMES: &[&str] = &[
    ANIMALS_FRAME0,
    ANIMALS_FRAME1,
    ANIMALS_FRAME2,
    ANIMALS_FRAME3,
];
fn animals() -> SkinPack {
    SkinPack {
        id: "animals",
        name: "12 小动物底边框",
        border: [122, 176, 216],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#7AB0D8","titleColor":"#2E4A6B","light":{"tint":"#7AB0D855","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#2E4A6B","stroke":"#7AB0D8AA"},"dark":{"tint":"#7AB0D844","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#7AB0D8AA"}}"##.to_string(),
        frames: ANIMALS_FRAMES,
        ornament: ANIMALS_ORNAMENT,
        wallpaper: Some(ANIMALS_PREVIEW_WALLPAPER),
    }
}
const CACTUS_FRAMES: &[&str] = &[CACTUS_FRAME0, CACTUS_FRAME1, CACTUS_FRAME2, CACTUS_FRAME3];
fn cactus() -> SkinPack {
    SkinPack {
        id: "cactus",
        name: "13 奶油黄绿仙人掌",
        border: [168, 196, 138],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#A8C48A","titleColor":"#44582E","light":{"tint":"#A8C48A55","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#44582E","stroke":"#A8C48AAA"},"dark":{"tint":"#A8C48A44","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#A8C48AAA"}}"##.to_string(),
        frames: CACTUS_FRAMES,
        ornament: CACTUS_ORNAMENT,
        wallpaper: Some(CACTUS_PREVIEW_WALLPAPER),
    }
}
const AUTUMN_FRAMES: &[&str] = &[
    AUTUMN_FRAME0,
    AUTUMN_FRAME1,
    AUTUMN_FRAME2,
    AUTUMN_FRAME3,
    AUTUMN_FRAME4,
];
fn autumn() -> SkinPack {
    SkinPack {
        id: "autumn",
        name: "14 秋日暖橙小角色",
        border: [216, 138, 74],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#D88A4A","titleColor":"#6B3A14","light":{"tint":"#D88A4A55","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#6B3A14","stroke":"#D88A4AAA"},"dark":{"tint":"#D88A4A44","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#D88A4AAA"}}"##.to_string(),
        frames: AUTUMN_FRAMES,
        ornament: AUTUMN_ORNAMENT,
        wallpaper: Some(AUTUMN_PREVIEW_WALLPAPER),
    }
}
const FABRIC_FRAMES: &[&str] = &[
    FABRIC_FRAME0,
    FABRIC_FRAME1,
    FABRIC_FRAME2,
    FABRIC_FRAME3,
    FABRIC_FRAME4,
    FABRIC_FRAME5,
    FABRIC_FRAME6,
    FABRIC_FRAME7,
];
fn fabric() -> SkinPack {
    SkinPack {
        id: "fabric",
        name: "15 布纹格纹",
        border: [196, 168, 184],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#C4A8B8","titleColor":"#5E4454","light":{"tint":"#C4A8B855","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#5E4454","stroke":"#C4A8B8AA"},"dark":{"tint":"#C4A8B844","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#C4A8B8AA"}}"##.to_string(),
        frames: FABRIC_FRAMES,
        ornament: FABRIC_ORNAMENT,
        wallpaper: Some(FABRIC_PREVIEW_WALLPAPER),
    }
}
/// 边框样式库: a single frame style applied over any skin (9 深蓝海浪猫 lives here,
/// not in the theme list, as the user decided).
pub fn border_pack(id: &str) -> Option<SkinPack> {
    match id {
        "wavecat" => Some(SkinPack {
            id: "wavecat",
            name: "9 深蓝海浪猫",
            border: [0x2E, 0x5A, 0x8A],
            theme_json: String::new(),
            frames: &[WAVECAT_FRAME0],
            ornament: WAVECAT_ORNAMENT,
            wallpaper: None,
        }),
        _ => None,
    }
}
pub fn skin_pack(id: &str) -> Option<SkinPack> {
    Some(match id {
        "lavender" => lavender(),
        "sage" => sage(),
        "mistblue" => mistblue(),
        "fish" => fish(),
        "pinkhouse" => pinkhouse(),
        "blackcat" => blackcat(),
        "ticket" => ticket(),
        "autumncat" => autumncat(),
        "orchid" => orchid(),
        "popcat" => popcat(),
        "animals" => animals(),
        "cactus" => cactus(),
        "autumn" => autumn(),
        "fabric" => fabric(),
        _ => return None,
    })
}

/// Write the pack's pictures into `<config>/skins/` (once, by size) and decode them.
pub(super) fn load_skin_images(state: &AppState, pack: &SkinPack) -> Option<SkinImages> {
    let dir = state.config_dir().join("skins");
    std::fs::create_dir_all(&dir).ok()?;
    let decode = |name: &str, encoded: &str, max: u32| -> Option<(String, Image)> {
        let path = dir.join(name);
        let bytes = base64_decode(encoded)?;
        let stale = std::fs::metadata(&path).map_or(true, |m| m.len() != bytes.len() as u64);
        if stale {
            std::fs::write(&path, &bytes).ok()?;
        }
        let decoded = pecofence_platform::wallpaper::decode_scaled(&path, max, max).ok()?;
        Some((
            format!("skin:{}:{name}", pack.id),
            Image {
                width: decoded.width,
                height: decoded.height,
                bgra: decoded.bgra,
            },
        ))
    };
    let frames: Vec<_> = pack
        .frames
        .iter()
        .enumerate()
        .filter_map(|(i, b)| decode(&format!("{}-frame{i}.jpg", pack.id), b, 1600))
        .collect();
    if frames.is_empty() {
        return None;
    }
    let ornament = decode(&format!("{}-ornament.jpg", pack.id), pack.ornament, 160)
        .map(|(key, image)| (key, center_square(image)));
    Some(SkinImages {
        border: pack.border,
        frames,
        ornament,
    })
}

/// The wallpaper file for 整套 mode, written out once.
pub(super) fn skin_wallpaper_path(state: &AppState, pack: &SkinPack) -> Option<PathBuf> {
    let bytes = base64_decode(pack.wallpaper?)?;
    let dir = state.config_dir().join("skins");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{}-preview-wallpaper.jpg", pack.id));
    let stale = std::fs::metadata(&path).map_or(true, |m| m.len() != bytes.len() as u64);
    if stale {
        std::fs::write(&path, &bytes).ok()?;
    }
    Some(path)
}

impl App {
    /// Apply the chosen skin pack (or clear it): pictures into the shared Behavior,
    /// 整套 wallpaper set with the user's own backed up, 只换框 restores it.
    pub(super) fn apply_skin(&mut self, rearrange: bool) {
        let settings = &self.state.config.settings;
        let pack = settings
            .border_style
            .as_deref()
            .and_then(border_pack)
            .or_else(|| settings.skin_theme.as_deref().and_then(skin_pack));
        let full = settings.skin_mode == pecofence_core::SkinMode::Full;
        if let Some(pack) = &pack {
            tracing::info!(skin = pack.name, full, "applying skin pack");
        }
        let images = pack
            .as_ref()
            .and_then(|p| load_skin_images(&self.state, p))
            .map(Rc::new);
        *self.ctx.behavior.skin.borrow_mut() = images;
        self.ctx.behavior.skin_slots.borrow_mut().clear();
        self.ctx
            .behavior
            .border_width
            .set(self.state.config.settings.border_width);
        self.ctx
            .behavior
            .bg_depth
            .set(self.state.config.settings.bg_depth);
        self.ctx
            .behavior
            .title_ornament
            .set(self.state.config.settings.title_ornament == pecofence_core::TitleOrnament::Skin);
        // Wallpaper: only a skin with its own picture in 整套 mode replaces it.
        let want = if full {
            pack.as_ref().map(|p| {
                skin_wallpaper_path(&self.state, p)
                    .map(|path| (Some(path), [255, 255, 255]))
                    .unwrap_or_else(|| {
                        // No picture in this pack: 整套 still changes the background,
                        // to a pale tint of the pack colour (12/15 preview design).
                        let tint = p.border.map(|c| (u16::from(c) + 2 * 255) / 3);
                        (None, tint.map(|c| c as u8))
                    })
            })
        } else {
            None
        };
        match want {
            Some((path, background)) => {
                if self.state.config.settings.skin_wallpaper_backup.is_none()
                    && let Ok(snapshot) = wallpaper::query()
                {
                    let already = path.as_ref().is_some_and(|path| {
                        snapshot
                            .monitors
                            .iter()
                            .all(|m| m.path.as_deref() == Some(path.as_path()))
                    });
                    if !already {
                        self.state.config.settings.skin_wallpaper_backup =
                            Some(pecofence_core::SkinWallpaperBackup {
                                position: format!("{:?}", snapshot.position),
                                background: snapshot.background,
                                monitors: snapshot
                                    .monitors
                                    .iter()
                                    .map(|m| pecofence_core::SkinWallpaperMonitor {
                                        monitor_id: m.monitor_id.clone(),
                                        path: m
                                            .path
                                            .as_ref()
                                            .map(|p| p.to_string_lossy().into_owned()),
                                    })
                                    .collect(),
                            });
                        self.state.mark_dirty();
                        self.schedule_save();
                    }
                }
                if let Ok(snapshot) = wallpaper::query() {
                    let monitors: Vec<_> = snapshot
                        .monitors
                        .iter()
                        .map(|m| (m.monitor_id.clone(), path.clone()))
                        .collect();
                    if let Err(error) = wallpaper::set_wallpapers(&monitors, background) {
                        tracing::warn!(%error, "整套 wallpaper not set");
                    }
                }
            }
            None => {
                if let Some(backup) = self.state.config.settings.skin_wallpaper_backup.take() {
                    // Respect a wallpaper the user changed by hand meanwhile: only
                    // restore when the current picture is still a skin file.
                    let current = wallpaper::query().ok();
                    let still_skin = current.as_ref().is_some_and(|s| {
                        s.monitors.iter().all(|m| match &m.path {
                            None => true,
                            Some(p) => {
                                p.to_string_lossy().contains("skins")
                                    && p.to_string_lossy().contains("-wallpaper")
                            }
                        })
                    });
                    if still_skin {
                        let monitors: Vec<_> = backup
                            .monitors
                            .iter()
                            .map(|m| (m.monitor_id.clone(), m.path.clone().map(PathBuf::from)))
                            .collect();
                        if let Err(error) = wallpaper::set_wallpapers(&monitors, backup.background)
                        {
                            tracing::warn!(%error, "wallpaper restore failed");
                        }
                    }
                    self.state.mark_dirty();
                    self.schedule_save();
                }
            }
        }
        if rearrange
            && let Some(pack) = &pack
            && let Some(strips) = preview_layout(pack.id, full)
            && let Some(area) = self.state.work_areas.first().cloned()
        {
            // 与预览一模一样: the eight named fences take the preview strips' places
            // (rolled up), scaled from the 1920x1080 preview canvas to the work area.
            let sx = (area.right - area.left) as f32 / 1920.0;
            let sy = (area.bottom - area.top) as f32 / 1080.0;
            let targets: Vec<_> = strips
                .iter()
                .filter_map(|(name, x, y, w, h)| {
                    let fence = self.state.fences().iter().find(|f| f.title == *name)?;
                    Some((
                        fence.id,
                        RECT {
                            left: area.left + (x * sx).round() as i32,
                            top: area.top + (y * sy).round() as i32,
                            right: area.left + ((x + w) * sx).round() as i32,
                            bottom: area.top + ((y + h) * sy).round() as i32,
                        },
                        self.state.fence_expanded_px(fence),
                    ))
                })
                .collect();
            if !targets.is_empty() {
                for (id, rect, expanded) in targets {
                    self.state
                        .set_fence_bounds(id, rect, true, expanded, false, false);
                }
                self.relayout_from_state();
                self.state.mark_dirty();
                self.schedule_save();
            }
        }
        for w in self.fences.values() {
            w.redraw();
        }
    }
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut table = [255u8; 256];
    for (i, c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .iter()
        .enumerate()
    {
        table[*c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0;
    for &c in text.as_bytes() {
        if c == b'=' {
            break;
        }
        let v = table[c as usize];
        if v == 255 {
            return None;
        }
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

/// The ornament pictures are scene crops; squeezed whole into the 20px title slot they
/// read as garbled stripes. Centre-crop to a square so the subject fills the slot.
fn center_square(image: Image) -> Image {
    let side = image.width.min(image.height);
    if side == 0 || side == image.width && side == image.height {
        return image;
    }
    let (x0, y0) = ((image.width - side) / 2, (image.height - side) / 2);
    let mut bgra = Vec::with_capacity((side * side * 4) as usize);
    for y in y0..y0 + side {
        let row = ((y * image.width + x0) * 4) as usize;
        bgra.extend_from_slice(&image.bgra[row..row + (side * 4) as usize]);
    }
    Image {
        width: side,
        height: side,
        bgra,
    }
}
/// Preview strip positions (1920x1080 canvas): 整套 (orig) and 只换框 (frame),
/// parsed from the approved preview pages so the desktop matches them exactly.
pub(super) fn preview_layout(
    id: &str,
    full: bool,
) -> Option<&'static [(&'static str, f32, f32, f32, f32)]> {
    Some(match (id, full) {
        ("lavender", true) => &[
            ("紧跟时代浪潮", 120.0, 118.0, 444.0, 56.0),
            ("亲密小伙伴", 120.0, 200.0, 444.0, 56.0),
            ("好好工作", 120.0, 282.0, 444.0, 56.0),
            ("硕果累累", 120.0, 364.0, 444.0, 56.0),
            ("论富豪的自我修养", 1280.0, 118.0, 520.0, 56.0),
            ("playplayplay", 1280.0, 200.0, 520.0, 56.0),
            ("文件夹", 1280.0, 590.0, 520.0, 56.0),
            ("文档", 1280.0, 672.0, 520.0, 56.0),
        ],
        ("lavender", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("sage", true) => &[
            ("紧跟时代浪潮", 138.0, 130.0, 444.0, 56.0),
            ("亲密小伙伴", 138.0, 212.0, 444.0, 56.0),
            ("好好工作", 138.0, 294.0, 444.0, 56.0),
            ("硕果累累", 676.0, 286.0, 444.0, 56.0),
            ("论富豪的自我修养", 676.0, 368.0, 444.0, 56.0),
            ("playplayplay", 676.0, 450.0, 444.0, 56.0),
            ("文件夹", 1214.0, 286.0, 568.0, 56.0),
            ("文档", 1214.0, 674.0, 568.0, 56.0),
        ],
        ("sage", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("mistblue", true) => &[
            ("紧跟时代浪潮", 138.0, 130.0, 444.0, 56.0),
            ("亲密小伙伴", 138.0, 212.0, 444.0, 56.0),
            ("好好工作", 138.0, 294.0, 444.0, 56.0),
            ("硕果累累", 676.0, 130.0, 1106.0, 56.0),
            ("论富豪的自我修养", 676.0, 212.0, 1106.0, 56.0),
            ("playplayplay", 676.0, 294.0, 1106.0, 56.0),
            ("文件夹", 676.0, 602.0, 509.0, 56.0),
            ("文档", 1273.0, 602.0, 509.0, 56.0),
        ],
        ("mistblue", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("fish", true) => &[
            ("紧跟时代浪潮", 138.0, 130.0, 444.0, 56.0),
            ("亲密小伙伴", 138.0, 212.0, 444.0, 56.0),
            ("好好工作", 138.0, 294.0, 444.0, 56.0),
            ("硕果累累", 1214.0, 130.0, 568.0, 56.0),
            ("论富豪的自我修养", 1214.0, 212.0, 568.0, 56.0),
            ("playplayplay", 1214.0, 602.0, 568.0, 56.0),
            ("文件夹", 1214.0, 684.0, 568.0, 56.0),
            ("文档", 1214.0, 766.0, 568.0, 56.0),
        ],
        ("fish", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("pinkhouse", true) => &[
            ("紧跟时代浪潮", 138.0, 130.0, 404.0, 56.0),
            ("亲密小伙伴", 138.0, 212.0, 404.0, 56.0),
            ("好好工作", 138.0, 294.0, 404.0, 56.0),
            ("硕果累累", 1268.0, 130.0, 514.0, 56.0),
            ("论富豪的自我修养", 1268.0, 212.0, 514.0, 56.0),
            ("playplayplay", 1268.0, 294.0, 514.0, 56.0),
            ("文件夹", 1268.0, 682.0, 514.0, 56.0),
            ("文档", 1268.0, 764.0, 514.0, 56.0),
        ],
        ("pinkhouse", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("blackcat", true) => &[
            ("紧跟时代浪潮", 138.0, 130.0, 404.0, 56.0),
            ("亲密小伙伴", 138.0, 212.0, 404.0, 56.0),
            ("好好工作", 138.0, 294.0, 404.0, 56.0),
            ("硕果累累", 630.0, 130.0, 1152.0, 56.0),
            ("论富豪的自我修养", 630.0, 212.0, 1152.0, 56.0),
            ("playplayplay", 630.0, 294.0, 1152.0, 56.0),
            ("文件夹", 630.0, 492.0, 504.0, 56.0),
            ("文档", 630.0, 574.0, 504.0, 56.0),
        ],
        ("blackcat", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("ticket", true) => &[
            ("紧跟时代浪潮", 138.0, 130.0, 464.0, 56.0),
            ("亲密小伙伴", 138.0, 212.0, 464.0, 56.0),
            ("好好工作", 138.0, 588.0, 464.0, 56.0),
            ("硕果累累", 138.0, 670.0, 464.0, 56.0),
            ("论富豪的自我修养", 1318.0, 130.0, 464.0, 56.0),
            ("playplayplay", 1318.0, 212.0, 464.0, 56.0),
            ("文件夹", 1318.0, 588.0, 464.0, 56.0),
            ("文档", 1318.0, 670.0, 464.0, 56.0),
        ],
        ("ticket", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("autumncat", true) => &[
            ("紧跟时代浪潮", 138.0, 130.0, 444.0, 56.0),
            ("亲密小伙伴", 138.0, 212.0, 444.0, 56.0),
            ("好好工作", 138.0, 294.0, 444.0, 56.0),
            ("硕果累累", 1278.0, 130.0, 504.0, 56.0),
            ("论富豪的自我修养", 1278.0, 212.0, 504.0, 56.0),
            ("playplayplay", 1278.0, 294.0, 504.0, 56.0),
            ("文件夹", 1278.0, 588.0, 504.0, 56.0),
            ("文档", 1278.0, 670.0, 504.0, 56.0),
        ],
        ("autumncat", false) => &[
            ("紧跟时代浪潮", 90.0, 90.0, 820.0, 92.0),
            ("亲密小伙伴", 90.0, 240.0, 820.0, 92.0),
            ("好好工作", 90.0, 390.0, 820.0, 92.0),
            ("硕果累累", 90.0, 540.0, 820.0, 92.0),
            ("论富豪的自我修养", 1010.0, 90.0, 820.0, 92.0),
            ("playplayplay", 1010.0, 240.0, 820.0, 92.0),
            ("文件夹", 1010.0, 390.0, 820.0, 92.0),
            ("文档", 1010.0, 540.0, 820.0, 92.0),
        ],
        ("orchid", true) => &[
            ("紧跟时代浪潮", 76.0, 80.0, 480.0, 64.0),
            ("亲密小伙伴", 76.0, 166.0, 480.0, 64.0),
            ("好好工作", 76.0, 580.0, 480.0, 64.0),
            ("硕果累累", 700.0, 580.0, 540.0, 64.0),
            ("论富豪的自我修养", 700.0, 666.0, 540.0, 64.0),
            ("playplayplay", 1384.0, 540.0, 460.0, 64.0),
            ("文件夹", 1384.0, 626.0, 460.0, 64.0),
            ("文档", 1384.0, 80.0, 460.0, 64.0),
        ],
        ("orchid", false) => &[
            ("紧跟时代浪潮", 460.0, 100.0, 620.0, 64.0),
            ("亲密小伙伴", 460.0, 186.0, 620.0, 64.0),
            ("好好工作", 460.0, 272.0, 620.0, 64.0),
            ("硕果累累", 460.0, 358.0, 620.0, 64.0),
            ("论富豪的自我修养", 1160.0, 100.0, 620.0, 64.0),
            ("playplayplay", 1160.0, 186.0, 620.0, 64.0),
            ("文件夹", 1160.0, 272.0, 620.0, 64.0),
            ("文档", 1160.0, 358.0, 620.0, 64.0),
        ],
        ("popcat", true) => &[
            ("紧跟时代浪潮", 60.0, 70.0, 520.0, 64.0),
            ("亲密小伙伴", 60.0, 156.0, 520.0, 64.0),
            ("好好工作", 60.0, 760.0, 520.0, 64.0),
            ("硕果累累", 60.0, 846.0, 520.0, 64.0),
            ("论富豪的自我修养", 1340.0, 70.0, 520.0, 64.0),
            ("playplayplay", 1340.0, 156.0, 520.0, 64.0),
            ("文件夹", 1340.0, 242.0, 520.0, 64.0),
            ("文档", 1340.0, 328.0, 520.0, 64.0),
        ],
        ("popcat", false) => &[
            ("紧跟时代浪潮", 460.0, 100.0, 620.0, 64.0),
            ("亲密小伙伴", 460.0, 186.0, 620.0, 64.0),
            ("好好工作", 460.0, 272.0, 620.0, 64.0),
            ("硕果累累", 460.0, 358.0, 620.0, 64.0),
            ("论富豪的自我修养", 1160.0, 100.0, 620.0, 64.0),
            ("playplayplay", 1160.0, 186.0, 620.0, 64.0),
            ("文件夹", 1160.0, 272.0, 620.0, 64.0),
            ("文档", 1160.0, 358.0, 620.0, 64.0),
        ],
        ("cactus", true) => &[
            ("紧跟时代浪潮", 70.0, 80.0, 500.0, 58.0),
            ("亲密小伙伴", 70.0, 158.0, 500.0, 58.0),
            ("好好工作", 70.0, 236.0, 500.0, 58.0),
            ("硕果累累", 70.0, 314.0, 500.0, 58.0),
            ("论富豪的自我修养", 1470.0, 70.0, 380.0, 58.0),
            ("playplayplay", 1470.0, 148.0, 380.0, 58.0),
            ("文件夹", 960.0, 470.0, 420.0, 58.0),
            ("文档", 960.0, 548.0, 420.0, 58.0),
        ],
        ("cactus", false) => &[
            ("紧跟时代浪潮", 90.0, 140.0, 360.0, 58.0),
            ("论富豪的自我修养", 90.0, 218.0, 360.0, 58.0),
            ("亲密小伙伴", 550.0, 140.0, 360.0, 58.0),
            ("playplayplay", 550.0, 218.0, 360.0, 58.0),
            ("好好工作", 1010.0, 140.0, 360.0, 58.0),
            ("文件夹", 1010.0, 218.0, 360.0, 58.0),
            ("硕果累累", 1470.0, 140.0, 360.0, 58.0),
            ("文档", 1470.0, 218.0, 360.0, 58.0),
        ],
        ("autumn", true) => &[
            ("紧跟时代浪潮", 60.0, 70.0, 500.0, 56.0),
            ("亲密小伙伴", 60.0, 146.0, 500.0, 56.0),
            ("好好工作", 680.0, 340.0, 300.0, 56.0),
            ("硕果累累", 1060.0, 70.0, 400.0, 56.0),
            ("论富豪的自我修养", 1060.0, 430.0, 420.0, 56.0),
            ("playplayplay", 1060.0, 506.0, 420.0, 56.0),
            ("文件夹", 1580.0, 430.0, 280.0, 56.0),
            ("文档", 1580.0, 506.0, 280.0, 56.0),
        ],
        ("autumn", false) => &[
            ("紧跟时代浪潮", 70.0, 90.0, 510.0, 56.0),
            ("playplayplay", 70.0, 166.0, 510.0, 56.0),
            ("亲密小伙伴", 670.0, 360.0, 290.0, 56.0),
            ("文件夹", 670.0, 436.0, 290.0, 56.0),
            ("好好工作", 1070.0, 90.0, 430.0, 56.0),
            ("文档", 1070.0, 166.0, 430.0, 56.0),
            ("硕果累累", 1070.0, 450.0, 430.0, 56.0),
            ("论富豪的自我修养", 1610.0, 450.0, 250.0, 56.0),
        ],
        _ => return None,
    })
}
