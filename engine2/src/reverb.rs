//! A room's reverb (`CReverbEffect`): what's sent to it, ringing for as long
//! as managed says the room does, in three bands. Managed works the room out
//! by tracing rays in it, and how much of each sound is sent; its mixer
//! counts on this having no gain of its own: noise comes out each side as
//! loud as it went in, however long the room rings.
//!
//! A feedback delay network, as Steam Audio's is (its own isn't used):
//! sixteen delays, each heard through a filter that takes off what the room
//! would in that time, mixed into each other by a matrix that keeps their
//! energy. How loud that comes out follows from it, and is undone.
use crate::audio::{DeviceBuffers, RATE, SAMPLES};

const LINES: usize = 16;
type Row = [f32; LINES];
/// Samples each is long: 16 to 70 ms, no two with a common beat. The
/// shortest is longer than a mixer's block.
const LENGTHS: [usize; LINES] = [691, 773, 863, 953, 1049, 1171, 1297, 1429, 1571, 1733, 1907, 2099, 2309, 2543, 2797, 3079];
const FRAMES: usize = 4096;
/// Which way up each goes in, and out to the left and to the right: the two
/// share nothing (their product's sum is 0).
const IN: Row = [1., 1., -1., 1., -1., 1., 1., -1., -1., -1., 1., 1., 1., -1., 1., -1.];
const LEFT: Row = [1., -1., 1., 1., 1., -1., -1., 1., 1., -1., -1., 1., -1., -1., 1., 1.];
const RIGHT: Row = [-1., -1., 1., -1., 1., 1., -1., -1., 1., 1., -1., -1., 1., -1., 1., -1.];

/// Where the bands part, and where in each its decay is to be right.
const PARTS: [f32; 2] = [800.0, 8000.0];
pub const CENTRES: [f32; 3] = [400.0, 2500.0, 12000.0];

/// A one-pole low-pass's step for a frequency.
pub fn pole(hz: f32) -> f32 { 1.0 - (-std::f32::consts::TAU * hz / RATE as f32).exp() }

/// Gains for the three parts (below the first pole, between, above the
/// second) that together pass each band's centre as asked. The poles are
/// gentle, so each part is heard in the next: worked out from what comes out.
fn bands(want: [f32; 3]) -> [f32; 3] {
    let mut k = want;
    for _ in 0..40 { for b in 0..3 { let got = passed(&k, CENTRES[b]); k[b] = (k[b] * (want[b] / got.max(1e-6)).clamp(0.5, 2.0)).clamp(1e-6, 1e3); } }
    k
}
/// How much of a frequency those pass.
fn passed(k: &[f32; 3], hz: f32) -> f32 {
    let w = std::f32::consts::TAU * hz / RATE as f32;
    let low = |part: f32| { let a = pole(part); let (re, im) = (1.0 - (1.0 - a) * w.cos(), (1.0 - a) * w.sin()); let d = re * re + im * im; (a * re / d, -a * im / d) };
    let ((a, b), (c, d)) = (low(PARTS[0]), low(PARTS[1]));
    (k[2] + (k[1] - k[2]) * c + (k[0] - k[1]) * a).hypot((k[1] - k[2]) * d + (k[0] - k[1]) * b)
}

/// Mixes sixteen into each other, their energy as it was (Hadamard's matrix).
fn mix(v: &mut Row) {
    let mut half = LINES / 2;
    while half > 0 {
        for i in (0..LINES).step_by(half * 2) { for j in i..i + half { let (a, b) = (v[j], v[j + half]); (v[j], v[j + half]) = (a + b, a - b); } }
        half /= 2;
    }
    for x in v.iter_mut() { *x *= 0.25; }
}

/// Thickens what goes in, no louder or quieter at any frequency.
struct Allpass { past: Vec<f32>, at: usize }
impl Allpass {
    fn new(n: usize) -> Allpass { Allpass { past: vec![0.0; n], at: 0 } }
    fn run(&mut self, x: f32) -> f32 {
        let old = self.past[self.at];
        let v = x + 0.5 * old;
        self.past[self.at] = v;
        self.at = (self.at + 1) % self.past.len();
        old - 0.5 * v
    }
}

pub struct Reverb {
    /// the sixteen, side by side
    past: Vec<Row>,
    at: usize,
    low: [Row; 2],
    /// each line's gains, as its filter takes them (all of it, more of what's
    /// under the second pole, more of what's under the first)
    gains: [Row; 3],
    thicken: [Allpass; 2],
    /// what evens each band's loudness on the way out, and its poles, a side each
    even: [f32; 3],
    out: [[f32; 2]; 2],
    /// the decay times these are for
    times: [f32; 3],
}

impl Default for Reverb {
    fn default() -> Reverb {
        Reverb { past: vec![[0.0; LINES]; FRAMES], at: 0, low: [[0.0; LINES]; 2], gains: [[0.0; LINES]; 3], thicken: [Allpass::new(142), Allpass::new(379)], even: [0.0; 3], out: [[0.0; 2]; 2], times: [0.0; 3] }
    }
}

/// Three parts' gains, as steps from the top one.
fn steps(k: [f32; 3]) -> [f32; 3] { [k[2], k[1] - k[2], k[0] - k[1]] }

impl Reverb {
    /// Rings for these many seconds (to a thousandth, 60 dB) in each band.
    fn set(&mut self, times: [f32; 3]) {
        let times = times.map(|t| if t.is_finite() { t.clamp(0.05, 30.0) } else { 0.05 });
        if times == self.times { return; }
        self.times = times;
        let mut kept = [0f32; 3];
        for i in 0..LINES {
            let want = times.map(|t| 10f32.powf(-3.0 * LENGTHS[i] as f32 / RATE as f32 / t));
            let k = bands(want);
            // no frequency between or past the bands' centres rings longer
            // than the longest of them (or for ever)
            let (most, may) = ((0..62).map(|j| passed(&k, 20.0 * 1.12f32.powi(j))).fold(0.0, f32::max), want.into_iter().fold(0.0, f32::max));
            let k = if most > may { k.map(|k| k * may / most) } else { k };
            for (b, s) in steps(k).into_iter().enumerate() { self.gains[b][i] = s; }
            for b in 0..3 { kept[b] += passed(&k, CENTRES[b]).powi(2); }
        }
        // what goes in is what's lost: 1 = sixteen lines' worth, less what each keeps
        self.even = steps(bands(kept.map(|g| ((LINES as f32 - g) / g).sqrt())));
    }

    /// A block sent, as each side hears the room.
    pub fn run(&mut self, times: [f32; 3], input: &[f32; SAMPLES], left: &mut [f32; SAMPLES], right: &mut [f32; SAMPLES]) {
        self.set(times);
        let (a, b) = (pole(PARTS[0]), pole(PARTS[1]));
        for n in 0..SAMPLES {
            // one that isn't a number would ring for ever
            let x = if input[n].is_finite() { input[n] } else { 0.0 };
            let x = self.thicken[0].run(x);
            let x = self.thicken[1].run(x);
            let mut v = [0f32; LINES];
            for i in 0..LINES { v[i] = self.past[(self.at + FRAMES - LENGTHS[i]) % FRAMES][i]; }
            let (mut l, mut r) = (0.0, 0.0);
            for i in 0..LINES {
                self.low[0][i] += a * (v[i] - self.low[0][i]);
                self.low[1][i] += b * (v[i] - self.low[1][i]);
                v[i] = self.gains[0][i] * v[i] + self.gains[1][i] * self.low[1][i] + self.gains[2][i] * self.low[0][i];
                l += LEFT[i] * v[i];
                r += RIGHT[i] * v[i];
            }
            mix(&mut v);
            // a hum too faint to be heard is dropped before it's too small to be quick
            for i in 0..LINES { let y = v[i] + IN[i] * 0.25 * x; v[i] = if y.abs() < 1e-15 { 0.0 } else { y }; }
            self.past[self.at] = v;
            self.at = (self.at + 1) % FRAMES;
            for (y, p, into) in [(l, 0, &mut *left), (r, 1, &mut *right)] {
                let o = &mut self.out[p];
                o[0] += a * (y - o[0]);
                o[1] += b * (y - o[1]);
                into[n] = self.even[0] * y + self.even[1] * o[1] + self.even[2] * o[0];
            }
        }
    }

    /// Managed's buffers: all it sends as one, and two sides (or the left alone) back.
    pub fn apply(&mut self, times: [f32; 3], input: &DeviceBuffers, output: &mut DeviceBuffers) {
        let mut mono = [0f32; SAMPLES];
        for b in &input.bufs { for (m, x) in mono.iter_mut().zip(&b.0) { *m += x / input.bufs.len() as f32; } }
        let (mut l, mut r) = ([0f32; SAMPLES], [0f32; SAMPLES]);
        self.run(times, &mono, &mut l, &mut r);
        for (c, o) in output.bufs.iter_mut().enumerate() { match c { 0 => o.0 = l, 1 => o.0 = r, _ => o.0.fill(0.0) } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALL: [f32; 3] = [2.6, 2.2, 1.4]; // s&box's own two, from its benchmark
    const OFFICE: [f32; 3] = [0.9, 0.7, 0.5];
    const ROOMS: [[f32; 3]; 5] = [HALL, OFFICE, [0.3, 0.25, 0.2], [6.0, 5.0, 2.0], [0.5, 1.0, 0.8]];

    fn noise(seed: &mut u32) -> f32 { *seed ^= *seed << 13; *seed ^= *seed >> 17; *seed ^= *seed << 5; *seed as f32 / u32::MAX as f32 * 2.0 - 1.0 }
    fn run(r: &mut Reverb, times: [f32; 3], seconds: f32, mut x: impl FnMut(usize) -> f32) -> (Vec<f32>, Vec<f32>) {
        let (mut l, mut rr) = (Vec::new(), Vec::new());
        for b in 0..(seconds * RATE as f32) as usize / SAMPLES + 1 {
            let (mut i, mut a, mut c) = ([0f32; SAMPLES], [0f32; SAMPLES], [0f32; SAMPLES]);
            for (n, i) in i.iter_mut().enumerate() { *i = x(b * SAMPLES + n); }
            r.run(times, &i, &mut a, &mut c);
            l.extend(a);
            rr.extend(c);
        }
        (l, rr)
    }
    fn rms(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt() }
    /// What's around a frequency (a band-pass, twice over).
    fn around(x: &[f32], hz: f32) -> Vec<f32> {
        let w = std::f32::consts::TAU * hz / RATE as f32;
        let (alpha, mut y) = (w.sin() / 5.0, x.to_vec());
        for _ in 0..2 {
            let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
            for v in &mut y { let o = (alpha * (*v - x2) + 2.0 * w.cos() * y1 - (1.0 - alpha) * y2) / (1.0 + alpha); (x2, x1, y2, y1) = (x1, *v, y1, o); *v = o; }
        }
        y
    }
    /// How long a clap takes to die by 60 dB: as rooms are measured, by the
    /// energy still to come, from 5 dB down to 25.
    fn decay(x: &[f32]) -> f32 {
        let mut left: Vec<f64> = x.iter().rev().scan(0f64, |s, &x| { *s += (x * x) as f64; Some(*s) }).collect();
        left.reverse();
        let when = |db: f64| left.iter().position(|&e| e <= left[0] * 10f64.powf(db / 10.0)).unwrap() as f32;
        (when(-25.0) - when(-5.0)) / RATE as f32 * 3.0
    }

    #[test]
    fn a_room_rings_as_long_as_it_says_in_each_band() {
        for times in ROOMS {
            let (l, r) = run(&mut Reverb::default(), times, times[0].max(times[1]) * 1.5, |n| if n == 0 { 1.0 } else { 0.0 });
            for b in 0..3 {
                for (side, x) in [("left", &l), ("right", &r)] {
                    let t = decay(&around(x, CENTRES[b]));
                    eprintln!("{times:?} band {b} {side}: {t:.2} s");
                    assert!((t / times[b] - 1.0).abs() < 0.15, "{times:?}, band {b}, {side}: {t}");
                }
            }
        }
    }

    #[test]
    fn it_has_no_gain_of_its_own() {
        for times in ROOMS {
            let (mut seed, mut sent) = (7, Vec::new());
            let (l, r) = run(&mut Reverb::default(), times, 12.0, |_| { let x = noise(&mut seed); sent.push(x); x });
            // once it's full
            let from = 6 * RATE as usize;
            for (hz, what) in [(0.0, "all"), (CENTRES[0], "low"), (CENTRES[1], "mid"), (CENTRES[2], "high")] {
                let of = |x: &[f32]| if hz > 0.0 { rms(&around(x, hz)[from..]) } else { rms(&x[from..]) };
                for x in [&l, &r] {
                    let db = 20.0 * (of(x) / of(&sent)).log10();
                    eprintln!("{times:?} {what}: {db:+.2} dB");
                    assert!(db.abs() < 1.5, "{times:?} {what}: {db} dB");
                }
            }
            let shared = l[from..].iter().zip(&r[from..]).map(|(a, b)| a * b).sum::<f32>() / (l.len() - from) as f32 / rms(&l[from..]) / rms(&r[from..]);
            assert!(shared.abs() < 0.1, "the sides are {shared} alike");
        }
    }

    /// A clap in a room is a rush, not a rattle: a tenth of a second on, the
    /// echoes are as thick as noise is (as many past one deviation).
    #[test]
    fn its_echoes_run_together() {
        let (l, _) = run(&mut Reverb::default(), HALL, 0.5, |n| if n == 0 { 1.0 } else { 0.0 });
        let thick = |at: f32| { let w = &l[(at * RATE as f32) as usize..][..1000]; let d = rms(w); w.iter().filter(|x| x.abs() > d).count() as f32 / 1000.0 / 0.317 };
        eprintln!("{:.2} at 50 ms, {:.2} at 100, {:.2} at 200", thick(0.05), thick(0.1), thick(0.2));
        assert!(thick(0.1) > 0.75 && thick(0.2) > 0.85);
        assert!(l[..600].iter().all(|x| *x == 0.0), "nothing before the nearest wall");
    }

    #[test]
    fn it_never_runs_away() {
        let mut seed = 99;
        for _ in 0..8 {
            let times = [0; 3].map(|_| 0.05 * 400f32.powf(noise(&mut seed) * 0.5 + 0.5));
            let mut r = Reverb::default();
            let (l, _) = run(&mut r, times, 1.0, |_| noise(&mut seed));
            let loud = rms(&l[RATE as usize / 2..]);
            assert!(loud < 4.0, "{times:?}: {loud}");
            // it's no louder after, and another room may have it
            let (l, _) = run(&mut r, times, 3.0, |_| 0.0);
            assert!(rms(&l[2 * RATE as usize..]) < loud, "{times:?}");
            let (l, _) = run(&mut r, OFFICE, 2.0, |_| 0.0);
            assert!(rms(&l[3 * RATE as usize / 2..]) < 0.01 * loud, "{times:?}, then an office");
        }
        let mut r = Reverb::default();
        run(&mut r, [f32::NAN, f32::INFINITY, -1.0], 0.1, |n| if n == 9 { f32::NAN } else { f32::INFINITY });
        assert!(run(&mut r, HALL, 0.2, |_| 0.1).0.iter().all(|x| x.is_finite()));
    }
}
