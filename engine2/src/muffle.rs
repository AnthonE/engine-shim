//! A sound on its way to the ear (`CDirectEffect`): how far it is, the air
//! between, and what's in the way, which takes more of some of it than of the
//! rest: behind concrete a voice is a mumble, not a quieter voice. The same
//! filters what's sent to its room's reverb. Managed traces the walls and
//! says how much comes through each in three bands.
//!
//! Two shelves, one between each band and the next, each made of three gentle
//! ones, their slopes midway: steep enough for every material managed has, and
//! with nothing in the way they pass a sound untouched, bit for bit.
use crate::audio::{DeviceBuffers, SAMPLES};
use crate::reverb::pole;

/// Where managed's three bands are (its AcousticOcclusion), and midway
/// between each and the next.
pub const CENTRES: [f32; 3] = [400.0, 2500.0, 8000.0];
const PARTS: [f32; 2] = [1000.0, 4472.0];
const STAGES: usize = 3;

/// How much of the way to what's asked each block goes: Steam Audio's, which
/// managed counts on to know when a sound has died away.
const GLIDE: f32 = 0.25;

/// A level, and what a stage of each shelf leaves of what's above it (1: all).
type Shape = [f32; 3];

/// A stage's low-pass: a shelf's slope is as far above its corner as it goes
/// down, so the corner is lower the more it takes.
fn corner(part: f32, r: f32) -> f32 { pole((part * r.sqrt()).min(20000.0)) }
/// What a shape passes of a band's centre.
fn passed(s: &Shape, band: usize) -> f32 {
    let (sin, cos) = (std::f32::consts::TAU * CENTRES[band] / crate::audio::RATE as f32).sin_cos();
    let one = |k: usize| {
        let (r, a) = (s[k + 1], corner(PARTS[k], s[k + 1]));
        let (re, im) = (1.0 - (1.0 - a) * cos, (1.0 - a) * sin);
        let d = re * re + im * im;
        ((r + (1.0 - r) * a * re / d).powi(2) + ((1.0 - r) * a * im / d).powi(2)).powf(STAGES as f32 / 2.0)
    };
    s[0] * one(0) * one(1)
}
/// The shape that passes these three gains. A shelf is heard a little on
/// either side of itself: worked out from what comes out, from `near` if
/// that's one like it.
fn shape(want: [f32; 3], near: Option<Shape>) -> Shape {
    let want = want.map(|g| g.max(1e-9));
    // a difference nobody could hear (air's, near by) isn't made
    if (want[1] / want[0] - 1.0).abs() < 2e-3 && (want[2] / want[1] - 1.0).abs() < 2e-3 { return [want[0], 1.0, 1.0]; }
    let mut s = near.map_or([1.0; 3], |n| [1.0, n[1], n[2]]);
    for _ in 0..24 {
        let mut most = 0f32;
        for k in 0..2 {
            let off = want[k + 1] / want[k] * passed(&s, k) / passed(&s, k + 1);
            s[k + 1] = (s[k + 1] * off.clamp(0.1, 10.0).cbrt()).clamp(0.01, 4.0);
            most = most.max((off - 1.0).abs());
        }
        if most < 1e-3 { break; }
    }
    // no louder anywhere than the loudest it's asked for
    let over = (0..3).map(|b| passed(&s, b)).fold(0.0, f32::max) / want.into_iter().fold(0.0, f32::max) * want[0] / passed(&s, 0);
    s[0] = want[0] / passed(&s, 0) / over.max(1.0);
    s
}

#[derive(Default)]
pub struct Direct {
    /// each band's gain now, and the shape that makes it (none yet: it starts
    /// as it's first asked to be)
    now: Option<([f32; 3], Shape)>,
    /// each channel's low-passes, a stage of each shelf at a time
    past: Vec<[[f32; 2]; STAGES]>,
}

impl Direct {
    /// `distance`: the level it's left with; `air`, `through`: what of each
    /// band the air and the walls leave; `open`: how much goes by no wall.
    pub fn run(&mut self, distance: f32, air: [f32; 3], open: f32, through: [f32; 3], input: &DeviceBuffers, output: &mut DeviceBuffers) {
        let want = [0, 1, 2].map(|b| { let g = distance * air[b] * (open + (1.0 - open) * through[b]); if g.is_finite() { g.max(0.0) } else { 0.0 } });
        let (gains, from) = self.now.unwrap_or_else(|| (want, shape(want, None)));
        let gains = [0, 1, 2].map(|b| { let g = gains[b] + (want[b] - gains[b]) * GLIDE; if (g - want[b]).abs() <= 1e-4 * want[b] { want[b] } else { g } });
        // one that has died away keeps its tone: there's nothing to hear it by
        let to = if gains.iter().all(|g| *g < 1e-7) { [0.0, from[1], from[2]] } else if self.now.is_some_and(|n| n.0 == gains) { from } else { shape(gains, Some(from)) };
        self.now = Some((gains, to));
        self.past.resize(input.bufs.len(), [[0.0; 2]; STAGES]);
        let corners = |s: &Shape| [corner(PARTS[0], s[1]), corner(PARTS[1], s[2])];
        let (c0, c1) = (corners(&from), corners(&to));
        let whole = [from[1], from[2], to[1], to[2]] == [1.0; 4];
        let step = [0, 1, 2].map(|k| (to[k] - from[k]) / SAMPLES as f32);
        for (c, o) in output.bufs.iter_mut().enumerate() {
            let Some(i) = input.bufs.get(c) else { o.0.fill(0.0); continue };
            let clean = |x: f32| if x.is_finite() { x } else { 0.0 };
            if whole { for n in 0..SAMPLES { o.0[n] = clean(i.0[n]) * (from[0] + step[0] * n as f32); } continue; }
            let p = &mut self.past[c];
            for n in 0..SAMPLES {
                let (s, t) = ([0, 1, 2].map(|k| from[k] + step[k] * n as f32), n as f32 / SAMPLES as f32);
                let a = [c0[0] + (c1[0] - c0[0]) * t, c0[1] + (c1[1] - c0[1]) * t];
                let mut x = clean(i.0[n]);
                for l in p.iter_mut() { for k in 0..2 {
                    l[k] += a[k] * (x - l[k]);
                    if l[k].abs() < 1e-15 { l[k] = 0.0; }
                    x += (1.0 - s[k + 1]) * (l[k] - x);
                } }
                o.0[n] = x * s[0];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{MixBuf, RATE};

    const OPEN: [f32; 3] = [1.0; 3];
    /// What managed lets through a wall of each (AcousticMaterial, three quarters of its loss).
    fn wall(measured: [f32; 3]) -> [f32; 3] { measured.map(|t: f32| t.powf(0.75)) }
    fn walls() -> [(&'static str, [f32; 3]); 10] {
        [("concrete", wall([0.015, 0.002, 0.001])), ("brick", wall([0.015; 3])), ("plaster", wall([0.056, 0.056, 0.004])), ("glass", wall([0.06, 0.044, 0.011])), ("fabric", wall([0.5, 0.3, 0.15])),
            ("metal", wall([0.2, 0.025, 0.01])), ("wood", wall([0.07, 0.014, 0.005])), ("carpet", wall([0.02, 0.005, 0.003])),
            // and round a corner, some way further (its DetourGain)
            ("half a metre round", round(0.5)), ("ten metres round", round(10.0))]
    }
    fn round(far: f32) -> [f32; 3] { [0.86f32, 0.137, 0.043].map(|l| 1.0 / (1.0 + 6.0 * far / l).sqrt()) }

    fn run(d: &mut Direct, blocks: usize, wall: [f32; 3], from: usize, x: impl Fn(usize) -> f32) -> Vec<f32> {
        let mut out = Vec::new();
        for b in 0..blocks {
            let i = DeviceBuffers { channels: 1, bufs: vec![MixBuf(std::array::from_fn(|n| x(from + b * SAMPLES + n)))].into_iter().collect() };
            let mut o = DeviceBuffers { channels: 1, bufs: vec![MixBuf([0.0; SAMPLES])].into_iter().collect() };
            d.run(1.0, OPEN, 0.0, wall, &i, &mut o);
            out.extend(o.bufs[0].0);
        }
        out
    }
    fn tone(hz: f32) -> impl Fn(usize) -> f32 { move |n| ((n as f64 * hz as f64 / RATE as f64).fract() as f32 * std::f32::consts::TAU).sin() * 0.5 }
    fn loud(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt() * 2f32.sqrt() * 2.0 }

    #[test]
    fn each_wall_takes_what_it_says_of_each_band() {
        for (name, through) in walls() {
            for b in 0..3 {
                let got = loud(&run(&mut Direct::default(), 40, through, 0, tone(CENTRES[b]))[10 * SAMPLES..]);
                let off = 20.0 * (got / through[b]).log10();
                eprintln!("{name}, {} Hz: {:.1} dB, {off:+.2} from what it says", CENTRES[b], 20.0 * got.log10());
                assert!(off.abs() < 0.5, "{name}, {} Hz: {off} dB out", CENTRES[b]);
            }
        }
    }

    #[test]
    fn with_nothing_in_the_way_nothing_is_changed() {
        let x = |n: usize| ((n * 7919) % 2003) as f32 / 1001.5 - 1.0;
        assert!(run(&mut Direct::default(), 8, OPEN, 0, x).iter().enumerate().all(|(n, y)| *y == x(n)));
        // a wall gone, it's itself again
        let mut d = Direct::default();
        run(&mut d, 20, walls()[0].1, 0, x);
        run(&mut d, 60, OPEN, 0, x);
        assert!(run(&mut d, 4, OPEN, 0, x).iter().enumerate().all(|(n, y)| *y == x(n)));
    }

    /// A wall come between, and gone again: a glide, a quarter of what's left
    /// each block, and no click (a bend past what the tone and the glide have).
    #[test]
    fn a_wall_comes_and_goes_without_a_click() {
        for (name, through) in walls() {
            for hz in [110.0, 400.0, 1500.0] {
                let (mut d, x) = (Direct::default(), tone(hz));
                let mut y = run(&mut d, 10, OPEN, 0, &x);
                for k in 0..6 { let from = y.len(); y.extend(run(&mut d, 20, if k % 2 == 0 { through } else { OPEN }, from, &x)); }
                let bend = |y: &[f32]| y.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0, f32::max);
                let own = bend(&y[..10 * SAMPLES]);
                assert!(bend(&y) < own * 1.2 + 1e-3, "{name}, {hz} Hz: bends {} where the tone does {own}", bend(&y));
            }
        }
        let mut d = Direct::default();
        run(&mut d, 1, OPEN, 0, |_| 0.0);
        for left in [0.75f32, 0.5625, 0.4219] { run(&mut d, 1, [0.0; 3], 0, |_| 0.0); assert!((d.now.unwrap().0[0] - left).abs() < 1e-3); }
    }

    #[test]
    fn whatever_it_is_given_it_stays_sound() {
        let mut d = Direct::default();
        for (n, w) in [[0.0; 3], [1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [f32::NAN; 3], [1e-8, 1.0, 1e-8], [1.0; 3]].into_iter().cycle().take(60).enumerate() {
            assert!(run(&mut d, 1 + n % 4, w, 0, |n| if n == 5 { f32::INFINITY } else { 1.0 }).iter().all(|y| y.is_finite() && y.abs() < 40.0), "{w:?}");
        }
    }
}
