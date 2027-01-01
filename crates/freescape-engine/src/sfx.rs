//! FCL SOUND/SYNCSND playback — a Rust mirror of `vr-sound.js`
//! (SOUND_TABLE + playSoundEffect) with ScummVM
//! `FreescapeEngine::stopAllSounds` (sound.cpp:451-454) semantics: the
//! FIRST sound of a condition stream cuts whatever is still ringing.
//!
//! The original Castle Master sample bank lives in a separate data file we
//! don't have, so every id is synthesised (square/saw/triangle/sine with an
//! exponential decay envelope, exactly like the WebAudio JS port).
//!
//! rodio 0.23 API: one `MixerDeviceSink` (owns the device) + one `Player`
//! per sound, tracked in `live` so `stop_all` can cut them.
//!
//! Headless safety: `SoundBank::new()` returns `None` when no audio device
//! exists (CI / smoke runs) and every method then does nothing.

use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::collections::HashMap;
use std::num::NonZero;
use std::time::Duration;

/// The original's sound for walking into something (movement.cpp:1043, DOS).
pub const BUMP: u8 = 32;
const SAMPLE_RATE: u32 = 44100;
/// vr-sound.js BASE_SFX_GAIN.
const BASE_GAIN: f32 = 0.15;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wave {
    Square,
    Saw,
    Triangle,
    Sine,
}

struct SoundDef {
    freq: f32,
    dur: f32,
    wave: Wave,
    slide_to: Option<f32>,
}

/// SOUND_TABLE from vr-sound.js (ScummVM Castle ids, approximate envelopes), and the bump.
fn def_for(id: u8) -> SoundDef {
    match id {
        1 => SoundDef { freq: 220.0, dur: 0.04, wave: Wave::Square, slide_to: None },               // step
        2 => SoundDef { freq: 1200.0, dur: 0.06, wave: Wave::Square, slide_to: None },              // shoot
        3 => SoundDef { freq: 80.0, dur: 0.10, wave: Wave::Saw, slide_to: None },                   // hit
        4 => SoundDef { freq: 880.0, dur: 0.18, wave: Wave::Triangle, slide_to: Some(1760.0) },     // collect
        BUMP => SoundDef { freq: 90.0, dur: 0.06, wave: Wave::Triangle, slide_to: Some(50.0) },     // walked into something
        5 => SoundDef { freq: 110.0, dur: 0.30, wave: Wave::Saw, slide_to: None },                  // ghost growl
        6 => SoundDef { freq: 660.0, dur: 0.10, wave: Wave::Square, slide_to: None },               // door open
        7 => SoundDef { freq: 200.0, dur: 0.20, wave: Wave::Saw, slide_to: Some(80.0) },            // door close
        8 => SoundDef { freq: 440.0, dur: 0.06, wave: Wave::Triangle, slide_to: None },             // generic blip
        9 => SoundDef { freq: 523.0, dur: 0.22, wave: Wave::Triangle, slide_to: None },             // game start
        13 => SoundDef { freq: 60.0, dur: 0.35, wave: Wave::Sine, slide_to: None },                 // stinger
        // Unknown ids: the JS default.
        _ => SoundDef { freq: 440.0, dur: 0.05, wave: Wave::Square, slide_to: None },
    }
}

fn synthesize(def: &SoundDef) -> Vec<f32> {
    let n = (def.dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    let tau = 2.0 * std::f32::consts::PI;
    let attack = 0.005 * SAMPLE_RATE as f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        // Exponential pitch slide (JS: exponentialRampToValueAtTime).
        let f = match def.slide_to {
            Some(to) => def.freq * (to / def.freq).powf((t / def.dur).min(1.0)),
            None => def.freq,
        };
        phase += tau * f / SAMPLE_RATE as f32;
        if phase >= tau {
            phase -= tau;
        }
        let s = match def.wave {
            Wave::Square => {
                if phase < std::f32::consts::PI {
                    1.0
                } else {
                    -1.0
                }
            }
            Wave::Saw => 2.0 * (phase / tau) - 1.0,
            Wave::Triangle => {
                let p = phase / std::f32::consts::PI;
                if p < 1.0 {
                    2.0 * p - 1.0
                } else {
                    3.0 - 2.0 * p
                }
            }
            Wave::Sine => phase.sin(),
        };
        // Envelope: linear attack to 1.0 over 5 ms, then exponential decay
        // to 0.0001 by the end (JS: two exponentialRampToValueAtTime calls).
        let g = if (i as f32) < attack {
            i as f32 / attack
        } else {
            let prog = ((t - 0.005) / (def.dur - 0.005).max(1e-3)).clamp(0.0, 1.0);
            0.0001f32.powf(prog)
        };
        out.push(s * g * BASE_GAIN);
    }
    out
}

/// One-shot mono sample source.
struct SampleSource {
    samples: Vec<f32>,
    idx: usize,
}

impl Iterator for SampleSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let s = self.samples.get(self.idx).copied();
        if s.is_some() {
            self.idx += 1;
        }
        s
    }
}

impl Source for SampleSource {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.idx))
    }
    fn channels(&self) -> rodio::ChannelCount {
        NonZero::new(1).unwrap()
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        NonZero::new(SAMPLE_RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Synthesised SFX bank. `new()` returns `None` when no audio device
/// exists — the engine then simply stays silent (headless-safe).
pub struct SoundBank {
    _sink: MixerDeviceSink,
    /// Players for sounds that may still be ringing.
    live: Vec<Player>,
    cache: HashMap<u8, Vec<f32>>,
}

impl SoundBank {
    /// Probe the default output device; `None` when unavailable (headless).
    pub fn new() -> Option<Self> {
        // In a browser without sound cpal panics, where other systems give an error.
        #[cfg(target_family = "wasm")]
        if !js_sys::Reflect::has(&js_sys::global(), &"AudioContext".into()).unwrap_or(false) {
            return None;
        }
        let sink = DeviceSinkBuilder::open_default_sink().ok()?;
        Some(Self {
            _sink: sink,
            live: Vec::new(),
            cache: HashMap::new(),
        })
    }

    /// ScummVM stopAllSounds: cut everything still ringing.
    pub fn stop_all(&mut self) {
        for p in &self.live {
            p.stop();
        }
        self.live.clear();
    }

    /// Play one sound id (synthesised, cached). Does NOT stop previous
    /// sounds — the caller decides when to cut (first-of-stream rule).
    pub fn play(&mut self, id: u8) {
        if !self.cache.contains_key(&id) {
            let s = synthesize(&def_for(id));
            self.cache.insert(id, s);
        }
        let samples = self.cache[&id].clone();
        let mixer = self._sink.mixer();
        let player = Player::connect_new(mixer);
        player.append(SampleSource { samples, idx: 0 });
        player.play();
        self.live.retain(|p| !p.empty());
        self.live.push(player);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_covers_known_ids() {
        for id in [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 13, 99] {
            let d = def_for(id);
            assert!(d.dur > 0.0 && d.freq > 0.0);
        }
        assert_eq!(def_for(99).freq, 440.0); // JS default for unknown ids
    }

    #[test]
    fn synthesis_shapes() {
        let s = synthesize(&def_for(4));
        assert_eq!(s.len(), (0.18 * 44100.0) as usize);
        // Attack ramp: first sample ~0, mid sample louder, tail quiet.
        assert!(s[0].abs() < 0.01);
        let mid = s.len() / 2;
        assert!(s[mid].abs() > s[0].abs());
        assert!(s[s.len() - 1].abs() < s[mid].abs());
        // Slide-up id 4 is longer than the default blip.
        let s8 = synthesize(&def_for(8));
        assert!(s8.len() < s.len());
    }
}
