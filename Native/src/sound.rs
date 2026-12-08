//! Short tones for reminders and completed tasks, made on the fly so the app
//! ships no sound files. Playing never blocks and never fails loudly.

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A gentle rising tone when a reminder appears.
    Reminder,
    /// A short "ding" when a task is completed.
    Complete,
}

impl Sound {
    fn wav(self) -> &'static [u8] {
        static REMINDER: OnceLock<Vec<u8>> = OnceLock::new();
        static COMPLETE: OnceLock<Vec<u8>> = OnceLock::new();
        match self {
            Sound::Reminder => REMINDER.get_or_init(|| sweep(440.0, 880.0, 0.15, 0.45)),
            Sound::Complete => COMPLETE.get_or_init(|| sweep(523.25, 1046.5, 0.1, 0.3)),
        }
    }
}

const RATE: u32 = 22_050;

/// A sine that glides from `from` to `to` Hz over `glide` seconds and fades
/// out over `length` seconds, as a 16-bit mono WAV file.
pub fn sweep(from: f32, to: f32, glide: f32, length: f32) -> Vec<u8> {
    let count = (RATE as f32 * length) as usize;
    let mut phase = 0.0f32;
    let mut samples = Vec::with_capacity(count);
    for n in 0..count {
        let t = n as f32 / RATE as f32;
        let freq = if t < glide {
            from * (to / from).powf(t / glide)
        } else {
            to
        };
        phase += std::f32::consts::TAU * freq / RATE as f32;
        // Exponential fade from 0.35 to silence, with a 5 ms fade in.
        let gain = 0.35 * (0.001f32 / 0.35).powf(t / length) * (t / 0.005).min(1.0);
        samples.push((phase.sin() * gain * i16::MAX as f32) as i16);
    }
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}

/// Play a sound in the background.
pub fn play(sound: Sound) {
    let wav = sound.wav();
    #[cfg(target_arch = "wasm32")]
    crate::web::play_wav(wav);
    #[cfg(windows)]
    {
        use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
        // The bytes are static, so they outlive the asynchronous playback.
        unsafe {
            PlaySoundW(
                wav.as_ptr().cast(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }
    #[cfg(not(any(windows, target_arch = "wasm32")))]
    {
        let name = match sound {
            Sound::Reminder => "dolisty-reminder.wav",
            Sound::Complete => "dolisty-complete.wav",
        };
        let path = std::env::temp_dir().join(name);
        std::thread::spawn(move || {
            if !path.exists() && std::fs::write(&path, wav).is_err() {
                return;
            }
            let players: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
                &[("afplay", &[])]
            } else {
                &[("paplay", &[]), ("pw-play", &[]), ("aplay", &["-q"])]
            };
            for (player, args) in players {
                let status = std::process::Command::new(player)
                    .args(*args)
                    .arg(&path)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
                if status.is_ok_and(|s| s.success()) {
                    return;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_are_valid_wav_files() {
        for sound in [Sound::Reminder, Sound::Complete] {
            let wav = sound.wav();
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..16], b"WAVEfmt ");
            let len = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(wav.len(), 44 + len);
            assert!(len > RATE as usize / 2, "at least a quarter second");
        }
    }
}
