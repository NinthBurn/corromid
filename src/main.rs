mod audio;
mod config;
mod midi;

use std::{env, error::Error};

use audio::create_writer;
use config::Config;
use midi::{
    loader::{load_midi, load_soundfont},
    synthesizer::MidiSynthesizer,
};

type AppResult<T> = Result<T, Box<dyn Error>>;

fn convert(
    midi_path: &str,
    soundfont_path: &str,
    output_path: &str,
    config: Config,
) -> AppResult<()> {
    println!("Loading SoundFont and MIDI file...");
    let soundfont = load_soundfont(soundfont_path)?;
    let midi = load_midi(midi_path)?;

    println!("Rendering audio...");

    let mut synthesizer = MidiSynthesizer::new(midi, &soundfont, config.clone())?;
    let mut writer = create_writer(output_path, synthesizer.sample_rate(), config.mp3_bitrate)?;

    let mut left = vec![0.0f32; config.block_size];
    let mut right = vec![0.0f32; config.block_size];

    while !synthesizer.is_finished() {
        let count = synthesizer.render(&mut left, &mut right)?;

        if count == 0 {
            break;
        }

        writer.write_samples(&left[..count], &right[..count])?;
    }

    writer.finish()?;

    println!(
        "MIDI duration: {:.2} seconds",
        synthesizer.duration_seconds()
    );

    let clipped = synthesizer.clipped_samples();
    if clipped > 0 {
        println!(
            "Warning: {} samples clipped. Consider reducing --volume.",
            clipped
        );
    }

    println!("Conversion completed!");
    println!("Output: {}", output_path);

    Ok(())
}

fn main() -> AppResult<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 4 {
        println!(
            "Usage: corromid <input.mid> <soundfont.sf2> <output.mp3|wav> \n\
                \t[--volume <value>] [--sample-rate <rate>] [--bitrate <kbps>]"
        );

        return Ok(());
    }

    let mut config = Config::default();

    let mut i = 4;

    while i < args.len() {
        match args[i].as_str() {
            "--volume" => {
                i += 1;
                config.volume = args.get(i).ok_or("--volume requires a value")?.parse()?;
                if config.volume < 0.0 || config.volume > 2.0 {
                    return Err(format!("Volume must be in range [0.0, 2.0]; received: {}", config.volume).into());
                }
            }

            "--sample-rate" => {
                i += 1;
                config.sample_rate = args
                    .get(i)
                    .ok_or("--sample-rate requires a value")?
                    .parse()?;
            }

            "--bitrate" => {
                i += 1;
                config.mp3_bitrate = args.get(i).ok_or("--bitrate requires a value")?.parse()?;
            }

            option => {
                return Err(format!("Unknown option: {option}").into());
            }
        }

        i += 1;
    }

    config.validate()?;

    convert(&args[1], &args[2], &args[3], config)
}
