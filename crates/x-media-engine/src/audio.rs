use std::fs::File;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::default::{get_codecs, get_probe};

#[derive(Clone, Debug, Default)]
pub struct PlaybackState {
    pub path: Option<PathBuf>,
    pub position: f32,
    pub duration: f32,
    pub volume: f32,
    pub paused: bool,
    pub playing: bool,
    pub finished: bool,
    pub error: Option<String>,
}

struct Shared {
    samples: Vec<f32>,
    channels: usize,
    sample_rate: u32,
    position: f64,
    volume: f32,
    paused: bool,
    playing: bool,
    finished: bool,
    path: Option<PathBuf>,
    error: Option<String>,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            samples: Vec::new(),
            channels: 2,
            sample_rate: 44_100,
            position: 0.0,
            volume: 0.8,
            paused: false,
            playing: false,
            finished: false,
            path: None,
            error: None,
        }
    }
}

enum AudioCommand {
    Play(PathBuf),
    TogglePause,
    Stop,
    Seek(f64),
    SetVolume(f32),
}

#[derive(Clone)]
pub struct AudioHost {
    tx: mpsc::Sender<AudioCommand>,
    shared: Arc<Mutex<Shared>>,
}

impl AudioHost {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let thread_shared = shared.clone();
        std::thread::Builder::new()
            .name("xmedia-audio".into())
            .spawn(move || audio_thread(rx, thread_shared))
            .ok();
        Self { tx, shared }
    }

    pub fn play(&self, path: PathBuf) {
        let _ = self.tx.send(AudioCommand::Play(path));
    }

    pub fn toggle_pause(&self) {
        let _ = self.tx.send(AudioCommand::TogglePause);
    }

    pub fn stop(&self) {
        let _ = self.tx.send(AudioCommand::Stop);
    }

    pub fn seek(&self, seconds: f64) {
        let _ = self.tx.send(AudioCommand::Seek(seconds));
    }

    pub fn set_volume(&self, volume: f32) {
        let _ = self.tx.send(AudioCommand::SetVolume(volume));
    }

    pub fn state(&self) -> PlaybackState {
        let guard = match self.shared.lock() {
            Ok(guard) => guard,
            Err(_) => return PlaybackState::default(),
        };
        let total_frames = if guard.channels > 0 {
            guard.samples.len() / guard.channels
        } else {
            0
        };
        let duration = if guard.sample_rate > 0 {
            total_frames as f32 / guard.sample_rate as f32
        } else {
            0.0
        };
        let position = if guard.sample_rate > 0 {
            (guard.position as f32 / guard.sample_rate as f32).min(duration)
        } else {
            0.0
        };
        PlaybackState {
            path: guard.path.clone(),
            position,
            duration,
            volume: guard.volume,
            paused: guard.paused,
            playing: guard.playing,
            finished: guard.finished,
            error: guard.error.clone(),
        }
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    shared: Arc<Mutex<Shared>>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let output_channels = config.channels.max(1) as usize;
    let err_fn = |err| eprintln!("X Media audio stream error: {err}");
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                let mut guard = match shared.lock() {
                    Ok(guard) => guard,
                    Err(_) => {
                        for value in data.iter_mut() {
                            *value = T::from_sample(0.0);
                        }
                        return;
                    }
                };
                let channels = guard.channels.max(1);
                let volume = guard.volume.clamp(0.0, 1.5);
                if !guard.playing || guard.paused {
                    for value in data.iter_mut() {
                        *value = T::from_sample(0.0);
                    }
                    return;
                }
                let total_frames = guard.samples.len() / channels;
                let mut cursor = guard.position.floor() as usize;
                let frames = data.len() / output_channels;
                for frame in 0..frames {
                    for out_ch in 0..output_channels {
                        let ch = out_ch.min(channels - 1);
                        let sample = if cursor < total_frames {
                            guard.samples[cursor * channels + ch] * volume
                        } else {
                            0.0
                        };
                        data[frame * output_channels + out_ch] = T::from_sample(sample);
                    }
                    if cursor < total_frames {
                        cursor += 1;
                    }
                }
                guard.position = cursor as f64;
                if cursor >= total_frames {
                    guard.finished = true;
                    guard.playing = false;
                }
            },
            err_fn,
            None,
        )
        .map_err(|err| err.to_string())
}

fn audio_thread(rx: mpsc::Receiver<AudioCommand>, shared: Arc<Mutex<Shared>>) {
    let host = cpal::default_host();
    let device = host.default_output_device();
    let mut stream: Option<cpal::Stream> = None;
    let mut device_format: Option<(u32, usize)> = None;
    let mut output_error: Option<String> = None;

    if let Some(device) = device {
        match device.default_output_config() {
            Ok(supported) => {
                let sample_format = supported.sample_format();
                let config: cpal::StreamConfig = supported.into();
                device_format = Some((config.sample_rate.0, config.channels as usize));
                let built = match sample_format {
                    cpal::SampleFormat::F32 => build_stream::<f32>(&device, &config, shared.clone()),
                    cpal::SampleFormat::I16 => build_stream::<i16>(&device, &config, shared.clone()),
                    cpal::SampleFormat::U16 => build_stream::<u16>(&device, &config, shared.clone()),
                    cpal::SampleFormat::I32 => build_stream::<i32>(&device, &config, shared.clone()),
                    cpal::SampleFormat::U32 => build_stream::<u32>(&device, &config, shared.clone()),
                    cpal::SampleFormat::I8 => build_stream::<i8>(&device, &config, shared.clone()),
                    cpal::SampleFormat::U8 => build_stream::<u8>(&device, &config, shared.clone()),
                    cpal::SampleFormat::F64 => build_stream::<f64>(&device, &config, shared.clone()),
                    other => Err(format!("unsupported sample format: {other:?}")),
                };
                match built {
                    Ok(built) => {
                        let _ = built.play();
                        stream = Some(built);
                    }
                    Err(err) => {
                        output_error = Some(err.clone());
                        if let Ok(mut guard) = shared.lock() {
                            guard.error = Some(err);
                        }
                    }
                }
            }
            Err(err) => {
                output_error = Some(format!("no output config: {err}"));
                if let Ok(mut guard) = shared.lock() {
                    guard.error = Some(format!("no output config: {err}"));
                }
            }
        }
    } else {
        output_error = Some("no audio output device".into());
        if let Ok(mut guard) = shared.lock() {
            guard.error = Some("no audio output device".into());
        }
    }

    let _stream = stream;
    let (target_rate, target_channels) = device_format.unwrap_or((44_100, 2));

    while let Ok(command) = rx.recv() {
        match command {
            AudioCommand::Play(path) => {
                let decoded_result = decode_audio(&path, target_rate, target_channels).or_else(|err| {
                    if let Some(transcoded) = super::transcode_audio(&path, &super::cache_root()) {
                        decode_audio(&transcoded, target_rate, target_channels).map_err(|_| err)
                    } else {
                        Err(err)
                    }
                });
                match decoded_result {
                    Ok(decoded) => {
                        if let Ok(mut guard) = shared.lock() {
                            let frames = decoded.len() / target_channels.max(1);
                            guard.samples = decoded;
                            guard.channels = target_channels.max(1);
                            guard.sample_rate = target_rate;
                            guard.position = 0.0;
                            guard.paused = false;
                            guard.playing = !guard.samples.is_empty() && output_error.is_none();
                            guard.finished = false;
                            guard.path = Some(path);
                            guard.error = output_error.clone();
                            let _ = frames;
                        }
                    }
                    Err(err) => {
                        if let Ok(mut guard) = shared.lock() {
                            guard.samples.clear();
                            guard.playing = false;
                            guard.finished = false;
                            guard.path = Some(path);
                            guard.error = Some(err);
                        }
                    }
                }
            }
            AudioCommand::TogglePause => {
                if let Ok(mut guard) = shared.lock() {
                    if guard.finished && !guard.samples.is_empty() {
                        guard.position = 0.0;
                        guard.finished = false;
                        guard.paused = false;
                        guard.playing = output_error.is_none();
                    } else if guard.playing {
                        guard.paused = !guard.paused;
                    }
                }
            }
            AudioCommand::Stop => {
                if let Ok(mut guard) = shared.lock() {
                    guard.playing = false;
                    guard.paused = false;
                    guard.position = 0.0;
                    guard.samples.clear();
                    guard.path = None;
                    guard.finished = false;
                }
            }
            AudioCommand::Seek(seconds) => {
                if let Ok(mut guard) = shared.lock() {
                    let frames = guard.samples.len() / guard.channels.max(1);
                    let pos = (seconds.max(0.0) * guard.sample_rate as f64)
                        .min(frames as f64);
                    guard.position = pos;
                    if pos < frames as f64 {
                        guard.finished = false;
                    }
                }
            }
            AudioCommand::SetVolume(volume) => {
                if let Ok(mut guard) = shared.lock() {
                    guard.volume = volume.clamp(0.0, 1.5);
                }
            }
        }
    }
}

fn decode_audio(
    path: &std::path::Path,
    target_rate: u32,
    target_channels: usize,
) -> Result<Vec<f32>, String> {
    let file = File::open(path).map_err(|err| err.to_string())?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|ext| ext.to_str()) {
        hint.with_extension(ext);
    }
    let probed = get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|err| err.to_string())?;
    let mut format = probed.format;
    let track = format.default_track().ok_or_else(|| "no audio track".to_string())?;
    let track_id = track.id;
    let codec_params = track.codec_params.clone();
    let mut decoder = get_codecs()
        .make(&codec_params, &DecoderOptions::default())
        .map_err(|err| err.to_string())?;

    let mut interleaved: Vec<f32> = Vec::new();
    let mut src_rate = codec_params.sample_rate.unwrap_or(target_rate);
    let mut src_channels = codec_params
        .channels
        .map(|channels| channels.count())
        .unwrap_or(2)
        .max(1);

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(SymError::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(SymError::ResetRequired) => break,
            Err(err) => return Err(err.to_string()),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(SymError::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(SymError::DecodeError(_)) => continue,
            Err(err) => return Err(err.to_string()),
        };
        let spec = *decoded.spec();
        src_rate = spec.rate.max(1);
        src_channels = spec.channels.count().max(1);
        let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buffer.copy_interleaved_ref(decoded);
        interleaved.extend_from_slice(buffer.samples());
    }

    if interleaved.is_empty() {
        return Err("no audio frames decoded".into());
    }

    let src_frames = interleaved.len() / src_channels;
    if src_rate == target_rate && src_channels == target_channels {
        return Ok(interleaved);
    }

    let target_frames =
        ((src_frames as f64) * (target_rate as f64) / (src_rate as f64)).ceil() as usize;
    let mut out = Vec::with_capacity(target_frames * target_channels);
    for frame in 0..target_frames {
        let pos = frame as f64 * src_rate as f64 / target_rate as f64;
        let i0 = (pos.floor() as usize).min(src_frames - 1);
        let i1 = (i0 + 1).min(src_frames - 1);
        let frac = (pos - pos.floor()) as f32;
        for out_ch in 0..target_channels {
            let src_ch = out_ch.min(src_channels - 1);
            let a = interleaved[i0 * src_channels + src_ch];
            let b = interleaved[i1 * src_channels + src_ch];
            out.push(a + (b - a) * frac);
        }
    }
    Ok(out)
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn decodes_wav_and_resamples() {
        let path = std::env::temp_dir().join("x-media-engine-audio-test.wav");
        let sample_rate = 8000u32;
        let frames = 800u32;
        let mut data = Vec::new();
        let data_len = frames * 2;
        data.extend_from_slice(b"RIFF");
        data.extend_from_slice(&(36 + data_len).to_le_bytes());
        data.extend_from_slice(b"WAVEfmt ");
        data.extend_from_slice(&16u32.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&sample_rate.to_le_bytes());
        data.extend_from_slice(&(sample_rate * 2).to_le_bytes());
        data.extend_from_slice(&2u16.to_le_bytes());
        data.extend_from_slice(&16u16.to_le_bytes());
        data.extend_from_slice(b"data");
        data.extend_from_slice(&data_len.to_le_bytes());
        for i in 0..frames {
            let value = ((i as f32 / frames as f32) * 2.0 - 1.0) * 0.5;
            data.extend_from_slice(&((value * i16::MAX as f32) as i16).to_le_bytes());
        }
        {
            let mut file = File::create(&path).unwrap();
            file.write_all(&data).unwrap();
        }
        let decoded = decode_audio(&path, 16_000, 2).unwrap();
        assert!(decoded.len() > 1500);
        assert!(decoded.iter().all(|sample| sample.is_finite()));
        let _ = std::fs::remove_file(&path);
    }
}
