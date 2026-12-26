use std::f32::consts::TAU;
use std::sync::mpsc::{self, SyncSender};
use std::sync::Arc;
use std::thread;

use game_core::protocol::{TankModelId, TankVisualStyle};

const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: usize = 2;
const BUF_FRAMES: usize = 1024; // ~23 ms low-latency buffer
const NUM_BUFFERS: usize = 4;
const MAX_VOICES: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundId {
    Fire105,
    Fire120,
    Fire125,
    RicochetA,
    RicochetB,
    RicochetC,
    Penetration,
    NonPen,
    WallHit,
    Explosion,
    DropPickup,
    MinePlant,
    Nitro,
}

impl SoundId {
    pub fn fire_for_tank(model: TankModelId) -> Self {
        match model.visual_style() {
            TankVisualStyle::SovietEarly
            | TankVisualStyle::T72Series
            | TankVisualStyle::T80U
            | TankVisualStyle::T90MProryv => SoundId::Fire125,
            TankVisualStyle::M48Patton
            | TankVisualStyle::M60Patton
            | TankVisualStyle::Leopard1
            | TankVisualStyle::CenturionVickers => SoundId::Fire105,
            _ => SoundId::Fire120,
        }
    }

    pub fn ricochet_variant(seed: usize) -> Self {
        match seed % 3 {
            0 => SoundId::RicochetA,
            1 => SoundId::RicochetB,
            _ => SoundId::RicochetC,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

struct SoundBank {
    clips: Vec<Arc<Vec<f32>>>,
}

impl SoundBank {
    fn generate() -> Self {
        let clips = vec![
            Arc::new(synth_cannon(165.0, 42.0, 0.52, 0.92, 0.78)), // Fire105 (snappy 105mm L7/M68)
            Arc::new(synth_cannon(135.0, 32.0, 0.68, 1.00, 0.88)), // Fire120 (booming 120mm NATO)
            Arc::new(synth_cannon(118.0, 27.0, 0.78, 1.05, 0.95)), // Fire125 (thunderous 125mm)
            Arc::new(synth_ricochet(2450.0, 620.0, 0.46)),          // RicochetA
            Arc::new(synth_ricochet(2850.0, 780.0, 0.42)),          // RicochetB
            Arc::new(synth_ricochet(2050.0, 520.0, 0.50)),          // RicochetC
            Arc::new(synth_penetration()),                          // Penetration
            Arc::new(synth_non_pen()),                              // NonPen
            Arc::new(synth_wall_hit()),                             // WallHit
            Arc::new(synth_explosion()),                            // Explosion
            Arc::new(synth_drop_pickup()),                          // DropPickup
            Arc::new(synth_mine_plant()),                           // MinePlant
            Arc::new(synth_nitro()),                                // Nitro
        ];
        Self { clips }
    }
}

struct PlayCmd {
    id: SoundId,
    gain: f32,
}

/// Non-blocking polyphonic Windows audio engine powered directly by `winmm.dll`.
/// Never blocks the GPUI render thread and degrades silently if no audio output exists.
pub struct SoundEngine {
    tx: Option<SyncSender<PlayCmd>>,
    ricochet_counter: usize,
}

impl SoundEngine {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel::<PlayCmd>(64);
        let bank = SoundBank::generate();

        #[cfg(target_os = "windows")]
        {
            let _ = thread::Builder::new()
                .name("iron-angle-audio".to_string())
                .spawn(move || {
                    winmm_audio_thread(rx, bank);
                });
            Self {
                tx: Some(tx),
                ricochet_counter: 0,
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = (tx, rx, bank);
            Self {
                tx: None,
                ricochet_counter: 0,
            }
        }
    }

    pub fn play(&self, id: SoundId, gain: f32) {
        if let Some(tx) = &self.tx {
            let _ = tx.try_send(PlayCmd { id, gain });
        }
    }

    pub fn play_fire(&self, model: TankModelId, gain: f32) {
        self.play(SoundId::fire_for_tank(model), gain);
    }

    pub fn play_ricochet(&mut self, gain: f32) {
        let id = SoundId::ricochet_variant(self.ricochet_counter);
        self.ricochet_counter = self.ricochet_counter.wrapping_add(1);
        self.play(id, gain);
    }
}

// =========================================================================
// Procedural Realistic Military Audio Synthesis (44.1 kHz mono f32)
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

/// Realistic tank main gun cannon: supersonic crack + sub-bass shockwave + rolling gunpowder roar + breech clank.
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

        // 1. Sharp supersonic muzzle crack (0..18ms)
        lp_crack += (noise - lp_crack) * 0.48;
        let crack_env = (-t * 145.0).exp();
        let crack = lp_crack * crack_env * 1.15;

        // 2. Massive sub-bass shockwave thump (frequency sweep down)
        let freq = f_end + (f_start - f_end) * (-t * 28.0).exp();
        phase += TAU * freq / sr;
        let body_env = (-t * 9.5).exp();
        let body = phase.sin() * body_env * 0.95 * punch;

        // 3. Rolling gunpowder boom / low-passed shock tail
        lp_roar += (noise - lp_roar) * 0.065;
        let roar_env = (t * 45.0).min(1.0) * (-t * (4.6 / duration.max(0.4))).exp();
        let roar = lp_roar * roar_env * 1.9 * tail_amt;

        // 4. Subtle metallic breechblock clank at ~165ms
        let clank = if t > 0.14 && t < 0.30 {
            let ct = t - 0.14;
            let c_env = (-ct * 38.0).exp();
            ((TAU * 820.0 * ct).sin() * 0.6 + (TAU * 1490.0 * ct).sin() * 0.4) * c_env * 0.12
        } else {
            0.0
        };

        out.push(soft_clip((crack + body + roar + clank) * 0.78));
    }
    out
}

/// Realistic AP shell ricochet: hard steel impact clack + iconic descending Doppler metallic whine.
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

        // Initial steel-on-steel impact ping (0..12ms)
        let clack = noise * (-t * 240.0).exp() * 0.72;
        let ring_hit = (TAU * 3400.0 * t).sin() * (-t * 95.0).exp() * 0.45;

        // Spinning deflected dart whine: downward pitch sweep with subtle spin wobble
        let sweep = (-t * 5.8).exp();
        let wobble = 1.0 + 0.032 * (TAU * 26.0 * t).sin();
        let f1 = (f_end + (f_start - f_end) * sweep) * wobble;
        let f2 = f1 * 1.53; // inharmonic steel overtone
        let f3 = f1 * 2.18;

        ph1 += TAU * f1 / sr;
        ph2 += TAU * f2 / sr;
        ph3 += TAU * f3 / sr;

        let whine_env = (t * 140.0).min(1.0) * (-t * 6.2).exp();
        let whine = (ph1.sin() * 0.62 + ph2.sin() * 0.28 + ph3.sin() * 0.14) * whine_env;

        out.push(soft_clip((clack + ring_hit + whine * 0.85) * 0.76));
    }
    out
}

/// Realistic armor penetration: metallic plate punch/crunch + heavy enclosed internal boom.
fn synth_penetration() -> Vec<f32> {
    let duration = 0.44;
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0xCAFE_BABE);
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();

        // Sharp armor-plate tearing crunch (0..30ms)
        let crunch_env = (-t * 85.0).exp();
        let metal_tear = ((TAU * 1120.0 * t).sin() * 0.5 + (TAU * 1840.0 * t).sin() * 0.5)
            * (-t * 65.0).exp()
            * 0.45;
        let crunch = noise * crunch_env * 0.95 + metal_tear;

        // Enclosed internal hull detonation thud
        let freq = 36.0 + 130.0 * (-t * 22.0).exp();
        phase += TAU * freq / sr;
        let boom = phase.sin() * (-t * 10.5).exp() * 0.90;

        lp += (noise - lp) * 0.09;
        let debris = lp * (-t * 9.0).exp() * 1.45;

        out.push(soft_clip((crunch + boom + debris) * 0.78));
    }
    out
}

/// Dull heavy steel non-penetration thud.
fn synth_non_pen() -> Vec<f32> {
    let duration = 0.22;
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x55AA_3311);
    let mut phase = 0.0_f32;
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let freq = 75.0 + 180.0 * (-t * 45.0).exp();
        phase += TAU * freq / sr;
        let thud = phase.sin() * (-t * 22.0).exp() * 0.85;
        let clang = (TAU * 680.0 * t).sin() * (-t * 40.0).exp() * 0.35;
        let grit = rng.next_f32() * (-t * 120.0).exp() * 0.45;
        out.push(soft_clip((thud + clang + grit) * 0.65));
    }
    out
}

/// Concrete/obstacle shell impact.
fn synth_wall_hit() -> Vec<f32> {
    let duration = 0.24;
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x7711_2233);
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();
        lp += (noise - lp) * 0.16;
        let impact = lp * (-t * 18.0).exp() * 1.3;
        let dust = noise * (-t * 60.0).exp() * 0.45;
        out.push(soft_clip((impact + dust) * 0.55));
    }
    out
}

/// Deep tank destruction / anti-tank mine explosion.
fn synth_explosion() -> Vec<f32> {
    let duration = 0.92;
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0xDEAD_BEEF);
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.next_f32();
        let freq = 22.0 + 82.0 * (-t * 14.0).exp();
        phase += TAU * freq / sr;
        let sub = phase.sin() * (-t * 4.8).exp() * 1.05;
        lp += (noise - lp) * 0.055;
        let rumble = lp * (-t * 3.4).exp() * 2.2;
        let snap = noise * (-t * 80.0).exp() * 0.9;
        out.push(soft_clip((sub + rumble + snap) * 0.85));
    }
    out
}

/// Crisp dual-tone supply drop pickup chime.
fn synth_drop_pickup() -> Vec<f32> {
    let duration = 0.26;
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let f = if t < 0.09 { 660.0 } else { 990.0 };
        let local_t = if t < 0.09 { t } else { t - 0.09 };
        let env = (local_t * 180.0).min(1.0) * (-local_t * 14.0).exp();
        let tone = ((TAU * f * t).sin() * 0.7 + (TAU * f * 2.0 * t).sin() * 0.2) * env;
        out.push(tone * 0.45);
    }
    out
}

/// Mechanical stealth mine arming click-beep.
fn synth_mine_plant() -> Vec<f32> {
    let duration = 0.18;
    let n = (SAMPLE_RATE as f32 * duration) as usize;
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

/// Punchy short nitro turbine whoosh.
fn synth_nitro() -> Vec<f32> {
    let duration = 0.55;
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(0x2026_1227);
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let sr = SAMPLE_RATE as f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let env = (t * 25.0).min(1.0) * (-t * 4.2).exp();
        let freq = 220.0 + 680.0 * (1.0 - (-t * 7.0).exp());
        phase += TAU * freq / sr;
        let turbine = phase.sin() * 0.35;
        let noise = rng.next_f32();
        lp += (noise - lp) * 0.22;
        out.push(soft_clip((turbine + lp * 0.95) * env * 0.65));
    }
    out
}

// =========================================================================
// Native Windows winmm.dll Polyphonic Ring-Buffer Mixer (Zero External Crates)
// =========================================================================

#[cfg(target_os = "windows")]
mod winmm {
    use std::ffi::c_void;

    pub type HWAVEOUT = *mut c_void;
    pub type MMRESULT = u32;

    pub const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
    pub const WAVE_FORMAT_PCM: u16 = 1;
    pub const WHDR_DONE: u32 = 0x0000_0001;

    #[repr(C)]
    pub struct WAVEFORMATEX {
        pub w_format_tag: u16,
        pub n_channels: u16,
        pub n_samples_per_sec: u32,
        pub n_avg_bytes_per_sec: u32,
        pub n_block_align: u16,
        pub w_bits_per_sample: u16,
        pub cb_size: u16,
    }

    #[repr(C)]
    pub struct WAVEHDR {
        pub lp_data: *mut u8,
        pub dw_buffer_length: u32,
        pub dw_bytes_recorded: u32,
        pub dw_user: usize,
        pub dw_flags: u32,
        pub dw_loops: u32,
        pub lp_next: *mut WAVEHDR,
        pub reserved: usize,
    }

    #[link(name = "winmm")]
    extern "system" {
        pub fn waveOutOpen(
            phwo: *mut HWAVEOUT,
            u_device_id: u32,
            pwfx: *const WAVEFORMATEX,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> MMRESULT;
        pub fn waveOutPrepareHeader(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> MMRESULT;
        pub fn waveOutWrite(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> MMRESULT;
        pub fn waveOutUnprepareHeader(hwo: HWAVEOUT, pwh: *mut WAVEHDR, cbwh: u32) -> MMRESULT;
        pub fn waveOutClose(hwo: HWAVEOUT) -> MMRESULT;
    }
}

#[cfg(target_os = "windows")]
struct ActiveVoice {
    samples: Arc<Vec<f32>>,
    pos: usize,
    gain: f32,
}

#[cfg(target_os = "windows")]
fn winmm_audio_thread(rx: mpsc::Receiver<PlayCmd>, bank: SoundBank) {
    use std::mem::size_of;
    use std::ptr::null_mut;
    use std::time::Duration;
    use winmm::*;

    let fmt = WAVEFORMATEX {
        w_format_tag: WAVE_FORMAT_PCM,
        n_channels: CHANNELS as u16,
        n_samples_per_sec: SAMPLE_RATE,
        n_avg_bytes_per_sec: SAMPLE_RATE * (CHANNELS as u32) * 2,
        n_block_align: (CHANNELS as u16) * 2,
        w_bits_per_sample: 16,
        cb_size: 0,
    };

    let mut hwo: HWAVEOUT = null_mut();
    let res = unsafe { waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, 0, 0, 0) };
    if res != 0 || hwo.is_null() {
        return;
    }

    let mut pcm_bufs: Vec<Vec<i16>> = (0..NUM_BUFFERS)
        .map(|_| vec![0i16; BUF_FRAMES * CHANNELS])
        .collect();
    let mut headers: Vec<WAVEHDR> = pcm_bufs
        .iter_mut()
        .map(|b| WAVEHDR {
            lp_data: b.as_mut_ptr() as *mut u8,
            dw_buffer_length: (b.len() * size_of::<i16>()) as u32,
            dw_bytes_recorded: 0,
            dw_user: 0,
            dw_flags: WHDR_DONE,
            dw_loops: 0,
            lp_next: null_mut(),
            reserved: 0,
        })
        .collect();

    unsafe {
        for hdr in &mut headers {
            let _ = waveOutPrepareHeader(hwo, hdr, size_of::<WAVEHDR>() as u32);
            hdr.dw_flags |= WHDR_DONE;
        }
    }

    let mut voices: Vec<ActiveVoice> = Vec::with_capacity(MAX_VOICES);

    loop {
        // Drain newly triggered sounds
        loop {
            match rx.try_recv() {
                Ok(cmd) => {
                    if voices.len() >= MAX_VOICES {
                        voices.remove(0);
                    }
                    voices.push(ActiveVoice {
                        samples: Arc::clone(&bank.clips[cmd.id.index()]),
                        pos: 0,
                        gain: cmd.gain.clamp(0.05, 1.5),
                    });
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    unsafe {
                        for hdr in &mut headers {
                            let _ = waveOutUnprepareHeader(hwo, hdr, size_of::<WAVEHDR>() as u32);
                        }
                        let _ = waveOutClose(hwo);
                    }
                    return;
                }
            }
        }

        // If idle with no active voices, block until next sound command (0% CPU!)
        if voices.is_empty() {
            match rx.recv() {
                Ok(cmd) => {
                    voices.push(ActiveVoice {
                        samples: Arc::clone(&bank.clips[cmd.id.index()]),
                        pos: 0,
                        gain: cmd.gain.clamp(0.05, 1.5),
                    });
                }
                Err(_) => break,
            }
            continue;
        }

        let mut submitted_any = false;
        for idx in 0..NUM_BUFFERS {
            let is_done = (headers[idx].dw_flags & WHDR_DONE) != 0;
            if !is_done {
                continue;
            }
            let buf = &mut pcm_bufs[idx];
            for frame in 0..BUF_FRAMES {
                let mut mix = 0.0_f32;
                for v in &mut voices {
                    if v.pos < v.samples.len() {
                        mix += v.samples[v.pos] * v.gain;
                        v.pos += 1;
                    }
                }
                let clamped = (mix.tanh() * 29_500.0) as i16;
                buf[frame * 2] = clamped;
                buf[frame * 2 + 1] = clamped;
            }
            voices.retain(|v| v.pos < v.samples.len());

            unsafe {
                headers[idx].dw_flags &= !WHDR_DONE;
                let _ = waveOutWrite(hwo, &mut headers[idx], size_of::<WAVEHDR>() as u32);
            }
            submitted_any = true;
            if voices.is_empty() {
                break;
            }
        }

        if !submitted_any {
            thread::sleep(Duration::from_millis(6));
        }
    }

    unsafe {
        for hdr in &mut headers {
            let _ = waveOutUnprepareHeader(hwo, hdr, size_of::<WAVEHDR>() as u32);
        }
        let _ = waveOutClose(hwo);
    }
}
