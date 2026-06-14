use std::{
    fs::File, io::BufWriter, sync::{Arc, Mutex}
};

use clap::Parser;
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    Error, ErrorKind, FromSample, HostId, Sample, SampleFormat, SupportedStreamConfig,
    Device
};

use hound::WavSpec;

type WavWriterHandle = Arc<Mutex<Option<hound::WavWriter<BufWriter<File>>>>>;

pub struct Opt {
    /// The audio device to use.
    device: Option<String>,

    /// How long to record, in seconds
    duration: u64,
}

pub fn get_blackhole_device() -> Result<Device, ErrorKind> {
    if let Ok(devices) = cpal::default_host().devices() {
        for device in devices {
            if let Ok(id) = device.id() {
                if id.id().ends_with("BlackHole2ch_UID") {
                    return Ok(device)
                }
            }
        }
    }

    Err(cpal::ErrorKind::DeviceNotAvailable)
}


pub fn wav_spec_from_config(config: &SupportedStreamConfig) -> WavSpec {
    WavSpec {
        channels: config.channels(),
        sample_rate: config.sample_rate(),
        bits_per_sample: (config.sample_format().sample_size() * 8) as u16,
        sample_format: if config.sample_format().is_float() {
            hound::SampleFormat::Float
        } else {
            hound::SampleFormat::Int
        }
    }
}

pub fn write_input_data<T, U>(input: &[T], writer: &WavWriterHandle)
where
    T: Sample,
    U: Sample + hound::Sample + FromSample<T>,
{
    if let Ok(mut guard) = writer.try_lock() {
        if let Some(writer) = guard.as_mut() {
            for &sample in input.iter() {
                let sample: U = U::from_sample(sample);
                writer.write_sample(sample).ok();
            }
        }
    }
}
