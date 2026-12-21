pub type Ms = u64;

/// Mono 16 kHz f32 samples in [-1, 1].
#[derive(Debug, Clone)]
pub struct Pcm16k {
    pub samples: Vec<f32>,
}

impl Pcm16k {
    pub const RATE: u32 = 16_000;

    pub fn duration_ms(&self) -> Ms {
        (self.samples.len() as u64 * 1000) / Self::RATE as u64
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
