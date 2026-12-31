use std::collections::HashMap;
use std::f32::consts::TAU;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

use game_core::protocol::{Nation, TankClass, TankModelId, TankVisualStyle};
use rodio::{Decoder, OutputStream, Sink, Source};

const SAMPLE_RATE: u32 = 44_100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundId {
    FireTr,
    FireRu,
    FireUs,
    FireDe,
    FireUk,
    FireDefault,
    Ricochet,
    WallRicochet,
    Penetration,
    NonPen,
    WallHit,
    Explosion,
    DropPickup,
    MinePlant,
    Nitro,
}

impl SoundId {
    pub fn fire_for_nation(nation: Nation) -> Self {
        match nation {
            Nation::Turkey => SoundId::FireTr,
            Nation::Russia => SoundId::FireRu,
            Nation::Usa => SoundId::FireUs,
            Nation::Germany => SoundId::FireDe,
            Nation::Uk => SoundId::FireUk,
        }
    }

    fn file_stems(self) -> &'static [&'static str] {
        match self {
            SoundId::FireTr => &["fire_tr"],
            SoundId::FireRu => &["fire_ru"],
            SoundId::FireUs => &["fire_us"],
            SoundId::FireDe => &["fire_de"],
            SoundId::FireUk => &["fire_uk"],
            SoundId::FireDefault => &["fire"],
            SoundId::Ricochet => &["ricochet"],
            SoundId::WallRicochet => &["wall_ricochet"],
            SoundId::Penetration => &["penetration"],
            SoundId::NonPen => &["non_pen", "no_pen"],
            SoundId::WallHit => &["wall_hit"],
            SoundId::Explosion => &["explosion"],
            SoundId::DropPickup => &["drop_pickup"],
            SoundId::MinePlant => &["mine_plant"],
            SoundId::Nitro => &["nitro"],
        }
    }
}

struct PlayCmd {
    id: SoundId,
    fallback_caliber: Option<TankModelId>,
    gain: f32,
    pitch: f32,
}

/// Per-frame telemetry passed from `main.rs` to drive the continuous procedural engine source.
#[derive(Debug, Clone, Copy)]
pub struct EngineAudioTelemetry {
    pub model: TankModelId,
    pub speed_ratio: f32,
    pub throttle: f32,
    pub steer: f32,
    pub nitro_active: bool,
    pub active: bool,
    pub volume: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum EngineProfile {
    TrV12Turbo = 0,
    RuHeavyDiesel = 1,
    RuT80Turbine = 2,
    UsAbramsTurbine = 3,
    UsDiesel = 4,
    DeMtuV12 = 5,
    UkPerkinsV12 = 6,
}

impl EngineProfile {
    fn from_model(model: TankModelId) -> Self {
        if model == TankModelId::RuT80U {
            return EngineProfile::RuT80Turbine;
        }
        if model.visual_style() == TankVisualStyle::Abrams {
            return EngineProfile::UsAbramsTurbine;
        }
        match model.nation() {
            Nation::Turkey => EngineProfile::TrV12Turbo,
            Nation::Russia => EngineProfile::RuHeavyDiesel,
            Nation::Usa => EngineProfile::UsDiesel,
            Nation::Germany => EngineProfile::DeMtuV12,
            Nation::Uk => EngineProfile::UkPerkinsV12,
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            0 => EngineProfile::TrV12Turbo,
            1 => EngineProfile::RuHeavyDiesel,
            2 => EngineProfile::RuT80Turbine,
            3 => EngineProfile::UsAbramsTurbine,
            4 => EngineProfile::UsDiesel,
            5 => EngineProfile::DeMtuV12,
            _ => EngineProfile::UkPerkinsV12,
        }
    }
}

struct EngineAudioState {
    profile: AtomicU8,
    is_wheeled: AtomicBool,
    is_light: AtomicBool,
    active: AtomicBool,
    nitro_active: AtomicBool,
    speed_ratio_bits: AtomicU32,
    throttle_bits: AtomicU32,
    steer_bits: AtomicU32,
    volume_bits: AtomicU32,
}

impl EngineAudioState {
    fn new() -> Self {
        Self {
            profile: AtomicU8::new(EngineProfile::TrV12Turbo as u8),
            is_wheeled: AtomicBool::new(false),
            is_light: AtomicBool::new(false),
            active: AtomicBool::new(false),
            nitro_active: AtomicBool::new(false),
            speed_ratio_bits: AtomicU32::new(0.0_f32.to_bits()),
            throttle_bits: AtomicU32::new(0.0_f32.to_bits()),
            steer_bits: AtomicU32::new(0.0_f32.to_bits()),
            volume_bits: AtomicU32::new(0.0_f32.to_bits()),
        }
    }

    fn update(&self, t: EngineAudioTelemetry) {
        let profile = EngineProfile::from_model(t.model) as u8;
        let is_wheeled = t.model.visual_style() == TankVisualStyle::LightIfvWheeled;
        let is_light = t.model.tank_class() == TankClass::LightIfv;
        self.profile.store(profile, Ordering::Relaxed);
        self.is_wheeled.store(is_wheeled, Ordering::Relaxed);
        self.is_light.store(is_light, Ordering::Relaxed);
        self.active.store(t.active, Ordering::Relaxed);
        self.nitro_active.store(t.nitro_active, Ordering::Relaxed);
        self.speed_ratio_bits
            .store(t.speed_ratio.clamp(0.0, 1.35).to_bits(), Ordering::Relaxed);
        self.throttle_bits
            .store(t.throttle.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.steer_bits
            .store(t.steer.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.volume_bits
            .store(t.volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
}

/// Lightweight non-blocking audio manager powered by `rodio` on a dedicated background thread.
/// Loads `.wav` files from `assets/sounds/` (or Desktop `sesler/`) with automatic fallback
/// to `fire.wav` and procedural synthesis — never crashes if files or audio hardware are missing.
pub struct SoundManager {
    tx: Option<SyncSender<PlayCmd>>,
    engine_state: Arc<EngineAudioState>,
    rng_state: u32,
}

/// Alias kept for convenience.
pub type SoundEngine = SoundManager;

impl SoundManager {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel::<PlayCmd>(64);
        let engine_state = Arc::new(EngineAudioState::new());
        let worker_engine_state = Arc::clone(&engine_state);

        let _ = thread::Builder::new()
            .name("iron-angle-rodio".to_string())
            .spawn(move || {
                audio_worker_thread(rx, worker_engine_state);
            });

        Self {
            tx: Some(tx),
            engine_state,
            rng_state: 0xA5A5_1337,
        }
    }

    /// Lock-free 60Hz update for the continuous procedural tank engine & track/wheel audio.
    pub fn update_engine(&self, telemetry: EngineAudioTelemetry) {
        self.engine_state.update(telemetry);
    }

    fn next_unit_f32(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x.max(1);
        (x as f32) / (u32::MAX as f32)
    }

    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.next_unit_f32() * (hi - lo)
    }

    pub fn play(&self, id: SoundId, gain: f32) {
        if gain <= 0.005 {
            return;
        }
        if let Some(tx) = &self.tx {
            let _ = tx.try_send(PlayCmd {
                id,
                fallback_caliber: None,
                gain,
                pitch: 1.0,
            });
        }
    }

    /// Plays nation-specific cannon fire (`fire_tr.wav`..`fire_uk.wav` -> `fire.wav` -> procedural)
    /// with subtle random pitch in `0.95..=1.05`.
    pub fn play_fire_for_tank(&mut self, model: TankModelId, gain: f32) {
        if gain <= 0.005 {
            return;
        }
        let pitch = self.rand_range(0.95, 1.05);
        let id = SoundId::fire_for_nation(model.nation());
        if let Some(tx) = &self.tx {
            let _ = tx.try_send(PlayCmd {
                id,
                fallback_caliber: Some(model),
                gain,
                pitch,
            });
        }
    }

    /// Plays tank armor ricochet (`ricochet.wav` -> procedural) with random pitch in `0.94..=1.06`.
    pub fn play_ricochet(&mut self, gain: f32) {
        if gain <= 0.005 {
            return;
        }
        let pitch = self.rand_range(0.94, 1.06);
        if let Some(tx) = &self.tx {
            let _ = tx.try_send(PlayCmd {
                id: SoundId::Ricochet,
                fallback_caliber: None,
                gain,
                pitch,
            });
        }
    }

    /// Plays existing procedural wall ricochet sound untouched.
    pub fn play_wall_ricochet(&mut self, gain: f32) {
        if gain <= 0.005 {
            return;
        }
        let pitch = self.rand_range(0.94, 1.06);
        if let Some(tx) = &self.tx {
            let _ = tx.try_send(PlayCmd {
                id: SoundId::WallRicochet,
                fallback_caliber: None,
                gain,
                pitch,
            });
        }
    }
}

fn candidate_sound_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    // 1. Next to executable: <exe_dir>/assets/sounds/
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("assets").join("sounds"));
            dirs.push(parent.join("sesler"));
        }
    }
    // 2. Working directory: ./assets/sounds/
    dirs.push(PathBuf::from("assets").join("sounds"));
    // 3. User Desktop `sesler` folder (Windows OneDrive & standard Desktop)
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let base = PathBuf::from(profile);
        dirs.push(base.join("OneDrive").join("Masaüstü").join("sesler"));
        dirs.push(base.join("Desktop").join("sesler"));
    }
    dirs
}

#[derive(Clone)]
struct DecodedClip {
    channels: u16,
    sample_rate: u32,
    samples: Arc<Vec<f32>>,
}

/// Zero-copy `rodio::Source` backed by a shared `Arc<Vec<f32>>` so playing one-shot SFX
/// never clones sample buffers on the heap.
struct ArcSamplesSource {
    samples: Arc<Vec<f32>>,
    idx: usize,
    channels: u16,
    sample_rate: u32,
}

impl ArcSamplesSource {
    #[inline]
    fn new(channels: u16, sample_rate: u32, samples: Arc<Vec<f32>>) -> Self {
        Self {
            samples,
            idx: 0,
            channels,
            sample_rate,
        }
    }
}

impl Iterator for ArcSamplesSource {
    type Item = f32;

    #[inline]
    fn next(&mut self) -> Option<f32> {
        let s = *self.samples.get(self.idx)?;
        self.idx += 1;
        Some(s)
    }
}

impl Source for ArcSamplesSource {
    #[inline]
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    #[inline]
    fn channels(&self) -> u16 {
        self.channels
    }

    #[inline]
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    #[inline]
    fn total_duration(&self) -> Option<Duration> {
        let frames = self.samples.len() / (self.channels.max(1) as usize);
        Some(Duration::from_secs_f64(
            frames as f64 / self.sample_rate.max(1) as f64,
        ))
    }
}

/// Loads, decodes, and peak-normalizes an audio clip so quiet `.wav`/`.ogg`/`.mp3` files
/// (like lower-gain cannon shots) play loud, punchy, and consistent across all nations.
fn load_normalized_clip(stems: &[&str], dirs: &[PathBuf], target_peak: f32) -> Option<DecodedClip> {
    for dir in dirs {
        for &stem in stems {
            for ext in ["wav", "ogg", "mp3"] {
                let path = dir.join(format!("{stem}.{ext}"));
                let Ok(bytes) = fs::read(&path) else {
                    continue;
                };
                if bytes.is_empty() {
                    continue;
                }
                let Ok(decoder) = Decoder::new(Cursor::new(bytes)) else {
                    continue;
                };
                let channels = decoder.channels();
                let sample_rate = decoder.sample_rate();
                let mut samples: Vec<f32> = decoder.convert_samples::<f32>().collect();
                if samples.is_empty() {
                    continue;
                }
                let peak = samples
                    .iter()
                    .fold(0.0_f32, |m, &s| m.max(s.abs()));
                if peak > 0.002 {
                    let boost = (target_peak / peak).clamp(0.6, 4.5);
                    for s in &mut samples {
                        *s = (*s * boost).clamp(-0.98, 0.98);
                    }
                }
                return Some(DecodedClip {
                    channels,
                    sample_rate,
                    samples: Arc::new(samples),
                });
            }
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum FallbackKey {
    Fire105,
    Fire120,
    Fire125,
    Ricochet,
    Penetration,
    NonPen,
    WallHit,
    Explosion,
    DropPickup,
    MinePlant,
    Nitro,
}

fn fallback_key_for(id: SoundId, caliber: Option<TankModelId>) -> FallbackKey {
    match id {
        SoundId::FireTr
        | SoundId::FireRu
        | SoundId::FireUs
        | SoundId::FireDe
        | SoundId::FireUk
        | SoundId::FireDefault => match caliber.map(|m| m.visual_style()) {
            Some(
                TankVisualStyle::SovietEarly
                | TankVisualStyle::T72Series
                | TankVisualStyle::T80U
                | TankVisualStyle::T90MProryv,
            ) => FallbackKey::Fire125,
            Some(
                TankVisualStyle::M48Patton
                | TankVisualStyle::M60Patton
                | TankVisualStyle::Leopard1
                | TankVisualStyle::CenturionVickers,
            ) => FallbackKey::Fire105,
            _ => FallbackKey::Fire120,
        },
        SoundId::Ricochet | SoundId::WallRicochet => FallbackKey::Ricochet,
        SoundId::Penetration => FallbackKey::Penetration,
        SoundId::NonPen => FallbackKey::NonPen,
        SoundId::WallHit => FallbackKey::WallHit,
        SoundId::Explosion => FallbackKey::Explosion,
        SoundId::DropPickup => FallbackKey::DropPickup,
        SoundId::MinePlant => FallbackKey::MinePlant,
        SoundId::Nitro => FallbackKey::Nitro,
    }
}

fn synth_fallback(key: FallbackKey) -> Arc<Vec<f32>> {
    Arc::new(match key {
        FallbackKey::Fire105 => synth_cannon(165.0, 42.0, 0.56, 1.28, 1.05),
        FallbackKey::Fire120 => synth_cannon(135.0, 32.0, 0.70, 1.32, 1.12),
        FallbackKey::Fire125 => synth_cannon(118.0, 27.0, 0.78, 1.35, 1.18),
        FallbackKey::Ricochet => synth_ricochet(2450.0, 620.0, 0.46),
        FallbackKey::Penetration => synth_penetration(),
        FallbackKey::NonPen => synth_non_pen(),
        FallbackKey::WallHit => synth_wall_hit(),
        FallbackKey::Explosion => synth_explosion(),
        FallbackKey::DropPickup => synth_drop_pickup(),
        FallbackKey::MinePlant => synth_mine_plant(),
        FallbackKey::Nitro => synth_nitro(),
    })
}

fn audio_worker_thread(rx: mpsc::Receiver<PlayCmd>, engine_state: Arc<EngineAudioState>) {
    // Gracefully stay silent if no audio output device is available
    let Ok((_stream, stream_handle)) = OutputStream::try_default() else {
        while rx.recv().is_ok() {}
        return;
    };

    // Dedicated continuous sink for the procedural tank engine + track/wheel loop
    let _engine_sink = Sink::try_new(&stream_handle).ok().map(|sink| {
        sink.set_volume(1.0);
        sink.append(EngineLoopSource::new(engine_state));
        sink
    });

    // Decode & peak-normalize `.wav`/`.ogg`/`.mp3` files asynchronously on a separate thread
    // so neither startup nor early SFX playback ever blocks on disk I/O.
    let file_cache: Arc<RwLock<HashMap<SoundId, DecodedClip>>> =
        Arc::new(RwLock::new(HashMap::new()));
    let loader_cache = Arc::clone(&file_cache);
    let _ = thread::Builder::new()
        .name("iron-angle-wav-loader".to_string())
        .spawn(move || {
            let dirs = candidate_sound_dirs();
            for id in [
                SoundId::FireTr,
                SoundId::FireRu,
                SoundId::FireUs,
                SoundId::FireDe,
                SoundId::FireUk,
                SoundId::FireDefault,
                SoundId::Ricochet,
                SoundId::WallRicochet,
                SoundId::Penetration,
                SoundId::NonPen,
                SoundId::WallHit,
                SoundId::Explosion,
                SoundId::DropPickup,
                SoundId::MinePlant,
                SoundId::Nitro,
            ] {
                let target_peak = match id {
                    SoundId::FireTr
                    | SoundId::FireRu
                    | SoundId::FireUs
                    | SoundId::FireDe
                    | SoundId::FireUk
                    | SoundId::FireDefault => 0.96,
                    _ => 0.88,
                };
                if let Some(clip) = load_normalized_clip(id.file_stems(), &dirs, target_peak) {
                    if let Ok(mut guard) = loader_cache.write() {
                        guard.insert(id, clip);
                    }
                }
            }
        });

    // Procedural fallbacks synthesized lazily on first cache miss (zero wasted startup CPU)
    let mut proc_cache: HashMap<FallbackKey, Arc<Vec<f32>>> = HashMap::new();
    let mut active_sinks: Vec<Sink> = Vec::with_capacity(24);

    while let Ok(cmd) = rx.recv() {
        // Reclaim finished sinks so memory stays tiny
        active_sinks.retain(|s| !s.empty());
        if active_sinks.len() >= 18 {
            active_sinks.remove(0);
        }

        let Ok(sink) = Sink::try_new(&stream_handle) else {
            continue;
        };
        let is_fire = matches!(
            cmd.id,
            SoundId::FireTr
                | SoundId::FireRu
                | SoundId::FireUs
                | SoundId::FireDe
                | SoundId::FireUk
                | SoundId::FireDefault
        );
        let final_vol = if is_fire {
            (cmd.gain * 1.15).clamp(0.0, 1.8)
        } else {
            cmd.gain.clamp(0.0, 1.5)
        };
        sink.set_volume(final_vol);

        // 1. Resolve normalized file-based clip (with nation fire -> fire.wav fallback)
        let clip_opt = file_cache.read().ok().and_then(|guard| {
            if matches!(
                cmd.id,
                SoundId::FireTr
                    | SoundId::FireRu
                    | SoundId::FireUs
                    | SoundId::FireDe
                    | SoundId::FireUk
            ) {
                guard
                    .get(&cmd.id)
                    .or_else(|| guard.get(&SoundId::FireDefault))
                    .cloned()
            } else {
                guard.get(&cmd.id).cloned()
            }
        });

        if let Some(clip) = clip_opt {
            let src = ArcSamplesSource::new(clip.channels, clip.sample_rate, clip.samples);
            sink.append(src.speed(cmd.pitch));
        } else {
            // 2. Lazy procedural fallback if file wasn't present or is still loading
            let key = fallback_key_for(cmd.id, cmd.fallback_caliber);
            let samples = Arc::clone(
                proc_cache
                    .entry(key)
                    .or_insert_with(|| synth_fallback(key)),
            );
            let src = ArcSamplesSource::new(1, SAMPLE_RATE, samples);
            sink.append(src.speed(cmd.pitch));
        }

        active_sinks.push(sink);
    }
}

// =========================================================================
// Procedural Fallbacks (44.1 kHz mono f32)
// =========================================================================

struct Rng(u32);
impl Rng {
    #[inline]
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

#[inline]
fn soft_clip(x: f32) -> f32 {
    (x * 1.35).tanh()
}

fn synth_cannon(f_start: f32, f_end: f32, duration: f32, punch: f32, tail_amt: f32) -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x1234_5678 ^ (f_start as u32));
    let mut phase = 0.0_f32;
    let mut lp_roar = 0.0_f32;
    let mut lp_crack = 0.0_f32;
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();
        lp_crack += (noise - lp_crack) * 0.48;
        let crack = lp_crack * (-t * 145.0).exp() * 1.15;
        let freq = f_end + (f_start - f_end) * (-t * 28.0).exp();
        phase += TAU * freq / sr;
        let body = phase.sin() * (-t * 9.5).exp() * 0.95 * punch;
        lp_roar += (noise - lp_roar) * 0.065;
        let roar_env = (t * 45.0).min(1.0) * (-t * (4.6 / duration.max(0.4))).exp();
        let roar = lp_roar * roar_env * 1.9 * tail_amt;
        let clank = if t > 0.14 && t < 0.30 {
            let ct = t - 0.14;
            ((TAU * 820.0 * ct).sin() * 0.6 + (TAU * 1490.0 * ct).sin() * 0.4)
                * (-ct * 38.0).exp()
                * 0.12
        } else {
            0.0
        };
        out.push(soft_clip((crack + body + roar + clank) * 1.05));
    }
    out
}

fn synth_ricochet(f_start: f32, f_end: f32, duration: f32) -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x9E37_79B9 ^ (f_start as u32));
    let mut ph1 = 0.0_f32;
    let mut ph2 = 0.0_f32;
    let mut ph3 = 0.0_f32;
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();
        let clack = noise * (-t * 240.0).exp() * 0.72;
        let ring_hit = (TAU * 3400.0 * t).sin() * (-t * 95.0).exp() * 0.45;
        let sweep = (-t * 5.8).exp();
        let wobble = 1.0 + 0.032 * (TAU * 26.0 * t).sin();
        let f1 = (f_end + (f_start - f_end) * sweep) * wobble;
        ph1 += TAU * f1 / sr;
        ph2 += TAU * (f1 * 1.53) / sr;
        ph3 += TAU * (f1 * 2.18) / sr;
        let whine_env = (t * 140.0).min(1.0) * (-t * 6.2).exp();
        let whine = (ph1.sin() * 0.62 + ph2.sin() * 0.28 + ph3.sin() * 0.14) * whine_env;
        out.push(soft_clip((clack + ring_hit + whine * 0.85) * 0.76));
    }
    out
}

fn synth_penetration() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.44) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0xCAFE_BABE);
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();
        let metal_tear = ((TAU * 1120.0 * t).sin() * 0.5 + (TAU * 1840.0 * t).sin() * 0.5)
            * (-t * 65.0).exp()
            * 0.45;
        let crunch = noise * (-t * 85.0).exp() * 0.95 + metal_tear;
        let freq = 36.0 + 130.0 * (-t * 22.0).exp();
        phase += TAU * freq / sr;
        let boom = phase.sin() * (-t * 10.5).exp() * 0.90;
        lp += (noise - lp) * 0.09;
        out.push(soft_clip((crunch + boom + lp * (-t * 9.0).exp() * 1.45) * 0.78));
    }
    out
}

fn synth_non_pen() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.22) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x55AA_3311);
    let mut phase = 0.0_f32;
    let sr = SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / sr;
        phase += TAU * (75.0 + 180.0 * (-t * 45.0).exp()) / sr;
        let thud = phase.sin() * (-t * 22.0).exp() * 0.85;
        let clang = (TAU * 680.0 * t).sin() * (-t * 40.0).exp() * 0.35;
        let grit = rng.next_f32() * (-t * 120.0).exp() * 0.45;
        out.push(soft_clip((thud + clang + grit) * 0.65));
    }
    out
}

fn synth_wall_hit() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.24) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x7711_2233);
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();
        lp += (noise - lp) * 0.16;
        out.push(soft_clip((lp * (-t * 18.0).exp() * 1.3 + noise * (-t * 60.0).exp() * 0.45) * 0.55));
    }
    out
}

fn synth_explosion() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.92) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0xDEAD_BEEF);
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();
        phase += TAU * (22.0 + 82.0 * (-t * 14.0).exp()) / sr;
        let sub = phase.sin() * (-t * 4.8).exp() * 1.05;
        lp += (noise - lp) * 0.055;
        let rumble = lp * (-t * 3.4).exp() * 2.2;
        let snap = noise * (-t * 80.0).exp() * 0.9;
        out.push(soft_clip((sub + rumble + snap) * 0.85));
    }
    out
}

fn synth_drop_pickup() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.26) as usize;
    let mut out = Vec::with_capacity(n);
    let sr = SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / sr;
        let f = if t < 0.09 { 660.0 } else { 990.0 };
        let lt = if t < 0.09 { t } else { t - 0.09 };
        let env = (lt * 180.0).min(1.0) * (-lt * 14.0).exp();
        out.push(((TAU * f * t).sin() * 0.7 + (TAU * f * 2.0 * t).sin() * 0.2) * env * 0.45);
    }
    out
}

fn synth_mine_plant() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.18) as usize;
    let mut out = Vec::with_capacity(n);
    let sr = SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / sr;
        let click = (TAU * 320.0 * t).sin() * (-t * 60.0).exp() * 0.5;
        let beep = if t > 0.06 {
            let bt = t - 0.06;
            (TAU * 1320.0 * bt).sin() * (-bt * 24.0).exp() * 0.45
        } else {
            0.0
        };
        out.push((click + beep) * 0.6);
    }
    out
}

fn synth_nitro() -> Vec<f32> {
    let n = (SAMPLE_RATE as f32 * 0.55) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x2026_1227);
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / sr;
        let env = (t * 25.0).min(1.0) * (-t * 4.2).exp();
        phase += TAU * (220.0 + 680.0 * (1.0 - (-t * 7.0).exp())) / sr;
        let noise = rng.next_f32();
        lp += (noise - lp) * 0.22;
        out.push(soft_clip((phase.sin() * 0.35 + lp * 0.95) * env * 0.65));
    }
    out
}

// =========================================================================
// Continuous Procedural Tank Engine + Track / Tire Audio Source (44.1 kHz)
// =========================================================================

struct EngineLoopSource {
    state: Arc<EngineAudioState>,
    rng: Rng,

    // Smoothly interpolated control parameters (zero clicks/pops)
    smooth_gain: f32,
    smooth_rpm: f32,
    smooth_load: f32,
    smooth_turbo: f32,
    smooth_speed: f32,
    smooth_steer: f32,
    smooth_nitro: f32,

    // Oscillator phases (radians, wrapped to [0, TAU))
    phase_main: f32,
    phase_sub: f32,
    phase_turbo1: f32,
    phase_turbo2: f32,
    phase_lfo: f32,
    phase_track: f32,
    phase_tire: f32,

    // Track link impulse envelope
    track_env: f32,
    track_ring_phase: f32,

    // Warm low-pass / band-pass filter states
    exhaust_lp1: f32,
    exhaust_lp2: f32,
    jet_lp1: f32,
    jet_lp2: f32,
    track_bp_lp: f32,
    track_bp_hp: f32,
    tire_lp1: f32,
    tire_lp2: f32,
    master_lp1: f32,
    master_lp2: f32,

    // Throttle atomic reads to every 64 samples (~1.45 ms) for negligible overhead
    control_counter: u32,
    cached_profile: EngineProfile,
    cached_wheeled: bool,
    cached_light: bool,
    cached_target_gain: f32,
    cached_speed: f32,
    cached_throttle: f32,
    cached_steer: f32,
    cached_nitro: f32,
}

impl EngineLoopSource {
    fn new(state: Arc<EngineAudioState>) -> Self {
        Self {
            state,
            rng: Rng(0x51A7_9C3D),
            smooth_gain: 0.0,
            smooth_rpm: 0.0,
            smooth_load: 0.0,
            smooth_turbo: 0.0,
            smooth_speed: 0.0,
            smooth_steer: 0.0,
            smooth_nitro: 0.0,
            phase_main: 0.0,
            phase_sub: 0.0,
            phase_turbo1: 0.0,
            phase_turbo2: 0.0,
            phase_lfo: 0.0,
            phase_track: 0.0,
            phase_tire: 0.0,
            track_env: 0.0,
            track_ring_phase: 0.0,
            exhaust_lp1: 0.0,
            exhaust_lp2: 0.0,
            jet_lp1: 0.0,
            jet_lp2: 0.0,
            track_bp_lp: 0.0,
            track_bp_hp: 0.0,
            tire_lp1: 0.0,
            tire_lp2: 0.0,
            master_lp1: 0.0,
            master_lp2: 0.0,
            control_counter: 0,
            cached_profile: EngineProfile::TrV12Turbo,
            cached_wheeled: false,
            cached_light: false,
            cached_target_gain: 0.0,
            cached_speed: 0.0,
            cached_throttle: 0.0,
            cached_steer: 0.0,
            cached_nitro: 0.0,
        }
    }

    #[inline]
    fn refresh_controls(&mut self) {
        self.cached_profile = EngineProfile::from_u8(self.state.profile.load(Ordering::Relaxed));
        self.cached_wheeled = self.state.is_wheeled.load(Ordering::Relaxed);
        self.cached_light = self.state.is_light.load(Ordering::Relaxed);
        let active = self.state.active.load(Ordering::Relaxed);
        let vol = f32::from_bits(self.state.volume_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0);
        self.cached_target_gain = if active { vol } else { 0.0 };
        self.cached_speed =
            f32::from_bits(self.state.speed_ratio_bits.load(Ordering::Relaxed)).clamp(0.0, 1.35);
        self.cached_throttle =
            f32::from_bits(self.state.throttle_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0);
        self.cached_steer =
            f32::from_bits(self.state.steer_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0);
        self.cached_nitro = if self.state.nitro_active.load(Ordering::Relaxed) {
            1.0
        } else {
            0.0
        };
    }

    #[inline]
    fn lp_alpha(cutoff_hz: f32) -> f32 {
        let x = cutoff_hz.max(20.0) * (TAU / SAMPLE_RATE as f32);
        (x / (1.0 + x)).clamp(0.0005, 0.85)
    }

    #[inline]
    fn advance_phase(phase: &mut f32, freq_hz: f32) {
        *phase += TAU * freq_hz / SAMPLE_RATE as f32;
        if *phase >= TAU {
            *phase -= TAU;
        }
    }
}

impl Iterator for EngineLoopSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.control_counter == 0 {
            self.refresh_controls();
            self.control_counter = 64;
        }
        self.control_counter -= 1;

        // Zero-trig, zero-filter early exit when silent in MainMenu / Lobby / dead / muted
        if self.cached_target_gain < 0.0005 && self.smooth_gain < 0.0005 {
            self.smooth_gain = 0.0;
            return Some(0.0);
        }

        let sr = SAMPLE_RATE as f32;

        // Smooth master fade-in / fade-out (click-free)
        let gain_alpha = if self.cached_target_gain > self.smooth_gain {
            1.0 / (0.32 * sr)
        } else {
            1.0 / (0.24 * sr)
        };
        self.smooth_gain += (self.cached_target_gain - self.smooth_gain) * gain_alpha;

        let profile = self.cached_profile;

        // Smooth speed, steer, nitro
        let spd_alpha = 1.0 / (0.12 * sr);
        self.smooth_speed += (self.cached_speed - self.smooth_speed) * spd_alpha;
        self.smooth_steer += (self.cached_steer - self.smooth_steer) * (1.0 / (0.14 * sr));
        self.smooth_nitro += (self.cached_nitro - self.smooth_nitro) * (1.0 / (0.20 * sr));

        // Responsive throttle ("gaz tepkimesi") & natural engine braking coast-down
        let target_rpm = (self
            .cached_throttle
            .mul_add(0.76, self.smooth_speed * 0.28)
            .max(self.smooth_speed * 0.82)
            + self.smooth_nitro * 0.24)
            .clamp(0.0, 1.22);

        let rpm_rise_scale = match profile {
            EngineProfile::DeMtuV12 => 1.25,
            EngineProfile::UsAbramsTurbine => 0.90,
            _ => 1.0,
        };
        let rpm_alpha = if target_rpm > self.smooth_rpm {
            rpm_rise_scale / (0.26 * sr)
        } else {
            1.0 / (0.52 * sr)
        };
        self.smooth_rpm += (target_rpm - self.smooth_rpm) * rpm_alpha;

        // Torque load swell when pressing throttle from low speed or turning hull
        let target_load = (self.cached_throttle * (1.0 - self.smooth_speed * 0.35)
            + self.smooth_steer * 0.28
            + self.smooth_nitro * 0.35)
            .clamp(0.0, 1.0);
        let load_alpha = if target_load > self.smooth_load {
            1.0 / (0.16 * sr)
        } else {
            1.0 / (0.34 * sr)
        };
        self.smooth_load += (target_load - self.smooth_load) * load_alpha;

        // Turbo / turbine spool lags slightly behind RPM & load
        let target_turbo = (self.smooth_rpm * 0.72 + self.smooth_load * 0.38).clamp(0.0, 1.2);
        let turbo_alpha = if target_turbo > self.smooth_turbo {
            1.0 / (0.42 * sr)
        } else {
            1.0 / (0.72 * sr)
        };
        self.smooth_turbo += (target_turbo - self.smooth_turbo) * turbo_alpha;

        // Subtle organic idle breathing LFO (0.38 Hz) so idle feels alive
        Self::advance_phase(&mut self.phase_lfo, 0.38);
        let breathe = 1.0 + 0.012 * self.phase_lfo.sin();

        // Profile-specific acoustic parameters (all warm, non-fatiguing)
        let (f_idle, f_max, sub_amt, h2_amt, h3_amt, grit_amt, exhaust_amt, turbo_base, turbo_span, turbo_gain, track_scale) =
            match profile {
                // Turkey: Deep, warm V12 turbo-diesel rumble (MTU/AVDS style) + smooth turbo spool
                EngineProfile::TrV12Turbo => {
                    (38.0, 94.0, 0.34, 0.44, 0.16, 0.06, 0.32, 410.0, 330.0, 0.055, 1.0)
                }
                // Russia: Gritty heavy V-46/V-92 diesel throb + slightly pronounced track clatter
                EngineProfile::RuHeavyDiesel => {
                    (33.0, 82.0, 0.44, 0.38, 0.18, 0.19, 0.38, 360.0, 260.0, 0.025, 1.32)
                }
                // Russia T-80U: Heavy chassis base + iconic GTD-1250 gas-turbine undertone
                EngineProfile::RuT80Turbine => {
                    (41.0, 95.0, 0.28, 0.32, 0.12, 0.10, 0.28, 340.0, 310.0, 0.088, 1.24)
                }
                // USA Abrams: Smooth, iconic AGT1500 gas-turbine hum + silky jet air
                EngineProfile::UsAbramsTurbine => {
                    (48.0, 108.0, 0.16, 0.18, 0.06, 0.02, 0.16, 255.0, 250.0, 0.145, 0.95)
                }
                // USA Patton / Bradley / Stryker: Deep American V12/V8 diesel rumble
                EngineProfile::UsDiesel => {
                    (36.0, 88.0, 0.40, 0.46, 0.14, 0.08, 0.34, 390.0, 280.0, 0.028, 1.0)
                }
                // Germany: Crisp, refined high-torque MTU V12 twin-turbo diesel hum
                EngineProfile::DeMtuV12 => {
                    (42.0, 106.0, 0.28, 0.48, 0.18, 0.04, 0.28, 450.0, 350.0, 0.062, 0.92)
                }
                // UK: Authoritative deep Perkins CV12 / Rolls-Royce heavy diesel baritone
                EngineProfile::UkPerkinsV12 => {
                    (34.0, 84.0, 0.48, 0.42, 0.15, 0.07, 0.35, 380.0, 280.0, 0.036, 1.02)
                }
            };

        let light_pitch = if self.cached_light { 1.16 } else { 1.0 };
        let f_main = (f_idle + (f_max - f_idle) * self.smooth_rpm) * light_pitch * breathe;
        Self::advance_phase(&mut self.phase_main, f_main);
        Self::advance_phase(&mut self.phase_sub, f_main * 0.5);

        let p = self.phase_main;
        let p_sub = self.phase_sub;

        // Warm harmonic body (exact trig identities from sin/cos — saves 3 sinf calls/sample)
        let (fundamental, cos_p) = p.sin_cos();
        let sin_sub = p_sub.sin();
        let sub_body = sin_sub * (sub_amt * if self.cached_light { 0.78 } else { 1.0 });
        let h2 = (2.0 * fundamental * cos_p) * (h2_amt * (0.85 + 0.35 * self.smooth_load));
        let h3 = (fundamental * (3.0 - 4.0 * fundamental * fundamental))
            * (h3_amt * (0.70 + 0.50 * self.smooth_rpm));
        // Asymmetric 1.5x firing throb for gritty diesel character (especially RU)
        let grit = (sin_sub * (3.0 - 4.0 * sin_sub * sin_sub))
            * grit_amt
            * (0.80 + 0.40 * self.smooth_load);

        let engine_body = (fundamental * 0.52 + sub_body + h2 + h3 + grit)
            * (0.68 + 0.38 * self.smooth_load + 0.18 * self.smooth_rpm);

        // Warm 2-pole low-pass filtered combustion / exhaust rumble
        let white = self.rng.next_f32();
        let ex_cutoff = 130.0 + self.smooth_rpm * 210.0 + self.smooth_load * 140.0 + self.smooth_nitro * 120.0;
        let ex_alpha = Self::lp_alpha(ex_cutoff);
        self.exhaust_lp1 += (white - self.exhaust_lp1) * ex_alpha;
        self.exhaust_lp2 += (self.exhaust_lp1 - self.exhaust_lp2) * ex_alpha;
        let cadence = 0.74 + 0.26 * fundamental;
        let exhaust = self.exhaust_lp2 * cadence * exhaust_amt * (0.75 + 0.65 * self.smooth_load + 0.35 * self.smooth_nitro);

        // Turbocharger spool / Gas-turbine core
        let f_t1 = (turbo_base + turbo_span * self.smooth_turbo) * (1.0 + 0.14 * self.smooth_nitro);
        let f_t2 = f_t1 * 1.98;
        Self::advance_phase(&mut self.phase_turbo1, f_t1);
        Self::advance_phase(&mut self.phase_turbo2, f_t2);

        let turbo_sig = if profile == EngineProfile::UsAbramsTurbine {
            // Abrams AGT1500: smooth, warm dual-spool turbine hum + filtered intake air whoosh
            let jet_alpha = Self::lp_alpha(520.0 + self.smooth_turbo * 480.0);
            self.jet_lp1 += (white - self.jet_lp1) * jet_alpha;
            self.jet_lp2 += (self.jet_lp1 - self.jet_lp2) * jet_alpha;
            let turbine_tone =
                self.phase_turbo1.sin() * 0.68 + self.phase_turbo2.sin() * 0.22;
            let turbine_air = self.jet_lp2 * 0.85;
            (turbine_tone + turbine_air)
                * turbo_gain
                * (0.48 + 0.75 * self.smooth_turbo + 0.35 * self.smooth_nitro)
        } else {
            // Turbo-diesel spool / T-80U turbine undertone (present smoothly on throttle & acceleration)
            let spool_env = if profile == EngineProfile::RuT80Turbine {
                0.35 + 0.85 * self.smooth_turbo
            } else {
                (self.smooth_turbo * self.smooth_turbo) * (0.45 + 0.55 * self.smooth_load)
            };
            (self.phase_turbo1.sin() * 0.78 + self.phase_turbo2.sin() * 0.18)
                * turbo_gain
                * (spool_env + 0.35 * self.smooth_nitro)
        };

        // Track clatter (tracked tanks) vs. Smooth rubber tire roll hum (wheeled 8x8)
        let move_energy = (self.smooth_speed + self.smooth_steer * 0.32).clamp(0.0, 1.35);
        let chassis_sig = if self.cached_wheeled {
            // Smooth rubber tire road-roll hum (zero metallic clatter)
            let tire_cutoff = 85.0 + move_energy * 165.0;
            let t_alpha = Self::lp_alpha(tire_cutoff);
            self.tire_lp1 += (white - self.tire_lp1) * t_alpha;
            self.tire_lp2 += (self.tire_lp1 - self.tire_lp2) * t_alpha;
            let f_tire = 48.0 + move_energy * 82.0;
            Self::advance_phase(&mut self.phase_tire, f_tire);
            let roll_env = (move_energy * 1.15).min(1.0);
            (self.tire_lp2 * 0.52 + self.phase_tire.sin() * 0.10) * roll_env * 0.36
        } else {
            // Subtle rhythmic steel track link pulse + damped suspension thump
            let f_track = 4.2 + move_energy * 16.0;
            let prev_phase = self.phase_track;
            Self::advance_phase(&mut self.phase_track, f_track);
            if self.phase_track < prev_phase && move_energy > 0.04 {
                self.track_env = 1.0;
            }
            self.track_env *= 0.9962; // ~6ms half-life soft damped link clack

            // Band-pass filtered noise (210..580 Hz) for tactile mechanical track texture
            const TRACK_LP_A: f32 = (580.0 * TAU / SAMPLE_RATE as f32)
                / (1.0 + 580.0 * TAU / SAMPLE_RATE as f32);
            const TRACK_HP_A: f32 = (210.0 * TAU / SAMPLE_RATE as f32)
                / (1.0 + 210.0 * TAU / SAMPLE_RATE as f32);
            self.track_bp_lp += (white - self.track_bp_lp) * TRACK_LP_A;
            self.track_bp_hp += (self.track_bp_lp - self.track_bp_hp) * TRACK_HP_A;
            let clack_noise = self.track_bp_lp - self.track_bp_hp;

            Self::advance_phase(&mut self.track_ring_phase, 118.0 + move_energy * 36.0);
            let link_thump = self.track_ring_phase.sin() * 0.22;

            let move_env = (move_energy * 1.25).min(1.0);
            (clack_noise * 0.65 + link_thump) * self.track_env * move_env * 0.24 * track_scale
        };

        // Sum all layers and apply warm 2-pole master low-pass so nothing ever sounds harsh
        let raw_mix = engine_body * 0.42 + exhaust + turbo_sig + chassis_sig;
        let master_cutoff = 920.0 + self.smooth_rpm * 380.0 + self.smooth_nitro * 260.0;
        let m_alpha = Self::lp_alpha(master_cutoff);
        self.master_lp1 += (raw_mix - self.master_lp1) * m_alpha;
        self.master_lp2 += (self.master_lp1 - self.master_lp2) * m_alpha;

        // Gentle warm saturation and non-fatiguing level staging (sits comfortably under cannon SFX)
        let dynamic_gain = 0.13 + 0.085 * self.smooth_rpm + 0.045 * self.smooth_load + 0.04 * self.smooth_nitro;
        let out = (self.master_lp2 * 1.15).tanh() * dynamic_gain * self.smooth_gain;
        Some(out.clamp(-0.45, 0.45))
    }
}

impl Source for EngineLoopSource {
    #[inline]
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    #[inline]
    fn channels(&self) -> u16 {
        1
    }

    #[inline]
    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    #[inline]
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
