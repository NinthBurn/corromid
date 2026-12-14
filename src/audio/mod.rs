pub mod mp3;
pub mod wav;

use crate::AppResult;
use std::path::Path;

pub trait AudioWriter {
    fn write_samples(&mut self, left: &[f32], right: &[f32]) -> AppResult<()>;

    fn finish(&mut self) -> AppResult<()>;
}

pub fn create_writer(
    path: &str,
    sample_rate: u32,
    mp3_bitrate: u32,
) -> AppResult<Box<dyn AudioWriter>> {
    let extension = Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match extension.as_str() {
        "mp3" => Ok(Box::new(mp3::Mp3Writer::new(
            path,
            sample_rate,
            mp3_bitrate,
        )?)),

        "wav" => Ok(Box::new(wav::WavWriter::new(path, sample_rate)?)),

        _ => Err(
            format!("Unsupported output format: .{extension}. Supported formats: mp3, wav").into(),
        ),
    }
}
