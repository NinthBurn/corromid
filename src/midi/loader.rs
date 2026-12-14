use rustysynth_ext::{MidiFile, SoundFont};
use std::{fs::File, io::BufReader, sync::Arc};
use crate::AppResult;

pub fn load_soundfont(path: &str) -> AppResult<Arc<SoundFont>> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);

    Ok(Arc::new(SoundFont::new(&mut reader)?))
}

pub fn load_midi(path: &str) -> AppResult<Arc<MidiFile>> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);

    Ok(Arc::new(MidiFile::new(&mut reader)?))
}
