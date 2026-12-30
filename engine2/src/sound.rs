//! What a player hears. s&box mixes in C# (Sandbox.Audio), and asks native
//! for the ends of it:
//!
//! - **The sound card** (`AudioNative`), through SDL3, as s&box's own: the
//!   library its client loads for its window. Managed keeps a little mixed
//!   ahead; when the card wants more than there is, it's asked for it
//!   (`OnDemand`). `ENGINE2_AUDIO_DEVICE=none`: no card. What's played is
//!   written to a WAV file too, at `ENGINE2_AUDIO_CAPTURE`, card or none.
//! - **Files** (`AudioRead`): a compiled sound (`.vsnd_c`), or, where there's
//!   only its source (WAV, MP3, Ogg), that made one as it's read.
//! - **Decoders** (`AudioDecoder`): MP3, Vorbis and Opus, a voice's few
//!   samples at a time, from anywhere in them.
//! - **Voices** (`VoiceGlue`): a microphone, and Opus both ways.
use std::io::Cursor;
use std::sync::{Arc, Mutex, OnceLock};

use unsafe_libopus as opus;

use crate::audio;

// ---- decoders

pub const MP3: i32 = 2;
pub const OPUS: i32 = 4;
pub const VORBIS: i32 = 5;

/// A sound decoded as it's played: 16-bit, interleaved, `frames` long.
pub struct Decoder { kind: Kind, channels: usize, frames: usize, at: usize, failed: bool }
enum Kind { Mp3(nanomp3::SliceReader<'static, i16>), Vorbis(Vorbis), Opus(Packets) }

impl Decoder {
    /// None: it isn't one, or isn't what its header says it is.
    pub fn open(format: i32, rate: i32, channels: i32, frames: i32, data: &'static [u8], header: &[u8], seek: &[u32]) -> Option<Decoder> {
        let (channels, frames) = (usize::try_from(channels).ok().filter(|c| (1..=2).contains(c))?, usize::try_from(frames).ok()?);
        let kind = match format {
            MP3 => {
                let r = nanomp3::SliceReader::<i16>::new(data);
                if r.channels()?.num() as usize != channels || r.sample_rate() as i32 != rate { return None; }
                Kind::Mp3(r)
            }
            VORBIS => {
                let v = Vorbis::open(data)?;
                if (v.channels, v.rate as i32, v.frames) != (channels, rate, frames) { return None; }
                Kind::Vorbis(v)
            }
            OPUS => Kind::Opus(Packets::open(data, rate, channels, header, seek)?),
            _ => return None,
        };
        Some(Decoder { kind, channels, frames, at: 0, failed: false })
    }

    pub fn channels(&self) -> i32 { self.channels as i32 }

    pub fn seek(&mut self, frame: usize) -> bool {
        self.at = frame;
        let ok = match &mut self.kind { Kind::Mp3(r) => r.seek(frame as u64).is_ok(), Kind::Vorbis(v) => v.seek(frame), Kind::Opus(p) => p.seek(frame) };
        self.failed = !ok;
        ok
    }

    /// As many frames as fit in `out`, or are left; what the header says is
    /// there and isn't is silence, as an MP3's last few may be. 0: it's failed.
    pub fn read(&mut self, out: &mut [i16]) -> usize {
        let want = (out.len() / self.channels).min(self.frames.saturating_sub(self.at));
        if self.failed || want == 0 { return 0; }
        let out = &mut out[..want * self.channels];
        let mut n = 0;
        while n < out.len() {
            let got = match &mut self.kind { Kind::Mp3(r) => r.read(&mut out[n..]).ok(), Kind::Vorbis(v) => v.read(&mut out[n..]), Kind::Opus(p) => p.read(&mut out[n..]) };
            match got { Some(0) => { out[n..].fill(0); break; } Some(k) => n += k, None => { self.failed = true; return 0; } }
        }
        self.at += want;
        want
    }
}

/// What's decoded and not yet read.
#[derive(Default)]
struct Left { samples: Vec<i16>, from: usize }
impl Left {
    fn take(&mut self, out: &mut [i16]) -> usize {
        let n = out.len().min(self.samples.len() - self.from);
        out[..n].copy_from_slice(&self.samples[self.from..self.from + n]);
        self.from += n;
        n
    }
    fn is_empty(&self) -> bool { self.from >= self.samples.len() }
    fn put(&mut self, samples: Vec<i16>, skip: usize) { self.from = skip.min(samples.len()); self.samples = samples; }
    fn clear(&mut self) { self.samples.clear(); self.from = 0; }
}

type Ogg = lewton::inside_ogg::OggStreamReader<Cursor<&'static [u8]>>;

/// An Ogg Vorbis file: one stream, or several alike one after another, each
/// played to where it says it ends (its last packet may go on past that).
pub struct Vorbis { streams: Vec<(&'static [u8], usize)>, ogg: Ogg, on: usize, pub channels: usize, pub rate: u32, pub frames: usize, at: usize, left: Left }

/// The logical streams in an Ogg file: each one's bytes, and how long its
/// last page says it is.
fn ogg_streams(data: &[u8]) -> Vec<(std::ops::Range<usize>, usize)> {
    let (mut at, mut out, mut serial) = (0, Vec::<(std::ops::Range<usize>, usize)>::new(), None);
    while let Some(h) = data.get(at..at + 27).filter(|h| &h[..4] == b"OggS") {
        let (granule, id) = (u64::from_le_bytes(h[6..14].try_into().unwrap()), u32::from_le_bytes(h[14..18].try_into().unwrap()));
        let Some(table) = data.get(at + 27..at + 27 + h[26] as usize) else { break };
        let end = at + 27 + table.len() + table.iter().map(|&n| n as usize).sum::<usize>();
        if end > data.len() { break; }
        if serial != Some(id) { serial = Some(id); out.push((at..at, 0)); }
        let last = out.last_mut().unwrap();
        last.0.end = end;
        if granule != u64::MAX { last.1 = usize::try_from(granule).unwrap_or(0); }
        at = end;
    }
    out
}

impl Vorbis {
    pub fn open(data: &'static [u8]) -> Option<Vorbis> {
        let streams: Vec<(&'static [u8], usize)> = ogg_streams(data).into_iter().map(|(r, n)| (&data[r], n)).collect();
        let mut kinds = Vec::with_capacity(streams.len());
        for (s, _) in &streams { kinds.push(Ogg::new(Cursor::new(s)).ok()?); }
        let of = |o: &Ogg| (o.ident_hdr.audio_channels as usize, o.ident_hdr.audio_sample_rate);
        let (channels, rate) = of(kinds.first()?);
        // one that goes on as something else can't be one sound
        if kinds.iter().any(|k| of(k) != (channels, rate)) { return None; }
        let frames = streams.iter().map(|s| s.1).sum::<usize>();
        (channels > 0 && rate > 0 && frames > 0).then_some(Vorbis { streams, ogg: kinds.swap_remove(0), on: 0, channels, rate, frames, at: 0, left: Left::default() })
    }
    /// Where the stream it's in starts, in the whole.
    fn start(&self) -> usize { self.streams[..self.on].iter().map(|s| s.1).sum() }
    fn enter(&mut self, stream: usize) -> bool {
        let Ok(ogg) = Ogg::new(Cursor::new(self.streams[stream].0)) else { return false };
        (self.ogg, self.on) = (ogg, stream);
        self.at = self.start();
        self.left.clear();
        true
    }

    /// The next packet's samples; empty at the end, none if it's broken.
    fn packet(&mut self) -> Option<Vec<i16>> {
        loop {
            // `at` is where the next one goes: nothing's left of the last
            let room = (self.start() + self.streams[self.on].1).saturating_sub(self.at) * self.channels;
            if room > 0 {
                match self.ogg.read_dec_packet_itl().ok()? {
                    Some(p) if p.is_empty() => continue,
                    Some(mut p) => { p.truncate(room); return Some(p); }
                    None => {}
                }
            }
            if self.on + 1 == self.streams.len() { return Some(Vec::new()); }
            // less of it than it said is a gap, not the next one early
            if room > 0 { return Some(vec![0; room]); }
            if !self.enter(self.on + 1) { return None; }
        }
    }

    fn read(&mut self, out: &mut [i16]) -> Option<usize> {
        if self.left.is_empty() { let p = self.packet()?; self.left.put(p, 0); }
        let n = self.left.take(out);
        self.at += n / self.channels;
        Some(n)
    }

    fn seek(&mut self, frame: usize) -> bool {
        let mut stream = 0;
        let mut start = 0;
        while stream + 1 < self.streams.len() && start + self.streams[stream].1 <= frame { start += self.streams[stream].1; stream += 1; }
        if (stream != self.on || frame < self.at) && !self.enter(stream) { return false; }
        // a long way on: from a page two seconds before it (one may be a second
        // long), once its end says where it is
        if frame > self.at + 4 * self.rate as usize {
            let there = frame - start;
            self.left.clear();
            if self.ogg.seek_absgp_pg((there - 2 * self.rate as usize) as u64).is_ok() {
                while let Ok(Some(p)) = self.ogg.read_dec_packet_itl() {
                    // where this packet ends
                    let Some(end) = self.ogg.get_last_absgp() else { continue };
                    let (end, n) = (end as usize, p.len() / self.channels);
                    if end <= there || n == 0 { continue; }
                    let Some(skip) = there.checked_sub(end.saturating_sub(n)) else { break };
                    self.left.put(p, skip * self.channels);
                    self.at = frame;
                    return true;
                }
            }
            if !self.enter(stream) { return false; }
        }
        let mut skip = vec![0i16; 4096 / self.channels * self.channels];
        while self.at < frame {
            let n = ((frame - self.at) * self.channels).min(skip.len());
            match self.read(&mut skip[..n]) { None => return false, Some(0) => break, _ => {} }
        }
        self.at = frame;
        true
    }
}

struct OpusState(*mut opus::OpusDecoder);
// SAFETY: memory of its own, used by whoever has it
unsafe impl Send for OpusState {}
impl OpusState {
    fn new(rate: i32, channels: usize) -> Option<OpusState> {
        let mut error = 0;
        let p = unsafe { opus::opus_decoder_create(rate, channels as i32, &mut error) };
        (error == opus::OPUS_OK && !p.is_null()).then_some(OpusState(p))
    }
    fn decode(&mut self, packet: &[u8], out: &mut [i16], frames: usize) -> i32 { unsafe { opus::opus_decode(self.0, packet.as_ptr(), packet.len() as i32, out.as_mut_ptr(), frames as i32, 0) } }
}
impl Drop for OpusState { fn drop(&mut self) { unsafe { opus::opus_decoder_destroy(self.0) } } }

/// Opus packets one after another, and a table of where each is (pairs: its
/// first byte, its first frame; then where they end), as a compiled sound
/// has them.
///
/// What a table says of the encoder's lead-in isn't known (no sound of
/// s&box's own of this kind was found to look at): taken here to be frames
/// before the sound's first, less than none, or an `OpusHead`'s pre-skip.
struct Packets { data: &'static [u8], rate: i32, channels: usize, opus: OpusState, table: Vec<(usize, i64)>, end: usize, next: usize, left: Left }

impl Packets {
    fn open(data: &'static [u8], rate: i32, channels: usize, header: &[u8], seek: &[u32]) -> Option<Packets> {
        let lead = if header.starts_with(b"OpusHead") && header.len() >= 12 { u16::from_le_bytes([header[10], header[11]]) as i64 * rate as i64 / 48000 } else { 0 };
        let table: Vec<(usize, i64)> = seek.chunks_exact(2).map(|p| (p[0] as usize, p[1] as i32 as i64 - lead)).collect();
        let end = if seek.len() % 2 == 1 { *seek.last()? as usize } else { data.len() };
        if table.is_empty() || end > data.len() || table.windows(2).any(|w| w[1].0 <= w[0].0 || w[1].1 <= w[0].1) || table.last()?.0 >= end { return None; }
        let mut p = Packets { data, rate, channels, opus: OpusState::new(rate, channels)?, table, end, next: 0, left: Left::default() };
        p.seek(0).then_some(p)
    }

    fn packet(&mut self) -> Option<Vec<i16>> {
        let from = self.table.get(self.next)?.0;
        let to = self.table.get(self.next + 1).map_or(self.end, |t| t.0);
        self.next += 1;
        let most = self.rate as usize * 120 / 1000;
        let mut out = vec![0i16; most * self.channels];
        let n = self.opus.decode(&self.data[from..to], &mut out, most);
        out.truncate(usize::try_from(n).ok()? * self.channels);
        Some(out)
    }

    fn read(&mut self, out: &mut [i16]) -> Option<usize> {
        if self.left.is_empty() { if self.next >= self.table.len() { return Some(0); } let p = self.packet()?; self.left.put(p, 0); }
        Some(self.left.take(out))
    }

    fn seek(&mut self, frame: usize) -> bool {
        let frame = frame as i64;
        let k = self.table.iter().rposition(|t| t.1 <= frame).unwrap_or(0);
        // it takes a decoder some 80 ms to be where one from the start would
        let from = self.table.iter().rposition(|t| t.1 <= frame - self.rate as i64 * 80 / 1000).unwrap_or(0);
        let Some(opus) = OpusState::new(self.rate, self.channels) else { return false };
        (self.opus, self.next) = (opus, from);
        self.left.clear();
        while self.next < k { if self.packet().is_none() { return false; } }
        let Some(p) = self.packet() else { return false };
        self.left.put(p, (frame - self.table[k].1).max(0) as usize * self.channels);
        true
    }
}

/// A whole MP3: its rate, channels and samples.
pub fn mp3(data: &[u8]) -> Option<(u32, usize, Vec<i16>)> { let d = nanomp3::decode_all::<i16>(data); Some((d.sample_rate, d.channels?.num() as usize, d.samples)) }
/// A whole Ogg Vorbis file.
pub fn vorbis(data: &[u8]) -> Option<(u32, usize, Vec<i16>)> {
    // SAFETY: what reads it is gone by the end of this
    let mut v = Vorbis::open(unsafe { core::slice::from_raw_parts(data.as_ptr(), data.len()) })?;
    let (mut all, mut n) = (vec![0; v.frames * v.channels], 0);
    while n < all.len() { match v.read(&mut all[n..])? { 0 => break, k => n += k } }
    Some((v.rate, v.channels, all))
}

// ---- files

/// Its settings, beside a source as `<name>.meta`: s&box's inspector's.
#[derive(Default)]
struct Settings { looped: bool, start: f32, end: f32, mono: bool, gain: f32 }
impl Settings {
    fn of(json: &[u8]) -> Settings {
        let Ok(v) = serde_json::from_slice::<serde_json::Value>(json) else { return Settings::default() };
        let (yes, num) = (|k: &str| v.get(k).and_then(|x| x.as_bool()).unwrap_or(false), |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32);
        Settings { looped: yes("loop"), start: num("start"), end: num("end"), mono: yes("forceMono"), gain: num("gain") }
    }
}

/// A compiled sound's container, version 5: DATA's fixed part, then its seek table.
#[allow(clippy::too_many_arguments)]
fn container(format: i32, rate: u32, channels: usize, frames: usize, looped: Option<(u32, u32)>, header: &[u8], seek: &[u32], samples: &[u8]) -> Vec<u8> {
    const FIXED: usize = 48;
    let block = FIXED + header.len().next_multiple_of(4) + seek.len() * 4;
    let mut b = Vec::with_capacity(28 + block + samples.len());
    let words = |b: &mut Vec<u8>, w: &[u32]| w.iter().for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
    words(&mut b, &[(28 + block) as u32, 12 | 5 << 16, 8, 1]);
    b.extend_from_slice(b"DATA");
    words(&mut b, &[8, block as u32]);
    let (start, end) = looped.map_or((u32::MAX, 0), |l| l);
    // an array: from its own field to where it is, and how many
    let array = |at: usize, field: usize, n: usize| if n == 0 { [0, 0] } else { [(at - field) as u32, n as u32] };
    let (h, s) = (array(FIXED, 20, header.len()), array(FIXED + header.len().next_multiple_of(4), 32, seek.len()));
    words(&mut b, &[rate | (format as u32) << 16 | (channels as u32) << 24, start, frames as u32, (frames as f32 / rate as f32).to_bits(), 0, h[0], h[1], samples.len() as u32, s[0], s[1], 0, end]);
    b.extend_from_slice(header);
    b.resize(28 + FIXED + header.len().next_multiple_of(4), 0);
    words(&mut b, seek);
    b.extend_from_slice(samples);
    b
}

/// A source as a compiled sound: MP3 and Vorbis as they are, anything else as
/// 16-bit samples. (s&box makes Opus of those: smaller, and a copy of a copy.)
pub fn compiled(source: &[u8], meta: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let set = meta.map(Settings::of).unwrap_or_default();
    // where a loop is, of so many frames; its end the last one in it
    let around = |rate: u32, frames: usize, own: Option<(u32, u32)>| if set.looped {
        let end = if set.end > set.start { (set.end * rate as f32).round() as u32 } else { 0 };
        Some(((set.start.max(0.0) * rate as f32).round() as u32, end)).filter(|l| (l.0 as usize) < frames)
    } else { own };
    let changed = set.mono || set.gain != 0.0;
    let mut s = if source.starts_with(b"RIFF") { audio::wav(source)? }
    else if source.starts_with(b"OggS") {
        if source.windows(8).take(64).any(|w| w == b"OpusHead") {
            let (rate, channels, header, seek, samples, frames) = opus_file(source).ok_or("not an Opus file")?;
            return Ok(container(OPUS, rate, channels, frames, around(rate, frames, None), &header, &seek, &samples));
        }
        let (rate, channels, samples) = vorbis(source).ok_or("not Vorbis, or broken")?;
        if !changed && rate <= u16::MAX as u32 && channels <= 2 { let frames = samples.len() / channels; return Ok(container(VORBIS, rate, channels, frames, around(rate, frames, None), &[], &[], source)); }
        audio::Sound { rate, channels, data: samples.iter().map(|&x| x as f32 / 32768.0).collect(), ..Default::default() }
    } else {
        // past its title and pictures
        let source = &source[nanomp3::id3v2_len(source).min(source.len())..];
        let r = nanomp3::SliceReader::<i16>::new(source);
        let (channels, frames) = (r.channels().ok_or("not a sound this reads")?.num() as usize, r.total_samples().unwrap_or(0) as usize);
        if frames == 0 { return Err("nothing in it".into()); }
        if !changed { return Ok(container(MP3, r.sample_rate(), channels, frames, around(r.sample_rate(), frames, None), &[], &[], source)); }
        audio::mp3(source)?
    };
    if s.channels == 0 || s.frames() == 0 { return Err("nothing in it".into()); }
    if set.mono && s.channels > 1 { s.data = s.data.chunks_exact(s.channels).map(|f| f.iter().sum::<f32>() / s.channels as f32).collect(); s.channels = 1; }
    let gain = 10f32.powf(set.gain / 20.0);
    let own = s.loop_start.map(|a| (a, s.loop_end.map_or(0, |e| e.saturating_sub(1))));
    let (mut rate, mut own) = (s.rate, own);
    if rate > u16::MAX as u32 {
        // more a second than the header can say: 48,000, each what's around it
        let step = rate as f64 / 48000.0;
        let n = (s.frames() as f64 / step) as usize;
        let c = s.channels;
        s.data = (0..n).flat_map(|i| {
            let (a, b) = ((i as f64 * step) as usize, (((i + 1) as f64 * step).ceil() as usize).min(s.frames()));
            let d = &s.data;
            (0..c).map(move |k| (a..b).map(|f| d[f * c + k]).sum::<f32>() / (b - a).max(1) as f32)
        }).collect();
        own = own.map(|l| ((l.0 as f64 / step) as u32, (l.1 as f64 / step) as u32));
        rate = 48000;
    }
    let bytes: Vec<u8> = s.data.iter().flat_map(|x| ((x * gain * 32768.0).round().clamp(-32768.0, 32767.0) as i16).to_le_bytes()).collect();
    let frames = s.data.len() / s.channels;
    Ok(container(audio::PCM16, rate, s.channels, frames, around(rate, frames, own), &[], &[], &bytes))
}

/// An Ogg Opus file's packets, joined, and the table that finds them.
#[allow(clippy::type_complexity)]
fn opus_file(data: &[u8]) -> Option<(u32, usize, Vec<u8>, Vec<u32>, Vec<u8>, usize)> {
    let (mut at, mut packets, mut part, mut last) = (0, Vec::<Vec<u8>>::new(), Vec::new(), 0u64);
    while let Some(h) = data.get(at..at + 27).filter(|h| &h[..4] == b"OggS") {
        let granule = u64::from_le_bytes(h[6..14].try_into().unwrap());
        if granule != u64::MAX { last = granule; }
        let table = data.get(at + 27..at + 27 + h[26] as usize)?;
        at += 27 + table.len();
        for &n in table {
            part.extend_from_slice(data.get(at..at + n as usize)?);
            at += n as usize;
            if n < 255 { packets.push(std::mem::take(&mut part)); }
        }
    }
    let head = packets.first().filter(|h| h.starts_with(b"OpusHead") && h.len() >= 19)?.clone();
    let lead = u16::from_le_bytes([head[10], head[11]]) as u64;
    let (mut table, mut all, mut frame) = (Vec::new(), Vec::new(), 0i32);
    for p in packets.get(2..)? {
        let n = unsafe { opus::opus_packet_get_nb_frames(p.as_ptr(), p.len() as i32) * opus::opus_packet_get_samples_per_frame(p.as_ptr(), 48000) };
        if p.is_empty() || n <= 0 { return None; }
        table.extend([all.len() as u32, frame as u32]);
        all.extend_from_slice(p);
        frame += n;
    }
    table.push(all.len() as u32);
    Some((48000, head[9] as usize, head, table, all, usize::try_from(last.checked_sub(lead)?).ok()?))
}

/// A compiled sound by its path, or its source as one.
fn read_file(path: &str) -> Option<Vec<u8>> {
    if let Some(b) = crate::fs::read_compiled(path) { return Some(b); }
    let stem = path.trim_end_matches("_c").trim_end_matches(".vsnd");
    for kind in ["wav", "mp3", "ogg", "opus"] {
        let name = format!("{stem}.{kind}");
        let Some(b) = crate::fs::read(&name) else { continue };
        match compiled(&b, crate::fs::read(&format!("{name}.meta")).as_deref()) {
            Ok(c) => return Some(c),
            Err(e) => { crate::trace::note(&format!("sound: {name}: {e}")); return None; }
        }
    }
    crate::trace::note(&format!("sound: {path}: not there, nor what it's made from"));
    None
}

/// A file being read, away from the game's thread.
pub struct Read(Arc<OnceLock<Vec<u8>>>);
impl Read {
    pub fn begin(path: String) -> Read {
        let r = Read(Arc::default());
        let into = r.0.clone();
        // none: empty, which managed takes for no sound
        let work = move || { let _ = into.set(std::panic::catch_unwind(|| read_file(&path)).ok().flatten().unwrap_or_default()); };
        if std::thread::Builder::new().name("sound read".into()).spawn(work).is_err() { let _ = r.0.set(Vec::new()); }
        r
    }
    pub fn done(&self) -> Option<&Vec<u8>> { self.0.get() }
}

// ---- SDL3

type Stream = usize;
#[repr(C)]
struct Spec { format: i32, channels: i32, freq: i32 }
const F32: i32 = if cfg!(target_endian = "big") { 0x9120 } else { 0x8120 };
const PLAYBACK: u32 = 0xFFFF_FFFF;
const RECORDING: u32 = 0xFFFF_FFFE;
type OnNeed = unsafe extern "C" fn(usize, Stream, i32, i32);

macro_rules! sdl {
    ($($name:ident: $c:literal ($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(clippy::type_complexity)]
        struct Sdl { $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }
        impl Sdl {
            // SAFETY: SDL3's own signatures; the library is never let go
            unsafe fn of(l: &'static libloading::Library) -> Result<Sdl, libloading::Error> { Ok(Sdl { $($name: unsafe { *l.get($c)? },)* }) }
        }
    };
}
sdl! {
    init: b"SDL_InitSubSystem\0"(u32) -> bool;
    quit: b"SDL_QuitSubSystem\0"(u32);
    hint: b"SDL_SetHint\0"(*const i8, *const i8) -> bool;
    error: b"SDL_GetError\0"() -> *const i8;
    open: b"SDL_OpenAudioDeviceStream\0"(u32, *const Spec, Option<OnNeed>, usize) -> Stream;
    close: b"SDL_DestroyAudioStream\0"(Stream);
    resume: b"SDL_ResumeAudioStreamDevice\0"(Stream) -> bool;
    queued: b"SDL_GetAudioStreamQueued\0"(Stream) -> i32;
    put: b"SDL_PutAudioStreamData\0"(Stream, usize, i32) -> bool;
    get: b"SDL_GetAudioStreamData\0"(Stream, usize, i32) -> i32;
    clear: b"SDL_ClearAudioStream\0"(Stream) -> bool;
    playing: b"SDL_GetAudioPlaybackDevices\0"(*mut i32) -> usize;
    recording: b"SDL_GetAudioRecordingDevices\0"(*mut i32) -> usize;
    name: b"SDL_GetAudioDeviceName\0"(u32) -> *const i8;
    free: b"SDL_free\0"(usize);
}
const AUDIO: u32 = 0x10;

/// SDL3, if it's there: by its name (s&box's window has it loaded already),
/// or beside this library.
fn sdl() -> Option<&'static Sdl> {
    static SDL: OnceLock<Option<Sdl>> = OnceLock::new();
    SDL.get_or_init(|| {
        let names: &[&str] = if cfg!(windows) { &["SDL3.dll"] } else if cfg!(target_os = "macos") { &["libSDL3.0.dylib", "libSDL3.dylib"] } else { &["libSDL3.so.0", "libSDL3.so"] };
        let bin = std::path::Path::new(&crate::impls::game_root()).join("bin");
        let beside = std::fs::read_dir(&bin).into_iter().flatten().flatten().map(|d| d.path()).filter(|d| d.is_dir());
        let places: Vec<std::path::PathBuf> = std::iter::once(std::path::PathBuf::new()).chain(beside).collect();
        // SAFETY: SDL's own start-up is all that loading it runs
        let lib = places.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).find_map(|p| unsafe { libloading::Library::new(p) }.ok())?;
        unsafe { Sdl::of(Box::leak(Box::new(lib))) }.map_err(|e| crate::trace::note(&format!("sound: SDL3: {e}"))).ok()
    }).as_ref()
}
fn why(s: &Sdl) -> String { let p = unsafe { (s.error)() }; if p.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(p.cast()) }.to_string_lossy().into_owned() } }

/// What's played, written down too.
static CAPTURE: Mutex<Option<audio::Wav>> = Mutex::new(None);

pub fn start() -> bool {
    let none = std::env::var("ENGINE2_AUDIO_DEVICE").is_ok_and(|d| d == "none");
    let to = std::env::var("ENGINE2_AUDIO_CAPTURE").ok().filter(|p| !p.is_empty());
    if none && to.is_none() { return false; }
    let Some(s) = sdl() else { crate::trace::note("sound: no SDL3 to play it with"); return false };
    let nowhere = || unsafe { (s.hint)(c"SDL_AUDIO_DRIVER".as_ptr().cast(), c"dummy".as_ptr().cast()); (s.init)(AUDIO) };
    let ok = if none { nowhere() } else { let ok = unsafe { (s.init)(AUDIO) }; if !ok { crate::trace::note(&format!("sound: no sound card: {}", why(s))); } ok || (to.is_some() && nowhere()) };
    if let (true, Some(p)) = (ok, to) {
        match audio::Wav::create(&p) { Ok(w) => *CAPTURE.lock().unwrap() = Some(w), Err(e) => crate::trace::note(&format!("sound: {p}: {e}")) }
    }
    ok
}
pub fn stop() { if let Some(s) = sdl() { unsafe { (s.quit)(AUDIO) } } *CAPTURE.lock().unwrap() = None; }

/// The card has less than it wants: managed mixes that much now, on this thread.
unsafe extern "C" fn need(_: usize, _: Stream, more: i32, _: i32) {
    let f = crate::managed(crate::slots::M_SandboxAudio_AudioOutput_OnDemand);
    if more <= 0 || f == 0 { return; }
    let f: extern "C" fn(i32) = unsafe { std::mem::transmute(f) };
    f(more / 8)
}
/// Stereo floats at `rate`, to a device (0: whichever is the default, as it changes).
pub fn open(device: u32, rate: i32) -> Stream {
    let Some(s) = sdl() else { return 0 };
    let p = unsafe { (s.open)(if device == 0 { PLAYBACK } else { device }, &Spec { format: F32, channels: 2, freq: rate }, Some(need), 0) };
    if p == 0 { crate::trace::note(&format!("sound: no device to play to: {}", why(s))); }
    p
}
pub fn close(p: Stream) { if let (Some(s), true) = (sdl(), p != 0) { unsafe { (s.close)(p) } } }
pub fn resume(p: Stream) -> bool { sdl().is_some_and(|s| p != 0 && unsafe { (s.resume)(p) }) }
/// Frames mixed and not played yet; less than none if it's failed.
pub fn queued(p: Stream) -> i32 { match sdl() { Some(s) if p != 0 => match unsafe { (s.queued)(p) } { n if n < 0 => -1, n => n / 8 }, _ => -1 } }
pub fn clear(p: Stream) { if let (Some(s), true) = (sdl(), p != 0) { unsafe { (s.clear)(p); } } }
/// # Safety
/// `samples` is `frames` stereo floats.
pub unsafe fn submit(p: Stream, samples: usize, frames: i32) {
    if samples == 0 || frames <= 0 { return; }
    if let (Some(s), true) = (sdl(), p != 0) { unsafe { (s.put)(p, samples, frames * 8); } }
    if let Some(w) = CAPTURE.lock().unwrap().as_mut() { w.write(unsafe { core::slice::from_raw_parts(samples as *const f32, frames as usize * 2) }) }
}
pub fn devices(count: &mut i32) -> usize { sdl().map_or(0, |s| unsafe { (s.playing)(count) }) }
pub fn free(p: usize) { if let (Some(s), true) = (sdl(), p != 0) { unsafe { (s.free)(p) } } }
pub fn device_name(id: u32) -> String {
    let Some(s) = sdl() else { return String::new() };
    let p = unsafe { (s.name)(id) };
    if p.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(p.cast()) }.to_string_lossy().into_owned() }
}

// ---- voices

pub fn microphones() -> Vec<u32> {
    let Some(s) = sdl() else { return Vec::new() };
    let mut n = 0;
    let p = unsafe { (s.recording)(&mut n) };
    if p == 0 { return Vec::new(); }
    let ids = unsafe { core::slice::from_raw_parts(p as *const u32, n.max(0) as usize) }.to_vec();
    free(p);
    ids
}
pub fn default_microphone() -> String { if microphones().is_empty() { String::new() } else { device_name(RECORDING) } }
/// One by its name ("": the default), heard in mono floats at `rate`.
pub fn listen(name: &str, rate: i32) -> Stream {
    let Some(s) = sdl() else { return 0 };
    let id = if name.is_empty() { Some(RECORDING) } else { microphones().into_iter().find(|&m| device_name(m) == name) };
    let Some(id) = id else { return 0 };
    let p = unsafe { (s.open)(id, &Spec { format: F32, channels: 1, freq: rate }, None, 0) };
    if p == 0 { crate::trace::note(&format!("sound: no microphone: {}", why(s))); return 0; }
    if !resume(p) { close(p); return 0; }
    p
}
pub fn heard(p: Stream, into: usize, most: i32) -> i32 { match sdl() { Some(s) if p != 0 && into != 0 && most > 0 => unsafe { (s.get)(p, into, most * 4) }.max(0) / 4, _ => 0 } }

pub struct Encoder(*mut opus::OpusEncoder);
impl Encoder {
    pub fn new(rate: i32, bitrate: i32) -> Option<Encoder> {
        let mut error = 0;
        let p = unsafe { opus::opus_encoder_create(rate, 1, opus::OPUS_APPLICATION_VOIP, &mut error) };
        if error != opus::OPUS_OK || p.is_null() { return None; }
        unsafe { opus::opus_encoder_ctl!(p, opus::OPUS_SET_BITRATE_REQUEST, bitrate) };
        Some(Encoder(p))
    }
    pub fn encode(&mut self, samples: &[f32], out: &mut [u8]) -> i32 { unsafe { opus::opus_encode_float(self.0, samples.as_ptr(), samples.len() as i32, out.as_mut_ptr(), out.len() as i32) } }
}
impl Drop for Encoder { fn drop(&mut self) { unsafe { opus::opus_encoder_destroy(self.0) } } }

/// Opus packets as they come: a voice, or a file managed takes apart itself.
pub struct Live { opus: OpusState, channels: usize }
impl Live {
    pub fn new(rate: i32, channels: i32) -> Option<Live> { let channels = usize::try_from(channels).ok()?; Some(Live { opus: OpusState::new(rate, channels)?, channels }) }
    pub fn channels(&self) -> i32 { self.channels as i32 }
    pub fn decode(&mut self, packet: &[u8], out: &mut [i16]) -> i32 { if packet.is_empty() || out.is_empty() { return -1; } let n = out.len() / self.channels; self.opus.decode(packet, out, n) }
}

#[cfg(test)]
mod tests {
    use super::*;

    // made for this with ffmpeg: a rising tone on the left, a steady one on the right, 0.7 s
    static TONE_MP3: &[u8] = include_bytes!("tones/tone.mp3");
    static TONE_OGG: &[u8] = include_bytes!("tones/tone.ogg");
    static TONE_OPUS: &[u8] = include_bytes!("tones/tone.opus");

    /// What a compiled sound's reader sees: rate, format, channels, loop,
    /// frames, header, table, samples (as Borealis.Source2's SoundResource).
    #[allow(clippy::type_complexity)]
    fn read(b: &'static [u8]) -> (i32, i32, i32, (i32, i32), i32, &'static [u8], Vec<u32>, &'static [u8]) {
        let w = |at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        assert_eq!((&b[16..20], w(12), b[6]), (&b"DATA"[..], 1, 5));
        let d = 28;
        let array = |field: usize, size: usize| if w(d + field) == 0 { &b[0..0] } else { let at = d + field + w(d + field) as usize; &b[at..at + w(d + field + 4) as usize * size] };
        let head = w(0) as usize;
        assert_eq!(b.len(), head + w(d + 28) as usize);
        (w(d) & 0xffff, b[d + 2] as i32, b[d + 3] as i32, (w(d + 4), w(d + 44)), w(d + 8), array(20, 1), array(32, 4).chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect(), &b[head..])
    }
    fn open(b: Vec<u8>) -> (Decoder, usize, usize) {
        let (rate, format, channels, _, frames, header, table, samples) = read(b.leak());
        (Decoder::open(format, rate, channels, frames, samples, header, &table).unwrap(), channels as usize, frames as usize)
    }

    /// How loud a frequency is in some samples.
    fn tone(s: &[i16], channels: usize, channel: usize, rate: f32, hz: f32) -> f32 {
        let (mut re, mut im, n) = (0f32, 0f32, s.len() / channels);
        for i in 0..n { let (a, x) = (i as f32 * hz / rate * std::f32::consts::TAU, s[i * channels + channel] as f32 / 32768.0); re += x * a.cos(); im += x * a.sin(); }
        (re * re + im * im).sqrt() * 2.0 / n as f32
    }

    #[test]
    fn each_kind_decodes_whole_and_from_anywhere() {
        for (name, source, format, rate, frames) in [("mp3", TONE_MP3, MP3, 44100, 30870), ("ogg", TONE_OGG, VORBIS, 44100, 30870), ("opus", TONE_OPUS, OPUS, 48000, 33600)] {
            let made = compiled(source, None).unwrap();
            let r = read(made.clone().leak());
            assert_eq!((r.0, r.1, r.2, r.3, r.4), (rate, format, 2, (-1, 0), frames), "{name}");
            let (mut d, c, n) = open(made.clone());
            let mut all = vec![0i16; n * c];
            // a mixer's blocks, more or less
            let mut at = 0;
            while at < n { let k = d.read(&mut all[at * c..((at + 777).min(n)) * c]); assert!(k > 0, "{name} at {at}"); at += k; }
            assert_eq!(d.read(&mut [0; 64]), 0, "{name} is over");
            assert!((tone(&all[8000..], c, 1, rate as f32, 660.0) - 0.3).abs() < 0.03, "{name}: {}", tone(&all[8000..], c, 1, rate as f32, 660.0));
            assert!(tone(&all[8000..], c, 0, rate as f32, 660.0 * 3.0) < 0.05);
            // from anywhere, forwards or back: what was there. Opus goes by what it
            // was before, and settles: near (a sample out would be further off)
            let near = if format == OPUS { 1800 } else { 0 };
            for from in [20000, 3, 0, 1152, 1151, 29000, 12345, n - 1] {
                assert!(d.seek(from));
                let mut some = vec![0i16; 500 * c];
                let k = d.read(&mut some);
                assert_eq!(k, 500.min(n - from), "{name} from {from}");
                let most = some[..k * c].iter().zip(&all[from * c..]).map(|(a, b)| (*a as i32 - *b as i32).abs()).max().unwrap();
                assert!(most <= near, "{name} from {from}: {most} apart");
            }
        }
    }

    #[test]
    fn what_is_not_as_it_says_is_not_opened() {
        let good = compiled(TONE_OGG, None).unwrap().leak();
        let (rate, format, channels, _, frames, _, _, samples) = read(good);
        assert!(Decoder::open(format, rate, channels, frames, samples, &[], &[]).is_some());
        for (r, c, f) in [(rate + 1, channels, frames), (rate, channels - 1, frames), (rate, channels, frames + 1)] { assert!(Decoder::open(format, r, c, f, samples, &[], &[]).is_none()); }
        let mut broken = samples.to_vec();
        broken[0] = 0;
        assert!(Decoder::open(format, rate, channels, frames, broken.leak(), &[], &[]).is_none());
        for format in [MP3, OPUS, VORBIS, 9] { assert!(Decoder::open(format, 44100, 2, 100, &[1, 2, 3], &[], &[0, 0, 3]).is_none_or(|mut d| d.read(&mut [0; 8]) == 0), "{format}"); }
        for junk in [&b""[..], b"RIFF", b"OggS", b"OggSOpusHead", &[0xff; 900]] { assert!(compiled(junk, None).is_err()); }
    }

    /// The same stream twice, as one file: played through both.
    #[test]
    fn a_chain_of_streams_is_one_sound() {
        let mut second = TONE_OGG.to_vec();
        let mut at = 0;
        while at < second.len() {
            let n = second[at + 26] as usize;
            let end = at + 27 + n + second[at + 27..at + 27 + n].iter().map(|&x| x as usize).sum::<usize>();
            second[at + 14] ^= 1;
            second[at + 22..at + 26].fill(0);
            let crc = second[at..end].iter().fold(0u32, |c, &b| (0..8).fold(c ^ (b as u32) << 24, |c, _| c << 1 ^ if c >> 31 != 0 { 0x04c1_1db7 } else { 0 }));
            second[at + 22..at + 26].copy_from_slice(&crc.to_le_bytes());
            at = end;
        }
        let one = vorbis(TONE_OGG).unwrap();
        let two = vorbis(&[TONE_OGG, &second].concat()).unwrap();
        assert_eq!((two.0, two.1, two.2.len()), (one.0, one.1, one.2.len() * 2));
        assert!(two.2[..one.2.len()] == one.2[..] && two.2[one.2.len()..] == one.2[..]);
        let (mut d, c, n) = open(compiled(&[TONE_OGG, &second].concat(), None).unwrap());
        for from in [40000, 100, 30870, 30869] {
            let mut some = vec![0i16; 300 * c];
            assert!(d.seek(from) && d.read(&mut some) == 300 && n == 61740);
            assert!(some[..] == two.2[from * c..][..300 * c], "from {from}");
        }
        // one after another, but not alike
        let mut other = second.clone();
        other[40] ^= 1; // its rate
        assert!(vorbis(&[TONE_OGG, &other].concat()).is_none());
    }

    /// Far into a long one, from the page before it, is where playing gets to.
    /// ENGINE2_LONG_OGG=<an Ogg Vorbis file of some minutes>
    #[test]
    #[ignore]
    fn far_into_a_long_one_is_where_it_says() {
        let source: &'static [u8] = std::fs::read(std::env::var("ENGINE2_LONG_OGG").unwrap()).unwrap().leak();
        let (_, c, all) = vorbis(source).unwrap();
        let (mut d, _, n) = open(compiled(source, None).unwrap());
        for k in [3, 1, 7, 5, 9, 2] {
            let (from, t) = (n / 10 * k + 17, std::time::Instant::now());
            let mut some = vec![0i16; 700 * c];
            assert!(d.seek(from) && d.read(&mut some) == 700);
            eprintln!("to {from} in {:.1} ms", t.elapsed().as_secs_f32() * 1000.0);
            assert!(some[..] == all[from * c..][..700 * c], "from {from}");
        }
    }

    fn a_wav(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        let mut b = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        for w in [16, 1 | (channels as u32) << 16, rate, rate * channels as u32 * 2, channels as u32 * 2 | 16 << 16] { b.extend(w.to_le_bytes()); }
        b.extend(b"data");
        b.extend((samples.len() as u32 * 2).to_le_bytes());
        b.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
        let n = b.len() as u32 - 8;
        b[4..8].copy_from_slice(&n.to_le_bytes());
        b
    }

    #[test]
    fn a_source_is_made_as_its_settings_say() {
        let samples: Vec<i16> = (0..48000).flat_map(|i| [(i % 100) as i16 * 100, 0]).collect();
        let r = read(compiled(&a_wav(48000, 2, &samples), None).unwrap().leak());
        assert_eq!((r.0, r.1, r.2, r.3, r.4), (48000, 0, 2, (-1, 0), 48000));
        assert!(r.7.chunks(2).zip(&samples).all(|(a, b)| i16::from_le_bytes([a[0], a[1]]) == *b));
        // its loop, as s&box's test of it has it
        let set = br#"{"guid":"x","loop":true,"start":0.25,"end":0.5}"#;
        assert_eq!(read(compiled(&a_wav(48000, 2, &samples), Some(set)).unwrap().leak()).3, (12000, 24000));
        assert_eq!(read(compiled(TONE_MP3, Some(br#"{"loop":true}"#)).unwrap().leak()).3, (0, 0));
        let r = read(compiled(&a_wav(48000, 2, &samples), Some(br#"{"forceMono":true,"gain":-6.0206}"#)).unwrap().leak());
        assert_eq!((r.2, r.4, i16::from_le_bytes([r.7[20], r.7[21]])), (1, 48000, 250), "half of half of 1000");
        // too many a second for the header
        let r = read(compiled(&a_wav(192000, 1, &vec![1000; 19200]), Some(set)).unwrap().leak());
        assert_eq!((r.0, r.4, i16::from_le_bytes([r.7[20], r.7[21]])), (48000, 4800, 1000));
    }

    #[test]
    fn a_voice_is_said_and_heard() {
        let (mut e, mut d) = (Encoder::new(24000, 32000).unwrap(), Live::new(24000, 1).unwrap());
        let mut heard = Vec::new();
        for f in 0..50 {
            let said: Vec<f32> = (0..480).map(|i| ((f * 480 + i) as f32 * 300.0 / 24000.0 * std::f32::consts::TAU).sin() * 0.5).collect();
            let mut packet = [0u8; 1000];
            let n = e.encode(&said, &mut packet);
            assert!(n > 0 && n < 300, "{n}");
            let mut out = [0i16; 2880];
            let k = d.decode(&packet[..n as usize], &mut out);
            assert_eq!(k, 480);
            heard.extend_from_slice(&out[..480]);
        }
        assert!((tone(&heard[4800..], 1, 0, 24000.0, 300.0) - 0.5).abs() < 0.05);
        assert!(d.decode(&[], &mut [0; 480]) < 0 && Encoder::new(12345, 32000).is_none());
    }

    /// Sounds s&box compiled, where this machine has some: every MP3 as long
    /// as it says, and decoding. ENGINE2_SOUNDS=<a folder of .vsnd_c>
    #[test]
    #[ignore]
    fn sounds_are_as_long_as_the_engine_says() {
        fn all(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) { for e in std::fs::read_dir(d).unwrap().flatten() { let p = e.path(); if p.is_dir() { all(&p, out) } else if p.to_string_lossy().ends_with(".vsnd_c") { out.push(p) } } }
        let mut files = Vec::new();
        all(std::env::var("ENGINE2_SOUNDS").unwrap().as_ref(), &mut files);
        let (mut mp3s, mut same) = (0, 0);
        for f in files {
            let b: &'static [u8] = std::fs::read(&f).unwrap().leak();
            let r = crate::assets::resource::Resource::parse(b.to_vec()).unwrap();
            let d = r.block("DATA").unwrap();
            let w = |at: usize| i32::from_le_bytes(d[at..at + 4].try_into().unwrap());
            if d[2] as i32 != MP3 { continue; }
            mp3s += 1;
            let samples = &b[u32::from_le_bytes(b[..4].try_into().unwrap()) as usize..];
            let have = nanomp3::SliceReader::<i16>::new(samples).total_samples().unwrap();
            if have as i32 == w(8) { same += 1 } else { eprintln!("{}: {have}, says {}", f.display(), w(8)); }
            let mut d = Decoder::open(MP3, w(0) & 0xffff, d[3] as i32, w(8), samples, &[], &[]).unwrap();
            let mut out = vec![0i16; w(8) as usize * d.channels()  as usize];
            assert_eq!(d.read(&mut out), w(8) as usize);
        }
        eprintln!("{same} of {mp3s} MP3s as long as they say");
    }
}
