#[derive(Debug, Clone)]
pub struct Config {
    pub sample_rate: i32,
    pub block_size: usize,
    pub tail_seconds: f64,
    pub volume: f32,
    pub maximum_polyphony: usize,
    pub enable_reverb_and_chorus: bool,
    pub mp3_bitrate: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            block_size: 1_152,
            tail_seconds: 3.0,
            volume: 1.0,
            maximum_polyphony: 128,
            enable_reverb_and_chorus: true,
            mp3_bitrate: 320,
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.sample_rate <= 0 {
            return Err("Sample rate must be positive");
        }

        if self.block_size == 0 {
            return Err("Block size must be positive");
        }

        if !self.tail_seconds.is_finite() || self.tail_seconds < 0.0 {
            return Err("Tail duration must be non-negative");
        }

        if !self.volume.is_finite() || self.volume < 0.0 {
            return Err("Volume must be a finite, non-negative number");
        }

        if self.maximum_polyphony == 0 {
            return Err("Maximum polyphony must be positive");
        }

        Ok(())
    }
}