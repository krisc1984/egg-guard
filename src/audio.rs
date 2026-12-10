//! The sounds, loaded from `assets/audio` beside the executable. A host with no
//! audio device, or a package without the files, simply stays silent.

use raylib_sys as rl;
use std::ffi::CString;
use std::path::PathBuf;

enum Slot {
    Sound(rl::Sound),
    Silent,
}

pub struct Audio {
    ready: bool,
    charge: Slot,
    hurt: Slot,
    roar: Slot,
    start: Slot,
    wave: Slot,
}

impl Audio {
    pub fn load() -> Audio {
        let ready = unsafe {
            rl::InitAudioDevice();
            rl::IsAudioDeviceReady()
        };
        let mut audio = Audio {
            ready,
            charge: Slot::Silent,
            hurt: Slot::Silent,
            roar: Slot::Silent,
            start: Slot::Silent,
            wave: Slot::Silent,
        };
        if !ready {
            return audio;
        }
        audio.charge = load("charge.wav");
        audio.hurt = load("hurt.wav");
        audio.roar = load("roar.wav");
        audio.start = load("start.wav");
        audio.wave = load("wave.wav");
        audio
    }

    fn play(slot: &Slot) {
        if let Slot::Sound(sound) = slot {
            unsafe { rl::PlaySound(*sound) };
        }
    }

    pub fn charge(&self) {
        Audio::play(&self.charge);
    }

    pub fn hurt(&self) {
        Audio::play(&self.hurt);
    }

    pub fn roar(&self) {
        Audio::play(&self.roar);
    }

    pub fn start(&self) {
        Audio::play(&self.start);
    }

    pub fn wave(&self) {
        Audio::play(&self.wave);
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        if !self.ready {
            return;
        }
        for slot in [&mut self.charge, &mut self.hurt, &mut self.roar, &mut self.start, &mut self.wave] {
            if let Slot::Sound(sound) = slot {
                unsafe { rl::UnloadSound(*sound) };
            }
            *slot = Slot::Silent;
        }
        unsafe { rl::CloseAudioDevice() };
    }
}

fn load(name: &str) -> Slot {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(dir) = crate::exe_dir() {
        candidates.push(dir.join("assets").join("audio").join(name));
    }
    candidates.push(PathBuf::from("assets").join("audio").join(name));
    for path in candidates {
        if !path.is_file() {
            continue;
        }
        let Some(text) = path.to_str().and_then(|text| CString::new(text).ok()) else {
            continue;
        };
        let sound = unsafe { rl::LoadSound(text.as_ptr()) };
        if sound.frameCount > 0 {
            return Slot::Sound(sound);
        }
    }
    Slot::Silent
}
