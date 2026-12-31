use std::io::Read;
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::{command_no_window, find_ffmpeg, probe_video_meta};

/// A lightweight FFmpeg-backed raw-frame video stream. FFmpeg decodes and
/// scales frames to BGRA and paces output with `-re`; the app polls the latest
/// frame and uploads it as a GPUI texture.
pub struct VideoPlayback {
    width: u32,
    height: u32,
    fps: f32,
    duration_ms: Option<u64>,
    start_secs: f32,
    frames_read: Arc<AtomicU64>,
    sequence: Arc<AtomicU64>,
    finished: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
    latest: Arc<Mutex<Option<Vec<u8>>>>,
    child: Arc<Mutex<Option<Child>>>,
}

impl VideoPlayback {
    pub fn start(
        src: &Path,
        max_width: u32,
        start_secs: f32,
        fps: f32,
        speed: f32,
    ) -> Result<Self, String> {
        let ffmpeg = find_ffmpeg().ok_or_else(|| "FFmpeg sidecar not found".to_string())?;
        let meta = probe_video_meta(src);
        let src_w = meta.width.unwrap_or(1280).max(2);
        let src_h = meta.height.unwrap_or(720).max(2);
        let scale_w = (src_w.min(max_width.max(160)) & !1).max(2);
        let scale_h = (((src_h as f32 * scale_w as f32 / src_w as f32).round() as u32) & !1).max(2);
        let fps = fps.clamp(1.0, 60.0);
        let speed = speed.clamp(0.25, 4.0);
        let frame_size = (scale_w as usize) * (scale_h as usize) * 4;

        let mut cmd = command_no_window(&ffmpeg.to_string_lossy());
        if start_secs > 0.05 {
            cmd.arg("-ss").arg(format!("{start_secs:.3}"));
        }
        cmd.arg("-readrate")
            .arg(format!("{speed:.2}"))
            .arg("-i")
            .arg(src)
            .arg("-an")
            .arg("-vf")
            .arg(format!("fps={fps},scale={scale_w}:{scale_h}"))
            .arg("-f")
            .arg("rawvideo")
            .arg("-pix_fmt")
            .arg("bgra")
            .arg("-")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = cmd
            .spawn()
            .map_err(|err| format!("Failed to start FFmpeg: {err}"))?;
        let mut stdout = child
            .stdout
            .take()
            .ok_or_else(|| "FFmpeg did not expose stdout".to_string())?;

        let frames_read = Arc::new(AtomicU64::new(0));
        let sequence = Arc::new(AtomicU64::new(0));
        let finished = Arc::new(AtomicBool::new(false));
        let error = Arc::new(Mutex::new(None));
        let latest = Arc::new(Mutex::new(None));
        let child_slot = Arc::new(Mutex::new(Some(child)));

        let thread_frames = frames_read.clone();
        let thread_seq = sequence.clone();
        let thread_finished = finished.clone();
        let thread_error = error.clone();
        let thread_latest = latest.clone();
        thread::Builder::new()
            .name("xmedia-video".into())
            .spawn(move || {
                let mut buffer = vec![0u8; frame_size];
                loop {
                    match stdout.read_exact(&mut buffer) {
                        Ok(()) => {
                            if let Ok(mut slot) = thread_latest.lock() {
                                *slot = Some(buffer.clone());
                            }
                            thread_frames.fetch_add(1, Ordering::Relaxed);
                            thread_seq.fetch_add(1, Ordering::Relaxed);
                        }
                        Err(err) => {
                            if err.kind() != std::io::ErrorKind::UnexpectedEof {
                                if let Ok(mut slot) = thread_error.lock() {
                                    *slot = Some(err.to_string());
                                }
                            }
                            thread_finished.store(true, Ordering::Relaxed);
                            break;
                        }
                    }
                }
            })
            .map_err(|err| format!("Failed to spawn video reader: {err}"))?;

        Ok(Self {
            width: scale_w,
            height: scale_h,
            fps,
            duration_ms: meta.duration_ms,
            start_secs,
            frames_read,
            sequence,
            finished,
            error,
            latest,
            child: child_slot,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
    pub fn fps(&self) -> f32 {
        self.fps
    }
    pub fn duration_ms(&self) -> Option<u64> {
        self.duration_ms
    }
    pub fn sequence(&self) -> u64 {
        self.sequence.load(Ordering::Relaxed)
    }
    pub fn latest_frame(&self) -> Option<Vec<u8>> {
        self.latest.lock().ok().and_then(|slot| slot.clone())
    }
    pub fn frames_read(&self) -> u64 {
        self.frames_read.load(Ordering::Relaxed)
    }
    pub fn position_secs(&self) -> f32 {
        self.start_secs + self.frames_read() as f32 / self.fps.max(1.0)
    }
    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Relaxed)
    }
    pub fn error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|slot| slot.clone())
    }
}

impl Drop for VideoPlayback {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.child.lock() {
            if let Some(mut child) = slot.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}
