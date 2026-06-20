# Awdiio

## Purpose

A macOS command-line tool that captures system audio directly from the output stream, written in Rust. Built as a portfolio project to demonstrate idiomatic Rust (error handling, the type system, audio I/O, borrowing and threading) rather than as a production tool.

## Prerequisites

- Blackhole (2ch)
- Cargo (Rust)
- Apple Mac

## Setup

As V1 will only run on MacOS, the Blackhole package must be installed. As Apple CoreAudio can be difficult to work with, Blackhole allows a custom MIDI Setup to easily capture throughput in real time as it moves access up a level up to an aggregated source.

### Blackhole installation

#### Brew

```bash
brew install blackhole-2ch
```

#### Discord

- Join the Discord community
- Get the latest download, updates, and support via Discord: [Blackhole Discord Channel](https://discord.gg/WV8bTXRUdu)
- Visit #blackhole-download channel for instructions

### Audio MIDI Set Up

On MacOs (26+):

1. Open Spotlight.
2. Search *Audio MIDI Setup*.
3. Open the App.
4. Click the + icon in the bottom right of the window.
5. Click *Create Multi Ouput Device*.
6. Select Macbook Speakers as Primary Output in the Primary Output Dropdown up at the top.
7. Use 48.0 khz sample rate.
8. Tick the *Use* boxes left of Macbook Speakers and Blackhole boxes in the table layout at the bottom.
9. Tick the *Drift Correction* box beside Blackhole 2ch.

### Selecting the MIDI set up

1. Open *System Settings*.
2. Navigate to Sound Options.
3. In *Output*, select the Multi Ouput device (Aggregate device).
4. Click *Input* and make sure it's set to Blackhole 2ch.

## Usage

Start by playing a sound from a source (Spotify / Youtube etc.)

Open a terminal, navigate to the directory and run the command:

```bash
cargo run
```

If run correctly, you should see a new file in the top level of the directory called *recorded.wav*, once the process exits. This will contain a 3 second audio clip captured directly from the stream output.

## Troubleshooting

Ive tried to be as descriptive as possible in error states. The code has custom errors that use Display trait to guide on the issue or propagate CPAL errors up to the run function to be displayed in main.

```rust
pub enum AudioError {
    Blackhole,
    UnsupportedConfig(String),
    Io(std::io::Error),
    Wav(hound::Error),
    DevicesError(cpal::Error),
    UnsupportedFormat(cpal::SampleFormat)
}
```

The following sections aim to discuss the intended meaning of each error for troubleshooting and guided steps to resolve. Please note, these are intended for MacOS specifically. These will not resolve on Windows / Linux as the app is not supported by those OS's.

### Blackhole

This means Blackhole was not detected in the device or was incorrectly configured. If installed, uninstall and follow the set up steps. Else follow the set up from scratch.

### Unsupported Config / Unsupported Format

This means there may be an issue with the configuration in the MIDI set up or a device error. Try creating a fresh Audio MIDI profile using the steps in the Set Up section. Ensure the sample rate is 48.0khz.

### Wav

This occurs if the device configuration can't be converted to a valid WAV spec. A bit-depth miscalculation here was fixed during development. It shouldn't occur now, but please raise an issue if it does.

### DevicesError

This occurs when either the device cannot be read or the permission is denied by the low level process. Ensure Blackhole is installed (CoreAudio issue) and the MIDI profile is set up correctly. External audio devices (microphones, speakers, headphones) are not supported. Unplug these and refer to the Step 3 & 4 in Selecting the MIDI set up.

### No Sound Coming From *recorded.wav*

This is likely a MIDI configuration issue. The setup reads the throughput from the Blackhole aggregate. It allows output and input to be recorded directly from the same source. A muffled sound can also be attributed to this. Given the direct from source nature, the sound should be indistinguishable from the original source. Follow Step 3 & 4 in Selecting the MIDI set up.

## Scope

### V1

Will operate on the command line. Running it will cause a recorded.wav file to exist in the directory which is a 3 second recording captured bit for bit from the stream.

V1 will only work on MacOS and is restricted to reading from Blackhole2ch with a restricted set up outlined in the Usage.

### V1.5

Will allow real time visualisation of streaming source. This will be built using Tauri and will display the stream in a Tanstack interface displaying meta data and wave art.
