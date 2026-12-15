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
        wallpaper: None,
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
        wallpaper: None,
    }
}
const MISTBLUE_FRAMES: &[&str] = &[MISTBLUE_FRAME0];
fn mistblue() -> SkinPack {
    SkinPack {
        id: "mistblue",
        name: "3 雾蓝小角色（素材待高清）",
        border: [143, 176, 196],
        theme_json: r##"{"base":"fluent","blur":18,"cornerRadius":18,"accent":"#8FB0C4","titleColor":"#2E4A5E","light":{"tint":"#8FB0C455","luminosity":0.35,"glassLayerFill":"#FFFFFF66","textPrimary":"#2E4A5E","stroke":"#8FB0C4AA"},"dark":{"tint":"#8FB0C444","glassLayerFill":"#20202866","textPrimary":"#FFFFFF","titleColor":"#FFFFFF","stroke":"#8FB0C4AA"}}"##.to_string(),
        frames: MISTBLUE_FRAMES,
        ornament: MISTBLUE_ORNAMENT,
        wallpaper: None,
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
        wallpaper: None,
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
        wallpaper: Some(PINKHOUSE_WALLPAPER),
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
        wallpaper: Some(BLACKCAT_WALLPAPER),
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
        wallpaper: None,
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
        wallpaper: Some(AUTUMNCAT_WALLPAPER),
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
        wallpaper: Some(ORCHID_WALLPAPER),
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
        wallpaper: Some(POPCAT_WALLPAPER),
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
        wallpaper: None,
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
        wallpaper: Some(CACTUS_WALLPAPER),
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
        wallpaper: Some(AUTUMN_WALLPAPER),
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
        wallpaper: None,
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
        .filter_map(|(i, b)| decode(&format!("{}-frame{i}.jpg", pack.id), b, 900))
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
    let path = dir.join(format!("{}-wallpaper.jpg", pack.id));
    let stale = std::fs::metadata(&path).map_or(true, |m| m.len() != bytes.len() as u64);
    if stale {
        std::fs::write(&path, &bytes).ok()?;
    }
    Some(path)
}

impl App {
    /// Apply the chosen skin pack (or clear it): pictures into the shared Behavior,
    /// 整套 wallpaper set with the user's own backed up, 只换框 restores it.
    pub(super) fn apply_skin(&mut self) {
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
