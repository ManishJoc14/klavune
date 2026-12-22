//! Deterministic sample-bank decoding, transient input state and fixed-polyphony mixing.
use serde::{Deserialize, Serialize};

pub const CATEGORIES: usize = 9;
pub const VARIANTS: usize = 4;
pub const VOICES: usize = 48;
pub const PROFILES: [&str; 11] = [
    "Velvet",
    "Obsidian",
    "Crystal",
    "Midnight",
    "Custom",
    "Black ABS",
    "Black PBT",
    "Blue",
    "Brown",
    "Panda",
    "Hako Violet",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub profile: usize,
    pub volume: f32,
    pub pitch: f32,
    pub variation: f32,
    pub polyphony: usize,
    pub category_gain: [f32; CATEGORIES],
    pub excluded_keys: Vec<u16>,
    pub release_volume: f32,
    pub stereo: f32,
    pub enabled: bool,
    pub uniform: bool,
    pub repeat: bool,
    pub startup: bool,
    pub exclusions: Vec<String>,
    pub device: Option<String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            profile: 0,
            volume: 0.5,
            pitch: 1.0,
            variation: 1.0,
            polyphony: VOICES,
            category_gain: [1.0; CATEGORIES],
            excluded_keys: vec![],
            release_volume: 0.45,
            stereo: 0.3,
            enabled: true,
            uniform: false,
            repeat: false,
            startup: false,
            exclusions: Vec::new(),
            device: None,
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(0.65..=1.5).contains(&self.pitch)
            || !(0.0..=1.0).contains(&self.variation)
            || !(1..=VOICES).contains(&self.polyphony)
            || self.category_gain.iter().any(|v| !(0.0..=1.0).contains(v))
            || self.excluded_keys.len() > 255
            || self.excluded_keys.iter().any(|v| *v > 254)
        {
            return Err("invalid advanced audio setting");
        }
        if self.profile >= PROFILES.len() {
            return Err("unknown profile");
        }
        if [self.volume, self.release_volume, self.stereo]
            .iter()
            .any(|x| !x.is_finite() || !(0.0..=1.0).contains(x))
        {
            return Err("audio controls must be between zero and one");
        }
        if self.exclusions.len() > 64
            || self.exclusions.iter().any(|s| {
                s.len() > 128
                    || !s.to_ascii_lowercase().ends_with(".exe")
                    || s.contains(['/', '\\', ':', '\n', '\r'])
            })
        {
            return Err("exclusions must be executable basenames, at most 64");
        }
        if self.device.as_ref().is_some_and(|s| s.len() > 512) {
            return Err("device name too long");
        }
        Ok(())
    }
}

/// Select an acoustic class without translating keys into text.
pub fn category(vk: u16) -> usize {
    match vk {
        0x20 => 1,
        0x0D => 2,
        0x08 => 3,
        0x10 | 0xA0 | 0xA1 => 4,
        0x09 => 5,
        0x1B => 6,
        0x21..=0x28 => 7,
        0x70..=0x87 => 8,
        _ => 0,
    }
}

/// Select a recorded timbre and a stereo location on the physical layout.
pub fn placement(vk: u16) -> (Option<u8>, f32) {
    let slot = match vk {
        65..=90 => Some(vk as u8 - 65),
        48..=57 => Some(vk as u8 - 48 + 26),
        46 => Some(36),
        18 | 164 => Some(37),
        165 => Some(38),
        17 | 162 => Some(39),
        163 => Some(40),
        20 => Some(41),
        91 | 92 => Some(42),
        45 => Some(43),
        36 => Some(44),
        35 => Some(45),
        33 => Some(46),
        34 => Some(47),
        37..=40 => Some(vk as u8 - 37 + 48),
        160 | 161 => Some(vk as u8 - 160 + 52),
        96..=105 => Some(vk as u8 - 96 + 54),
        _ => None,
    };
    let pos = match vk {
        32 => 0.,
        8 | 13 | 33..=46 | 96..=105 | 161 | 163 | 165 => 0.84,
        9 | 17 | 18 | 20 | 27 | 91 | 160 | 162 | 164 => -0.82,
        _ => [
            b"1234567890".as_slice(),
            b"QWERTYUIOP",
            b"ASDFGHJKL",
            b"ZXCVBNM",
        ]
        .iter()
        .find_map(|row| {
            row.iter()
                .position(|k| u16::from(*k) == vk)
                .map(|i| i as f32 * 0.155 - 0.68)
        })
        .unwrap_or(0.0),
    };
    (slot, pos)
}

/// Bounded held-key state. Device identity is transient and never serialized.
pub struct HeldKeys {
    slots: [(usize, u16, usize); 64],
}
impl Default for HeldKeys {
    fn default() -> Self {
        Self {
            slots: [(0, 0, 0); 64],
        }
    }
}
impl HeldKeys {
    pub fn clear(&mut self) {
        self.slots.fill((0, 0, 0));
    }
    pub fn event(
        &mut self,
        device: usize,
        physical: u16,
        up: bool,
        profile: usize,
        repeat: bool,
    ) -> Option<usize> {
        let key = physical.wrapping_add(1);
        let found = self.slots.iter().position(|s| s.1 == key && s.0 == device);
        if up {
            let i = found?;
            let old = self.slots[i].2;
            self.slots[i] = (0, 0, 0);
            Some(old)
        } else if let Some(i) = found {
            repeat.then_some(self.slots[i].2)
        } else {
            let i = self.slots.iter().position(|s| s.1 == 0)?;
            self.slots[i] = (device, key, profile);
            Some(profile)
        }
    }
}

pub struct Bank {
    pub samples: Box<[Box<[f32]>]>,
}
impl Bank {
    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        let count = match bytes.get(..8) {
            Some(b"KEYTONE1") => 72,
            Some(b"KLAVUNE2") => 328,
            _ => return Err("invalid bank signature"),
        };
        let mut offset = 8;
        let mut samples = Vec::with_capacity(count);
        for _ in 0..count {
            let header = bytes
                .get(offset..offset + 4)
                .ok_or("truncated sample length")?;
            let n = u32::from_le_bytes(header.try_into().map_err(|_| "invalid length")?) as usize;
            offset += 4;
            if !(2..=24000).contains(&n) {
                return Err("sample length out of bounds");
            }
            let pcm = bytes
                .get(offset..offset + n * 2)
                .ok_or("truncated sample data")?;
            samples.push(
                pcm.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            );
            offset += n * 2;
        }
        if offset != bytes.len() {
            return Err("unexpected bank data");
        }
        Ok(Self {
            samples: samples.into_boxed_slice(),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SoundEvent {
    pub timbre: Option<u8>,
    pub category: usize,
    pub up: bool,
    pub pan: f32,
    pub epoch: u32,
}
#[derive(Clone, Copy)]
struct Voice {
    sample: usize,
    position: f32,
    step: f32,
    left: f32,
    right: f32,
}
impl Default for Voice {
    fn default() -> Self {
        Self {
            sample: 0,
            position: f32::MAX,
            step: 1.0,
            left: 0.0,
            right: 0.0,
        }
    }
}
/// Owns sample storage; no allocation, locking or destruction in render/trigger.
pub struct Mixer {
    limit: usize,
    variation: f32,
    category_gain: [f32; CATEGORIES],
    bank: Bank,
    voices: [Voice; VOICES],
    last: [usize; 146],
    active: bool,
    cursor: usize,
    random: u32,
    rate: f32,
    gain: f32,
}
impl Mixer {
    pub fn new(bank: Bank, output_rate: u32) -> Self {
        Self {
            limit: VOICES,
            variation: 1.0,
            category_gain: [1.0; CATEGORIES],
            bank,
            voices: [Voice::default(); VOICES],
            last: [0; 146],
            active: false,
            cursor: 0,
            random: 0x5eeda113,
            rate: 48000.0 / output_rate.max(1) as f32,
            gain: 0.0,
        }
    }
    pub fn configured(bank: Bank, rate: u32, s: &Settings) -> Self {
        let mut m = Self::new(bank, rate);
        m.limit = s.polyphony.clamp(1, VOICES);
        m.variation = s.variation;
        m.rate *= s.pitch;
        m.category_gain = s.category_gain;
        m
    }
    pub fn replace_bank(&mut self, bank: Bank) -> Bank {
        self.silence();
        std::mem::replace(&mut self.bank, bank)
    }
    pub fn silence(&mut self) {
        self.active = false;
        self.voices.fill(Voice::default());
    }
    pub fn trigger(&mut self, event: SoundEvent, release: f32, width: f32) {
        self.trigger_spaced(event, release, width, 0);
    }
    pub fn trigger_spaced(&mut self, event: SoundEvent, release: f32, width: f32, order: usize) {
        self.active = true;
        let class = event.category.min(CATEGORIES - 1) * 2 + usize::from(event.up);
        self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
        let variant = (self.last[class] + 1 + (self.random as usize % 3)) % VARIANTS;
        self.last[class] = variant;
        let pan = (event.pan * width).clamp(-1.0, 1.0);
        let gain = self.category_gain[class / 2] * if event.up { release } else { 1.0 };
        let jitter = 1.0 + self.variation * ((self.random >> 16) as f32 / 65535.0 * 0.024 - 0.012);
        let gain = gain * (1.0 - self.variation * (self.random & 255) as f32 / 4250.0);
        let sample = if let Some(slot) = event
            .timbre
            .filter(|i| *i < 64 && self.bank.samples.len() == 328)
        {
            let group = usize::from(slot) * 2 + usize::from(event.up);
            self.last[18 + group] ^= 1;
            72 + group * 2 + self.last[18 + group]
        } else {
            class * VARIANTS + variant
        };
        let slot = self.voices[..self.limit]
            .iter()
            .position(|v| v.position >= self.bank.samples[v.sample].len() as f32)
            .unwrap_or(self.cursor);
        self.voices[slot] = Voice {
            sample,
            position: -(order.min(4) as f32) * 34.0,
            step: self.rate * jitter,
            left: gain * ((1.0 - pan) * 0.5).sqrt(),
            right: gain * ((1.0 + pan) * 0.5).sqrt(),
        };
        self.cursor = (slot + 1) % self.limit;
    }
    pub fn frame(&mut self, volume: f32) -> [f32; 2] {
        self.gain += (volume - self.gain) * 0.002;
        if !self.active {
            return [0.0, 0.0];
        }
        self.active = false;
        let mut out = [0.0f32; 2];
        for v in &mut self.voices[..self.limit] {
            let data = &self.bank.samples[v.sample];
            if v.position < 0.0 {
                self.active = true;
                v.position += v.step;
                continue;
            }
            let i = v.position as usize;
            if i >= data.len().saturating_sub(1) {
                continue;
            }
            self.active = true;
            let fraction = v.position - i as f32;
            let sample = data[i] + (data[i + 1] - data[i]) * fraction;
            out[0] += sample * v.left;
            out[1] += sample * v.right;
            v.position += v.step;
        }
        // Smooth bounded saturation provides deterministic overload protection.
        out.map(|x| {
            let y = x * self.gain;
            y / (1.0 + y.abs())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bank() -> Bank {
        Bank {
            samples: (0..72)
                .map(|_| vec![0.2; 512].into_boxed_slice())
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    }
    #[test]
    fn malformed_banks_rejected() {
        assert!(Bank::decode(b"bad").is_err());
        assert!(Bank::decode(b"KEYTONE1").is_err());
    }
    #[test]
    fn held_profile_pairs_and_repeat() {
        let mut h = HeldKeys::default();
        assert_eq!(h.event(1, 42, false, 0, false), Some(0));
        assert_eq!(h.event(1, 42, false, 1, false), None);
        assert_eq!(h.event(2, 42, false, 2, false), Some(2));
        assert_eq!(h.event(1, 42, true, 3, false), Some(0));
        assert_eq!(h.event(2, 42, true, 3, false), Some(2));
        assert_eq!(h.event(1, 42, true, 0, false), None);
    }
    #[test]
    fn overload_is_bounded_and_finite() {
        let mut m = Mixer::new(bank(), 48000);
        for _ in 0..10000 {
            m.trigger(
                SoundEvent {
                    timbre: None,
                    category: 1,
                    up: false,
                    pan: 0.0,
                    epoch: 0,
                },
                1.0,
                1.0,
            );
        }
        for _ in 0..1024 {
            for x in m.frame(1.0) {
                assert!(x.is_finite() && x.abs() < 1.0);
            }
        }
    }
    #[test]
    fn silence_clears_active_voices() {
        let mut m = Mixer::new(bank(), 48000);
        m.trigger(
            SoundEvent {
                timbre: None,
                category: 0,
                up: false,
                pan: 0.0,
                epoch: 0,
            },
            1.0,
            0.0,
        );
        m.silence();
        assert_eq!(m.frame(1.0), [0.0, 0.0]);
    }
    #[test]
    fn configuration_limits() {
        let mut s = Settings {
            volume: f32::NAN,
            ..Settings::default()
        };
        assert!(s.validate().is_err());
        s.volume = 0.5;
        s.exclusions = vec!["../secret.exe".into()];
        assert!(s.validate().is_err());
    }
    #[test]
    fn chords_keep_independent_attacks_and_rotate_takes() {
        let mut m = Mixer::new(
            Bank::decode(include_bytes!("../../../soundpacks/obsidian/bank.ktb")).unwrap(),
            48000,
        );
        let mut ids = Vec::new();
        for (i, key) in [65, 83, 68, 46, 13, 18, 165, 65].into_iter().enumerate() {
            let (timbre, pan) = placement(key);
            m.trigger_spaced(
                SoundEvent {
                    category: category(key),
                    up: false,
                    pan,
                    timbre,
                    epoch: 0,
                },
                0.5,
                0.5,
                i,
            );
            ids.push(m.voices[i].sample);
        }
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 8);
        assert!(m.voices[1].position < 0.0);
        let mut energy = 0.;
        for _ in 0..1024 {
            let pair = m.frame(0.7);
            energy += pair[0].abs() + pair[1].abs();
        }
        assert!(energy > 1.);
    }
}
