use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Clone, Copy, Debug)]
pub enum MediaKey {
    PlayPause,
    Next,
    Prev,
    Stop,
}

pub struct MediaKeys {
    rx: Receiver<MediaKey>,
}

impl MediaKeys {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::channel();
        #[cfg(windows)]
        {
            std::thread::Builder::new()
                .name("xmedia-media-keys".into())
                .spawn(move || unsafe {
                    use windows::Win32::UI::Input::KeyboardAndMouse::{
                        RegisterHotKey, MOD_NOREPEAT,
                    };
                    use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG};
                    let ids = [
                        (1, 0xB3u32, MediaKey::PlayPause),
                        (2, 0xB0u32, MediaKey::Next),
                        (3, 0xB1u32, MediaKey::Prev),
                        (4, 0xB2u32, MediaKey::Stop),
                    ];
                    let mut registered = 0usize;
                    for (id, vk, _) in &ids {
                        if RegisterHotKey(None, *id, MOD_NOREPEAT, *vk).is_ok() {
                            registered += 1;
                        }
                    }
                    if registered == 0 {
                        return;
                    }
                    loop {
                        let mut msg = std::mem::zeroed::<MSG>();
                        let result = GetMessageW(&mut msg, None, 0, 0);
                        if result.0 <= 0 {
                            break;
                        }
                        let id = msg.wParam.0 as i32;
                        if let Some((_, _, key)) = ids.iter().find(|(hot_id, _, _)| *hot_id == id) {
                            if tx.send(*key).is_err() {
                                break;
                            }
                        }
                    }
                })
                .ok();
        }
        #[cfg(not(windows))]
        {
            let _ = tx;
        }
        Self { rx }
    }

    pub fn try_recv(&self) -> Option<MediaKey> {
        match self.rx.try_recv() {
            Ok(key) => Some(key),
            Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
        }
    }
}
