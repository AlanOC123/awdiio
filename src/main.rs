//! Records a WAV file (roughly 3 seconds long) using the default input device and config.
//!
//! The input data is recorded to "$CARGO_MANIFEST_DIR/recorded.wav".

#[allow(unused_imports)]
use std::{
    default, fs::File, io::BufWriter, sync::{Arc, Mutex}, thread::sleep
};

#[allow(unused_imports)]
use anyhow::Error as AnyhowError;

#[allow(unused_imports)]
use clap::Parser;

#[allow(unused_imports)]
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    Error, ErrorKind, FromSample, HostId, Sample, SampleFormat, SupportedStreamConfig,
};

use awdiio::{
    get_blackhole_device,
    get_device_input_config,
    wav_spec_from_config,
    write_input_data,
    AudioError
};

fn run() -> Result<(), AudioError> {
    // Pick the device
    let device = get_blackhole_device()?;

    // Ask for the format
    let config = get_device_input_config(&device)?;

    // Open a matching file
    const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/recorded.wav");

    // From lib.rs
    let spec = wav_spec_from_config(&config);
    println!("Spec: {spec:?}");

    let writer = hound::WavWriter::create(PATH, spec)?;
    let writer = Arc::new(Mutex::new(Some(writer)));
    let writer2 = writer.clone();

    let err_fn = move |err: cpal::Error| {
        use cpal::ErrorKind::*;
        match err.kind() {
            Xrun => {
                eprintln!("Potential Audio Glitch. Buffer over/underrun found.");
            },
            DeviceChanged => {
                eprintln!("Device changed mid stream.")
            },
            RealtimeDenied => {
                eprintln!("System denied real time audio priority.")
            },
            _ => {
                eprintln!("Unknown error: {:?}", err.message())
            }
        }
    };

    let stream = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            config.into(),
            move |data, _: &_| write_input_data::<f32, f32>(data, &writer2),
            err_fn,
            None
        )?,
        sample_format => {
            return Err(AudioError::UnsupportedFormat(sample_format))
        }
    };

    stream.play()?;

    // Copy samples until the timer
    println!("Starting recording...");
    std::thread::sleep(std::time::Duration::from_secs(3));

    // Close the file
    drop(stream);

    writer.lock().unwrap().take().unwrap().finalize()?;
    println!("Recording finished. Written to: {PATH}");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
