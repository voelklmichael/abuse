//! imlib/port/headless/sound.c -- every call is written to the trace (hl_trace_sound, event.c) because sound
//! triggers are observable game behaviour. With `-sdl`, effects and music are also played through SDL2 audio
//! (mixer below); headless stays silent. Music: the HMI files are converted to standard MIDI (hmi2mid) and
//! synthesized with a General MIDI SoundFont (rustysynth).
//! The constructors and destructors of sound_effect and song stay in C++ (shim/sound.cc) and call the
//! abuse_sound_effect_ctor / abuse_song_ctor functions below.
use core::ffi::{c_char, c_void};
use std::collections::HashMap;
use std::ffi::CStr;
use std::os::unix::ffi::OsStringExt;
use std::sync::Arc;
use rustysynth::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};
use crate::types::sound::{song, sound_effect};

use crate::ports::event::hl_trace_sound;
use crate::ports::specs::get_filename_prefix;
const SFX_INITIALIZED: i32 = 1;
const MUSIC_INITIALIZED: i32 = 2;
extern "C" {
    fn malloc(n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
}

// ---- SDL2 audio (`-sdl`): a small mixer for the effects (8-bit mono 11025 Hz WAV) and the music ----

const SDL_INIT_AUDIO: u32 = 0x10;
const AUDIO_S16LSB: u16 = 0x8010;
const MIX_RATE: i32 = 44100;
/// Output frames per effect sample (the effects are 11025 Hz).
const UPSAMPLE: usize = 4;
/// Frames of music rendered at a time inside the callback.
const BLOCK: usize = 512;
/// Level of the music at volume 127, relative to the synthesizer output.
const MUSIC_GAIN: f32 = 0.5;
const CHANNELS: usize = 16;

/// SDL_AudioSpec (SDL 2 ABI, i386).
#[repr(C)]
struct SDL_AudioSpec {
    freq: i32,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: Option<unsafe extern "C" fn(*mut c_void, *mut u8, i32)>,
    userdata: *mut c_void,
}

extern "C" {
    fn SDL_InitSubSystem(flags: u32) -> i32;
    fn SDL_OpenAudioDevice(name: *const c_char, capture: i32, want: *const SDL_AudioSpec, have: *mut SDL_AudioSpec, allowed: i32) -> u32;
    fn SDL_PauseAudioDevice(dev: u32, pause: i32);
    fn SDL_LockAudioDevice(dev: u32);
    fn SDL_UnlockAudioDevice(dev: u32);
    fn SDL_CloseAudioDevice(dev: u32);
    fn SDL_GetError() -> *const c_char;
}

/// One playing effect: its samples, the next output frame, and the gain of each side (0..=127).
struct Voice {
    samples: Arc<Vec<u8>>,
    pos: usize,
    left: i32,
    right: i32,
}

/// The song being played.
struct Music {
    /// The `song` object that started it: only that one stops it or changes its volume.
    owner: usize,
    sequencer: MidiFileSequencer,
    gain: f32,
    /// Frames left of a fade out and its length; 0 length: not fading.
    fade_left: usize,
    fade_len: usize,
}

/// Shared with the audio thread, like VOICES.
static mut MUSIC: Option<Music> = None;
/// Loaded by sound_init; None: no music (game thread only).
static mut SOUND_FONT: Option<Arc<SoundFont>> = None;

/// Open audio device, 0 when there is none (headless, or SDL audio failed to start).
static mut DEVICE: u32 = 0;
/// Shared with the audio thread: touched only under SDL_LockAudioDevice or inside the callback.
static mut VOICES: [Option<Voice>; CHANNELS] = [const { None }; CHANNELS];
/// Decoded samples by file name (game thread only). None: the file could not be loaded.
static mut SAMPLES: Option<HashMap<Vec<u8>, Option<Arc<Vec<u8>>>>> = None;

/// SDL audio callback: sums the voices into signed 16-bit stereo, clipping.
unsafe extern "C" fn mix(_user: *mut c_void, stream: *mut u8, len: i32) {
    let out = core::slice::from_raw_parts_mut(stream as *mut i16, len as usize / 2);
    out.fill(0);
    for slot in (*core::ptr::addr_of_mut!(VOICES)).iter_mut() {
        let Some(v) = slot else { continue };
        for frame in out.chunks_exact_mut(2) {
            let i = v.pos / UPSAMPLE;
            let Some(&b) = v.samples.get(i) else { break };
            // linear interpolation between the two neighbouring samples
            let next = *v.samples.get(i + 1).unwrap_or(&128);
            let t = (v.pos % UPSAMPLE) as i32;
            let s = (b as i32 * (UPSAMPLE as i32 - t) + next as i32 * t) / UPSAMPLE as i32 - 128;
            // 128 * 127 = 16256: one full-volume voice uses half of the i16 range
            frame[0] = (frame[0] as i32 + s * v.left).clamp(-32768, 32767) as i16;
            frame[1] = (frame[1] as i32 + s * v.right).clamp(-32768, 32767) as i16;
            v.pos += 1;
        }
        if v.pos >= v.samples.len() * UPSAMPLE {
            *slot = None;
        }
    }
    mix_music(out);
}

/// Adds the next part of the song to the stereo buffer, applying volume and fade out.
unsafe fn mix_music(out: &mut [i16]) {
    let music = &mut *core::ptr::addr_of_mut!(MUSIC);
    let Some(m) = music else { return };
    let (mut left, mut right) = ([0f32; BLOCK], [0f32; BLOCK]);
    for block in out.chunks_mut(BLOCK * 2) {
        let n = block.len() / 2;
        m.sequencer.render(&mut left[..n], &mut right[..n]);
        for (i, frame) in block.chunks_exact_mut(2).enumerate() {
            let mut gain = m.gain * MUSIC_GAIN * 32767.0;
            if m.fade_len != 0 {
                gain *= m.fade_left as f32 / m.fade_len as f32;
                m.fade_left = m.fade_left.saturating_sub(1);
            }
            frame[0] = frame[0].saturating_add((left[i] * gain) as i16);
            frame[1] = frame[1].saturating_add((right[i] * gain) as i16);
        }
    }
    if m.fade_len != 0 && m.fade_left == 0 {
        // the sequencer is freed later by the game thread, not here
        m.sequencer.stop();
        m.gain = 0.0;
    }
}

/// The General MIDI SoundFont: $ABUSE_SOUNDFONT, else the usual system files.
fn load_sound_font() -> Option<Arc<SoundFont>> {
    let chosen = std::env::var("ABUSE_SOUNDFONT").ok();
    let usual = ["sf2/default-GM.sf2", "sf2/FluidR3_GM.sf2", "sf2/TimGM6mb.sf2"].map(|f| format!("/usr/share/sounds/{f}"));
    chosen.into_iter().chain(usual).find_map(|path| {
        let mut file = std::fs::File::open(&path).ok()?;
        match SoundFont::new(&mut file) {
            Ok(font) => Some(Arc::new(font)),
            Err(e) => {
                eprintln!("abuse: cannot read SoundFont {path}: {e}");
                None
            }
        }
    })
}

/// Loads an HMI file and starts a looping sequencer for it.
unsafe fn load_song(name: *const c_char) -> Option<MidiFileSequencer> {
    let font = (*core::ptr::addr_of!(SOUND_FONT)).as_ref()?;
    let path = data_path(CStr::from_ptr(name).to_bytes());
    let load = || -> Option<MidiFileSequencer> {
        let hmi = std::fs::read(&path).ok()?;
        // hmi2mid indexes the header unchecked, so reject other files first
        if hmi.len() < 0x100 || !hmi.starts_with(b"HMI-MIDISONG") {
            return None;
        }
        let midi = hmi2mid::Hmi2mid::new().hmi_rip(hmi).ok()?;
        let midi = Arc::new(MidiFile::new(&mut &midi[..]).ok()?);
        let synth = Synthesizer::new(font, &SynthesizerSettings::new(MIX_RATE)).ok()?;
        let mut sequencer = MidiFileSequencer::new(synth);
        sequencer.play(&midi, true);
        Some(sequencer)
    };
    let sequencer = load();
    if sequencer.is_none() {
        eprintln!("abuse: cannot load music {}", path.display());
    }
    sequencer
}

/// Runs `f` on the current song with the audio thread locked out, if `owner` (null: any) started it.
unsafe fn with_music(owner: *mut song, f: impl FnOnce(&mut Music)) {
    if DEVICE == 0 {
        return;
    }
    SDL_LockAudioDevice(DEVICE);
    if let Some(m) = &mut *core::ptr::addr_of_mut!(MUSIC) {
        if owner.is_null() || m.owner == owner as usize {
            f(m);
        }
    }
    SDL_UnlockAudioDevice(DEVICE);
}

/// Replaces the current song; the old one is freed outside the lock.
unsafe fn set_music(music: Option<Music>) {
    SDL_LockAudioDevice(DEVICE);
    let old = core::ptr::replace(core::ptr::addr_of_mut!(MUSIC), music);
    SDL_UnlockAudioDevice(DEVICE);
    drop(old);
}

/// A game file name, under the filename prefix unless it is absolute.
unsafe fn data_path(name: &[u8]) -> std::path::PathBuf {
    let mut path = Vec::new();
    let prefix = get_filename_prefix();
    if !prefix.is_null() && name.first() != Some(&b'/') {
        path.extend_from_slice(CStr::from_ptr(prefix).to_bytes());
    }
    path.extend_from_slice(name);
    std::ffi::OsString::from_vec(path).into()
}

/// The samples of the "data" chunk of an 8-bit mono 11025 Hz PCM WAV file.
fn parse_wav(file: &[u8]) -> Option<Vec<u8>> {
    if file.get(0..4)? != b"RIFF" || file.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12;
    let mut format_ok = false;
    loop {
        let id = file.get(at..at + 4)?;
        let len = u32::from_le_bytes(file.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        let body = &file[at + 8..];
        let body = &body[..len.min(body.len())];
        if id == b"fmt " {
            // PCM, 1 channel, 11025 Hz, 8 bits
            format_ok = body.len() >= 16 && body[0..8] == [1, 0, 1, 0, 0x11, 0x2b, 0, 0] && body[14..16] == [8, 0];
        } else if id == b"data" {
            return format_ok.then(|| body.to_vec());
        }
        at += 8 + len + (len & 1);
    }
}

/// Loads (once) the file of an effect, relative to the game's filename prefix.
unsafe fn load_samples(name: *const c_char) -> Option<Arc<Vec<u8>>> {
    let name = CStr::from_ptr(name).to_bytes();
    let cache = (*core::ptr::addr_of_mut!(SAMPLES)).get_or_insert_with(HashMap::new);
    if let Some(s) = cache.get(name) {
        return s.clone();
    }
    let path = data_path(name);
    let samples = std::fs::read(&path).ok().and_then(|f| parse_wav(&f)).map(Arc::new);
    if samples.is_none() {
        eprintln!("abuse: cannot load sound effect {}", path.display());
    }
    cache.insert(name.to_vec(), samples.clone());
    samples
}

/// Starts an effect on a free voice, or on the one closest to its end.
unsafe fn start_voice(samples: Arc<Vec<u8>>, volume: i32, panpot: i32) {
    let volume = volume.clamp(0, 127);
    let panpot = panpot.clamp(0, 255);
    let voice = Voice {
        samples,
        pos: 0,
        left: volume * (256 - panpot).min(128) / 128,
        right: volume * panpot.min(128) / 128,
    };
    SDL_LockAudioDevice(DEVICE);
    let voices = &mut *core::ptr::addr_of_mut!(VOICES);
    let slot = voices
        .iter()
        .position(Option::is_none)
        .or_else(|| (0..CHANNELS).min_by_key(|&i| voices[i].as_ref().map_or(0, |v| v.samples.len() * UPSAMPLE - v.pos)))
        .unwrap_or(0);
    voices[slot] = Some(voice);
    SDL_UnlockAudioDevice(DEVICE);
}

/// `sound_effect::sound_effect(char *filename)`  // sound.c:118
#[no_mangle]
pub unsafe extern "C" fn abuse_sound_effect_ctor(this: *mut sound_effect, filename: *mut c_char) {
    (*this).data = strcpy(malloc(strlen(filename) + 1) as *mut c_char, filename) as *mut c_void;
}

/// `sound_effect::~sound_effect()`  // sound.c:121
#[no_mangle]
pub unsafe extern "C" fn abuse_sound_effect_dtor(this: *mut sound_effect) {
    free((*this).data);
}

/// `void sound_effect::play(int volume, int pitch, int panpot)`  // sound.c:124
pub unsafe extern "C" fn sound_effect_play(this: *mut sound_effect, volume: i32, pitch: i32, panpot: i32) {
    hl_trace_sound(b"sfx\0".as_ptr() as *const c_char, (*this).data as *const c_char, volume, pitch, panpot);
    // pitch is not applied: the game always passes the neutral 128
    if DEVICE != 0 {
        if let Some(samples) = load_samples((*this).data as *const c_char) {
            start_voice(samples, volume, panpot);
        }
    }
}

/// `int sound_init(int argc, char **argv)`  // sound.c:127
/// Returns SFX_INITIALIZED (plus MUSIC_INITIALIZED when a SoundFont loads) when `-sdl` is given and an audio
/// device opens, else 0 (the headless value). It runs
/// before the video backend parses its arguments, so it looks for `-sdl` itself.
pub unsafe extern "C" fn sound_init(argc: i32, argv: *mut *mut c_char) -> i32 {
    let sdl = (1..argc as isize).any(|i| CStr::from_ptr(*argv.offset(i)).to_bytes() == b"-sdl");
    if !sdl {
        return 0;
    }
    let want = SDL_AudioSpec {
        freq: MIX_RATE,
        format: AUDIO_S16LSB,
        channels: 2,
        silence: 0,
        samples: 1024, // 23 ms
        padding: 0,
        size: 0,
        callback: Some(mix),
        userdata: core::ptr::null_mut(),
    };
    if SDL_InitSubSystem(SDL_INIT_AUDIO) == 0 {
        // allowed_changes 0: SDL converts to whatever the hardware wants
        DEVICE = SDL_OpenAudioDevice(core::ptr::null(), 0, &want, core::ptr::null_mut(), 0);
    }
    if DEVICE == 0 {
        eprintln!("abuse: no sound: {}", CStr::from_ptr(SDL_GetError()).to_string_lossy());
        return 0;
    }
    SOUND_FONT = load_sound_font();
    SDL_PauseAudioDevice(DEVICE, 0);
    if (*core::ptr::addr_of!(SOUND_FONT)).is_none() {
        eprintln!("abuse: no music: no General MIDI SoundFont found (set ABUSE_SOUNDFONT)");
        return SFX_INITIALIZED;
    }
    SFX_INITIALIZED | MUSIC_INITIALIZED
}

/// `void sound_uninit()`  // sound.c:128
pub unsafe extern "C" fn sound_uninit() {
    if DEVICE != 0 {
        SDL_CloseAudioDevice(DEVICE);
        DEVICE = 0;
    }
}

/// `void print_sound_options()`  // sound.c:129
pub unsafe extern "C" fn print_sound_options() {}

/// `void song::set_volume(int vol)`  // sound.c:131
pub unsafe extern "C" fn song_set_volume(this: *mut song, vol: i32) {
    hl_trace_sound(b"songvol\0".as_ptr() as *const c_char, b"\0".as_ptr() as *const c_char, vol, 0, 0);
    with_music(this, |m| m.gain = vol.clamp(0, 127) as f32 / 127.0);
}

/// `song::song(char *filename)`  // sound.c:133
#[no_mangle]
pub unsafe extern "C" fn abuse_song_ctor(this: *mut song, filename: *mut c_char) {
    (*this).data = core::ptr::null_mut();
    (*this).name = strcpy(malloc(strlen(filename) + 1) as *mut c_char, filename);
    (*this).song_id = 0;
}

/// `song::~song()`  // sound.c:140
#[no_mangle]
pub unsafe extern "C" fn abuse_song_dtor(this: *mut song) {
    if song_playing(this) != 0 {
        song_stop(this, 0);
    }
    if !(*this).data.is_null() {
        free((*this).data as *mut c_void);
    }
    free((*this).name as *mut c_void);
}

/// `void song::play(unsigned char volume)`  // sound.c:147
pub unsafe extern "C" fn song_play(this: *mut song, volume: u8) {
    hl_trace_sound(b"song\0".as_ptr() as *const c_char, (*this).name, volume as i32, 0, 0);
    (*this).song_id = 1;
    if DEVICE != 0 {
        set_music(load_song((*this).name).map(|sequencer| Music {
            owner: this as usize,
            sequencer,
            gain: volume.min(127) as f32 / 127.0,
            fade_left: 0,
            fade_len: 0,
        }));
    }
}

/// `void song::stop(long fadeout_time)`  // sound.c:150
pub unsafe extern "C" fn song_stop(this: *mut song, fadeout_time: i32) {
    hl_trace_sound(b"songstop\0".as_ptr() as *const c_char, (*this).name, fadeout_time, 0, 0);
    (*this).song_id = 0;
    let frames = fadeout_time.max(0) as usize * MIX_RATE as usize / 1000;
    let mut now = false;
    with_music(this, |m| {
        if frames == 0 {
            now = true;
        } else {
            (m.fade_left, m.fade_len) = (frames, frames);
        }
    });
    if now {
        set_music(None);
    }
}

/// `int song::playing()`  // sound.c:153
pub unsafe extern "C" fn song_playing(this: *mut song) -> i32 {
    (*this).song_id as i32
}

/// `void set_music_volume(int volume)`  // sound.c:155
pub unsafe extern "C" fn set_music_volume(volume: i32) {
    hl_trace_sound(b"musvol\0".as_ptr() as *const c_char, b"\0".as_ptr() as *const c_char, volume, 0, 0);
    with_music(core::ptr::null_mut(), |m| m.gain = volume.clamp(0, 127) as f32 / 127.0);
}

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
pub unsafe extern "C" fn sound_effect_ctor_c2(this: *mut sound_effect, filename: *mut c_char) {
    abuse_sound_effect_ctor(this, filename)
}
pub unsafe extern "C" fn sound_effect_ctor_c1(this: *mut sound_effect, filename: *mut c_char) {
    abuse_sound_effect_ctor(this, filename)
}
pub unsafe extern "C" fn sound_effect_dtor_d2(this: *mut sound_effect) {
    abuse_sound_effect_dtor(this)
}
pub unsafe extern "C" fn sound_effect_dtor_d1(this: *mut sound_effect) {
    abuse_sound_effect_dtor(this)
}
pub unsafe extern "C" fn song_ctor_c2(this: *mut song, filename: *mut c_char) {
    abuse_song_ctor(this, filename)
}
pub unsafe extern "C" fn song_ctor_c1(this: *mut song, filename: *mut c_char) {
    abuse_song_ctor(this, filename)
}
pub unsafe extern "C" fn song_dtor_d2(this: *mut song) {
    abuse_song_dtor(this)
}
pub unsafe extern "C" fn song_dtor_d1(this: *mut song) {
    abuse_song_dtor(this)
}
