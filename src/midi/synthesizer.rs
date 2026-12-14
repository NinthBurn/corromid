use std::sync::Arc;
use rustysynth_ext::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};
use crate::{config::Config, AppResult};

pub struct MidiSynthesizer {
    sequencer: MidiFileSequencer,
    duration_seconds: f64,
    total_samples: usize,
    processed_samples: usize,
    config: Config,
    clipped_samples: usize,
}

impl MidiSynthesizer {
    pub fn new(midi: Arc<MidiFile>, soundfont: &Arc<SoundFont>, config: Config) -> AppResult<Self> {
        let duration_seconds = midi.get_length();

        if !duration_seconds.is_finite() || duration_seconds < 0.0 {
            return Err("Invalid MIDI duration".into());
        }

        let mut settings = SynthesizerSettings::new(config.sample_rate);

        settings.maximum_polyphony = config.maximum_polyphony;
        settings.enable_reverb_and_chorus = config.enable_reverb_and_chorus;

        let synthesizer = Synthesizer::new(soundfont, &settings)?;
        let mut sequencer = MidiFileSequencer::new(synthesizer);

        sequencer.play(&midi, false);

        let total_samples =
            ((duration_seconds + config.tail_seconds) * config.sample_rate as f64).ceil() as usize;

        Ok(Self {
            sequencer,
            duration_seconds,
            total_samples,
            processed_samples: 0,
            config,
            clipped_samples: 0,
        })
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) -> AppResult<usize> {
        if left.len() != right.len() {
            return Err("Left and right buffers must have equal lengths".into());
        }

        if self.is_finished() {
            return Ok(0);
        }

        let remaining = self.total_samples - self.processed_samples;
        let count = left.len().min(remaining);

        self.sequencer
            .render(&mut left[..count], &mut right[..count]);

        // Apply gain once, before the audio is sent to any writer.
        for samples in [&mut left[..count], &mut right[..count]] {
            for sample in samples {
                *sample *= self.config.volume;

                if *sample > 1.0 || *sample < -1.0 {
                    self.clipped_samples += 1;
                    *sample = sample.clamp(-1.0, 1.0);
                }
            }
        }

        self.processed_samples += count;

        Ok(count)
    }

    // getters
    
    pub fn duration_seconds(&self) -> f64 {
        self.duration_seconds
    }

    pub fn clipped_samples(&self) -> usize {
        self.clipped_samples
    }

    pub fn sample_rate(&self) -> u32 {
        self.config.sample_rate as u32
    }

    pub fn is_finished(&self) -> bool {
        self.processed_samples >= self.total_samples
    }
}
