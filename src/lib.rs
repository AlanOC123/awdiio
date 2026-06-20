use std::{
    fs::File, io::BufWriter, sync::{Arc, Mutex}
};

use cpal::{
    Device, FromSample, Sample, SupportedStreamConfig, traits::{DeviceTrait, HostTrait}
};

use hound::WavSpec;

type WavWriterHandle = Arc<Mutex<Option<hound::WavWriter<BufWriter<File>>>>>;

#[derive(Debug)]
pub enum AudioError {
    Blackhole,
    UnsupportedConfig(String),
    Io(std::io::Error),
    Wav(hound::Error),
    DevicesError(cpal::Error),
    UnsupportedFormat(cpal::SampleFormat)
}

impl From <std::io::Error> for AudioError {
    fn from(value: std::io::Error) -> Self {
        AudioError::Io(value)
    }
}
impl From <hound::Error> for AudioError {
    fn from(value: hound::Error) -> Self {
        AudioError::Wav(value)
    }
}

impl From <cpal::Error> for AudioError {
    fn from(value: cpal::Error) -> Self {
        AudioError::DevicesError(value)
    }
}

impl std::error::Error for AudioError {}

impl std::fmt::Display for AudioError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AudioError::Blackhole => {
                write!(
                    f,
                    "Blackhole is missing.\n
                    Awdiio depends on Blackhole.\n
                    Refer to README for installation instructions"
                )
            },
            AudioError::UnsupportedConfig(msg) => {
                write!(f, "Config not Supported. Error: {}", msg)
            },
            AudioError::Io(e) => {
                write!(f, "IO Error: {}", e)
            },
            AudioError::Wav(e) => {
                write!(f, "Error handling WAV format: {}", e)
            },
            AudioError::DevicesError(e) => {
                write!(f, "Error reading devices. {}", e)
            },
            AudioError::UnsupportedFormat(s) => {
                write!(f, "Unsupported format {}", s)
            }
        }
    }
}

pub fn get_blackhole_device() -> Result<Device, AudioError> {
    let devices = match cpal::default_host().devices() {
        Ok(dev) => dev,
        Err(e) => return Err(AudioError::DevicesError(e))
    };

    for device in devices {
        if let Ok(id) = device.id() {
            if id.id().ends_with("BlackHole2ch_UID") {
                return Ok(device)
            }
        }
    }

    Err(AudioError::Blackhole)
}

pub fn get_device_input_config(device: &Device) -> Result<SupportedStreamConfig, AudioError> {
    match device.default_input_config() {
        Ok(cfg) => Ok(cfg),
        Err(e) => Err(
            AudioError::UnsupportedConfig(
                format!("Unsupported device configuration: {e}")
            )
        )
    }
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
