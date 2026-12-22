use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_queue::ArrayQueue;
use sound_core::{Bank, Mixer, Settings, SoundEvent};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
};

static BANKS: [&[u8]; 11] = [
    include_bytes!("../../../soundpacks/velvet/bank.ktb"),
    include_bytes!("../../../soundpacks/obsidian/bank.ktb"),
    include_bytes!("../../../soundpacks/crystal/bank.ktb"),
    include_bytes!("../../../soundpacks/midnight/bank.ktb"),
    b"",
    include_bytes!("../../../soundpacks/black-abs/bank.ktb"),
    include_bytes!("../../../soundpacks/black-pbt/bank.ktb"),
    include_bytes!("../../../soundpacks/blue/bank.ktb"),
    include_bytes!("../../../soundpacks/brown/bank.ktb"),
    include_bytes!("../../../soundpacks/panda/bank.ktb"),
    include_bytes!("../../../soundpacks/hako-violet/bank.ktb"),
];
pub struct Controls {
    pending: ArrayQueue<Bank>,
    retired: ArrayQueue<Bank>,
    pub volume: AtomicU32,
    pub release: AtomicU32,
    pub stereo: AtomicU32,
    pub enabled: AtomicBool,
    pub epoch: AtomicU32,
    pub callbacks: AtomicU64,
    pub max_callback_ns: AtomicU64,
    pub dropped: AtomicU64,
}
impl Controls {
    pub fn new(s: &Settings) -> Self {
        Self {
            pending: ArrayQueue::new(1),
            retired: ArrayQueue::new(2),
            volume: AtomicU32::new(s.volume.to_bits()),
            release: AtomicU32::new(s.release_volume.to_bits()),
            stereo: AtomicU32::new(s.stereo.to_bits()),
            enabled: AtomicBool::new(s.enabled),
            epoch: AtomicU32::new(0),
            callbacks: AtomicU64::new(0),
            max_callback_ns: AtomicU64::new(0),
            dropped: AtomicU64::new(0),
        }
    }
    pub fn reclaim(&self) {
        while self.retired.pop().is_some() {}
    }
    pub fn change_bank(&self, profile: usize) -> Result<(), String> {
        self.reclaim();
        let next = bank(profile)?;
        drop(self.pending.force_push(next));
        Ok(())
    }
    pub fn reset_banks(&self) {
        self.reclaim();
        drop(self.pending.pop());
    }
    pub fn update(&self, s: &Settings) {
        self.volume.store(s.volume.to_bits(), Ordering::Relaxed);
        self.release
            .store(s.release_volume.to_bits(), Ordering::Relaxed);
        self.stereo.store(s.stereo.to_bits(), Ordering::Relaxed);
        if self.enabled.swap(s.enabled, Ordering::AcqRel) != s.enabled {
            self.epoch.fetch_add(1, Ordering::AcqRel);
        }
    }
}
pub struct Audio {
    pub _stream: cpal::Stream,
    pub rate: u32,
    pub channels: u16,
}
pub fn devices() -> Vec<String> {
    let host = cpal::default_host();
    host.output_devices()
        .map(|ds| {
            ds.filter_map(|d| d.description().ok().map(|n| n.name().to_owned()))
                .collect()
        })
        .unwrap_or_default()
}
pub fn bank(profile: usize) -> Result<Bank, String> {
    if profile == 4 {
        use std::io::Read;
        let mut data = Vec::new();
        let file = std::fs::File::open(super::platform::config_dir().join("custom.ktb"))
            .map_err(|_| "Custom bank missing. Select a built-in profile and reconnect audio.")?;
        file.take(3_456_297)
            .read_to_end(&mut data)
            .map_err(|_| "Cannot read bank")?;
        return Bank::decode(&data).map_err(str::to_owned);
    }
    Bank::decode(BANKS.get(profile).ok_or("unknown profile")?).map_err(str::to_owned)
}
pub fn open(
    s: &Settings,
    q: Arc<ArrayQueue<SoundEvent>>,
    c: Arc<Controls>,
    notify: isize,
) -> Result<Audio, String> {
    let host = cpal::default_host();
    let device = if let Some(name) = &s.device {
        host.output_devices()
            .map_err(|e| e.to_string())?
            .find(|d| d.description().ok().is_some_and(|n| n.name() == name))
            .ok_or("selected audio device is unavailable; choose another output")?
    } else {
        host.default_output_device()
            .ok_or("no default audio output; connect headphones and reconnect audio")?
    };
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let config = supported.config();
    let rate = config.sample_rate;
    let channels = config.channels;
    let mixer = Mixer::configured(bank(s.profile)?, rate, s);
    let stream = match format {
        cpal::SampleFormat::F32 => build::<f32>(&device, config, q, c, mixer, notify),
        cpal::SampleFormat::I16 => build::<i16>(&device, config, q, c, mixer, notify),
        cpal::SampleFormat::U16 => build::<u16>(&device, config, q, c, mixer, notify),
        _ => {
            return Err(
                "unsupported output sample format; select a standard shared-mode device".into(),
            );
        }
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(Audio {
        _stream: stream,
        rate,
        channels,
    })
}
fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    q: Arc<ArrayQueue<SoundEvent>>,
    c: Arc<Controls>,
    mut mixer: Mixer,
    notify: isize,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    let channels = config.channels as usize;
    let mut epoch = c.epoch.load(Ordering::Acquire);
    let mut delayed_return = None;
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                let start = std::time::Instant::now();
                let current = c.epoch.load(Ordering::Acquire);
                let enabled = c.enabled.load(Ordering::Acquire);
                if current != epoch || !enabled {
                    mixer.silence();
                    epoch = current;
                }
                // The UI owns reclamation. Keep a failed return until a future buffer.
                if let Some(old) = delayed_return.take() {
                    delayed_return = c.retired.push(old).err();
                }
                if delayed_return.is_none()
                    && let Some(next) = c.pending.pop()
                {
                    delayed_return = c.retired.push(mixer.replace_bank(next)).err();
                }
                let release = f32::from_bits(c.release.load(Ordering::Relaxed));
                let stereo = f32::from_bits(c.stereo.load(Ordering::Relaxed));
                for order in 0..256 {
                    let Some(event) = q.pop() else {
                        break;
                    };
                    if enabled && event.epoch == epoch {
                        mixer.trigger_spaced(event, release, stereo, order);
                    }
                }
                let volume = if enabled {
                    f32::from_bits(c.volume.load(Ordering::Relaxed))
                } else {
                    0.0
                };
                for frame in data.chunks_mut(channels) {
                    let pair = mixer.frame(volume);
                    for (i, sample) in frame.iter_mut().enumerate() {
                        *sample = T::from_sample(if channels == 1 {
                            (pair[0] + pair[1]) * 0.5
                        } else if i < 2 {
                            pair[i]
                        } else {
                            0.0
                        });
                    }
                }
                c.callbacks.fetch_add(1, Ordering::Relaxed);
                c.max_callback_ns.fetch_max(
                    start.elapsed().as_nanos().min(u64::MAX as u128) as u64,
                    Ordering::Relaxed,
                );
            },
            move |err| {
                if !matches!(
                    err.kind(),
                    cpal::ErrorKind::RealtimeDenied | cpal::ErrorKind::Xrun
                ) {
                    super::platform::audio_failed(notify)
                }
            },
            None,
        )
        .map_err(|e| e.to_string())
}

pub fn benchmark() -> Result<String, String> {
    let start = std::time::Instant::now();
    let mut mixer = Mixer::new(bank(0)?, 48000);
    let init = start.elapsed();
    let start = std::time::Instant::now();
    let mut peak = 0.0f32;
    for n in 0..10000 {
        mixer.trigger(
            SoundEvent {
                timbre: None,
                category: n % 9,
                up: n % 2 == 0,
                pan: 0.0,
                epoch: 0,
            },
            0.45,
            0.3,
        );
        for _ in 0..48 {
            for v in mixer.frame(0.5) {
                peak = peak.max(v.abs());
            }
        }
    }
    Ok(format!(
        "{{\"events\":10000,\"rendered_frames\":480000,\"elapsed_ms\":{:.3},\"bank_decode_ms\":{:.3},\"peak\":{:.6}}}",
        start.elapsed().as_secs_f64() * 1000.0,
        init.as_secs_f64() * 1000.0,
        peak
    ))
}
