use hound;

use super::AudioWriter;
use crate::AppResult;
use std::fs::File;
use std::io::BufWriter;

pub struct WavWriter {
    writer: Option<hound::WavWriter<BufWriter<File>>>,
}

impl WavWriter {
    pub fn new(path: &str, sample_rate: u32) -> AppResult<Self> {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate,
            bits_per_sample: 24,
            sample_format: hound::SampleFormat::Int,
        };

        let writer = hound::WavWriter::create(path, spec)?;

        Ok(Self {
            writer: Some(writer),
        })
    }
}

impl AudioWriter for WavWriter {
    fn write_samples(&mut self, left: &[f32], right: &[f32]) -> AppResult<()> {
        const MAX_24BIT_NUM: f32 = 8_388_607.0;

        if left.len() != right.len() {
            return Err("Left and right buffers must have equal lengths".into());
        }

        let writer = self
            .writer
            .as_mut()
            .ok_or("WAV writer has already been finalized")?;

        for (&l, &r) in left.iter().zip(right.iter()) {
            for sample in [l, r] {
                let sample = sample.clamp(-1.0, 1.0);
                let pcm = (sample * MAX_24BIT_NUM).round() as i32;

                writer.write_sample(pcm)?;
            }
        }

        Ok(())
    }

    fn finish(&mut self) -> AppResult<()> {
        if let Some(writer) = self.writer.take() {
            writer.finalize()?;
        }

        Ok(())
    }
}
