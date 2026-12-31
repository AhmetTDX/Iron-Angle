use std::collections::HashMap;
use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use game_core::protocol::TankModelId;
use gpui::RenderImage;
use image::{Frame, RgbaImage};

#[derive(Clone)]
pub struct TankSpritePair {
    pub hull: Arc<RenderImage>,
    pub turret: Arc<RenderImage>,
    pub frame_count: usize,
}

/// Exact asset filename slug for each of the 40 vehicles (`assets/tanks/{slug}_hull.png` & `_turret.png`).
pub const fn tank_slug(model: TankModelId) -> &'static str {
    use TankModelId::*;
    match model {
        // TR (8)
        TrM48A5T2 => "tr_m48a5t2",
        TrM60A3Tts => "tr_m60a3_tts",
        TrLeopard1A3 => "tr_leopard_1a3",
        TrAcv15Aic => "tr_acv15_aic",
        TrM60Tm => "tr_m60tm",
        TrLeopard2A4 => "tr_leopard_2a4",
        TrParsIv8x8 => "tr_pars_iv_8x8",
        TrAltay => "tr_altay",
        // RU (8)
        RuT55Am => "ru_t55am",
        RuT72Ab => "ru_t72ab",
        RuT62M => "ru_t62m",
        RuBmp2m => "ru_bmp2m",
        RuT72B3M => "ru_t72b3m",
        RuT80U => "ru_t80u",
        RuBtr90 => "ru_btr90",
        RuT90MProryv => "ru_t90m_proryv",
        // US (8)
        UsM48A5Patton => "us_m48a5_patton",
        UsM60A3Tts => "us_m60a3_tts",
        UsM60A1Aos => "us_m60a1_aos",
        UsM3a3Bradley => "us_m3a3_bradley",
        UsM1A1Sa => "us_m1a1_sa",
        UsM1A1Abrams => "us_m1a1_abrams",
        UsStrykerM1134 => "us_stryker_m1134",
        UsM1A2Sepv3 => "us_m1a2_sepv3",
        // DE (8)
        DeLeopard1A1 => "de_leopard_1a1",
        DeLeopard1A5 => "de_leopard_1a5",
        DeLeopard1A3 => "de_leopard_1a3",
        DeMarder1a3 => "de_marder_1a3",
        DeLeopard2A5 => "de_leopard_2a5",
        DeLeopard2A4 => "de_leopard_2a4",
        DeWiesel1a2Tow => "de_wiesel_1a2_tow",
        DeLeopard2A7Plus => "de_leopard_2a7_plus",
        // UK (8)
        UkCenturionMk10 => "uk_centurion_mk10",
        UkChieftainMk10 => "uk_chieftain_mk10",
        UkVickersMbtMk3 => "uk_vickers_mbt_mk3",
        UkFv510Warrior => "uk_fv510_warrior",
        UkChallenger2 => "uk_challenger_2",
        UkChallenger1 => "uk_challenger_1",
        UkAjax => "uk_ajax",
        UkChallenger3 => "uk_challenger_3",
    }
}

/// Maps a game-space radian angle (`0` = Right `+X`, `PI/2` = Down `+Y`, `PI` = Left, `3*PI/2` = Up)
/// to the nearest directional sprite frame index in `0..frame_count`.
#[inline]
pub fn angle_to_frame(angle_rad: f32, frame_count: usize) -> usize {
    if frame_count <= 1 {
        return 0;
    }
    let norm = angle_rad.rem_euclid(TAU);
    ((norm / TAU) * frame_count as f32).round() as usize % frame_count
}

fn resolve_assets_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let direct = dir.join("assets").join("tanks");
            if direct.is_dir() {
                return Some(direct);
            }
            if let Some(grandparent) = dir.parent().and_then(|p| p.parent()) {
                let workspace_dir = grandparent.join("assets").join("tanks");
                if workspace_dir.is_dir() {
                    return Some(workspace_dir);
                }
            }
        }
    }
    let cwd = PathBuf::from("assets").join("tanks");
    if cwd.is_dir() {
        return Some(cwd);
    }
    None
}

/// Loads a horizontal RGBA sprite strip (`N` square frames of `H x H`) and converts
/// RGBA -> straight BGRA8888 matching GPUI 0.3.0's `RenderImage` pixel layout.
fn load_sprite_strip(path: &Path) -> Option<(Arc<RenderImage>, usize)> {
    let decoded = image::open(path).ok()?.into_rgba8();
    let (w, h) = decoded.dimensions();
    if h == 0 || w < h {
        return None;
    }
    let frame_size = h;
    let frame_count = (w / h) as usize;
    if frame_count == 0 {
        return None;
    }

    let src_raw = decoded.as_raw();
    let src_stride = (w as usize) * 4;
    let frame_row_bytes = (frame_size as usize) * 4;
    let mut frames = Vec::with_capacity(frame_count);

    for k in 0..frame_count {
        let mut buf = vec![0u8; frame_row_bytes * (frame_size as usize)];
        let x_byte_off = k * frame_row_bytes;
        for row in 0..(frame_size as usize) {
            let src_start = row * src_stride + x_byte_off;
            let dst_start = row * frame_row_bytes;
            let src_slice = &src_raw[src_start..src_start + frame_row_bytes];
            let dst_slice = &mut buf[dst_start..dst_start + frame_row_bytes];
            dst_slice.copy_from_slice(src_slice);
            // GPUI RenderImage expects straight BGRA8888 (see gpui::platform::decode_static_image)
            for px in dst_slice.chunks_exact_mut(4) {
                px.swap(0, 2);
            }
        }
        let rgba_frame = RgbaImage::from_raw(frame_size, frame_size, buf)?;
        frames.push(Frame::new(rgba_frame));
    }

    Some((Arc::new(RenderImage::new(frames)), frame_count))
}

fn load_pair_for_model(dir: &Path, model: TankModelId) -> Option<TankSpritePair> {
    let slug = tank_slug(model);
    let hull_path = dir.join(format!("{slug}_hull.png"));
    let turret_path = dir.join(format!("{slug}_turret.png"));
    if !hull_path.is_file() || !turret_path.is_file() {
        return None;
    }
    let (hull, hull_frames) = load_sprite_strip(&hull_path)?;
    let (turret, turret_frames) = load_sprite_strip(&turret_path)?;
    let frame_count = hull_frames.min(turret_frames);
    if frame_count == 0 {
        return None;
    }
    Some(TankSpritePair {
        hull,
        turret,
        frame_count,
    })
}

/// Lazily loads & caches the Blender-rendered directional sprite pair for `model`.
/// Returns `None` gracefully if `assets/tanks/` or that model's PNGs are not present.
pub fn get_tank_sprites(model: TankModelId) -> Option<TankSpritePair> {
    static ASSETS_DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    static CACHE: OnceLock<Mutex<HashMap<TankModelId, Option<TankSpritePair>>>> = OnceLock::new();

    let dir = ASSETS_DIR.get_or_init(resolve_assets_dir).as_deref()?;
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = cache.lock().ok()?;
    if let Some(cached) = guard.get(&model) {
        return cached.clone();
    }
    let loaded = load_pair_for_model(dir, model);
    guard.insert(model, loaded.clone());
    loaded
}
