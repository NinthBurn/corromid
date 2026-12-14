use std::{
    fs::File,
    io::{Seek, SeekFrom, Write},
};

use super::AudioWriter;
use crate::AppResult;
use rusty_mp3::{Error as Mp3Error, Mp3Encoder, Mp3EncoderConfig};

pub struct Mp3Writer {
    encoder: Mp3Encoder,
    output: File,
    sample_rate: u32,
    first_packet_len: Option<usize>,
    finished: bool,
}

impl Mp3Writer {
    pub fn new(path: &str, sample_rate: u32, bitrate_kbps: u32) -> AppResult<Self> {
        let config = Mp3EncoderConfig {
            bitrate_kbps,
            vbr_quality: None,
        };

        Ok(Self {
            encoder: Mp3Encoder::new(config),
            output: File::create(path)?,
            sample_rate,
            first_packet_len: None,
            finished: false,
        })
    }

    fn drain_encoder(&mut self) -> AppResult<()> {
        loop {
            match self.encoder.next_packet() {
                Ok(packet) => {
                    if self.first_packet_len.is_none() {
                        self.first_packet_len = Some(packet.len());
                    }

                    self.output.write_all(&packet)?;
                }

                Err(Mp3Error::Again) | Err(Mp3Error::Eof) => break,

                Err(error) => return Err(Box::new(error)),
            }
        }

        Ok(())
    }
}

impl AudioWriter for Mp3Writer {
    fn write_samples(&mut self, left: &[f32], right: &[f32]) -> AppResult<()> {
        if self.finished {
            return Err("MP3 writer has already been finalized".into());
        }

        if left.len() != right.len() {
            return Err("Left and right buffers must have equal lengths".into());
        }

        let mut interleaved = Vec::with_capacity(left.len() * 2);

        for (&l, &r) in left.iter().zip(right.iter()) {
            interleaved.push(l);
            interleaved.push(r);
        }

        self.encoder
            .push_pcm_f32(&interleaved, 2, self.sample_rate)?;

        self.drain_encoder()
    }

    fn finish(&mut self) -> AppResult<()> {
        if self.finished {
            return Ok(());
        }

        self.encoder.finish();
        self.drain_encoder()?;

        // Update the first frame with the final Xing/Info tag.
        if let Some(tag) = self.encoder.lame_tag_frame() {
            if Some(tag.len()) != self.first_packet_len {
                return Err("Unexpected MP3 header size".into());
            }

            self.output.seek(SeekFrom::Start(0))?;
            self.output.write_all(&tag)?;
        }

        self.output.flush()?;
        self.finished = true;

        Ok(())
    }
}
