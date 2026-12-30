//! Sync tracks: a clip's time as its sync events, so that a walk and a run
//! blended keep their feet together. A position is an event's number and how
//! far through it (2.5: halfway through the third); a clip with none has one,
//! all of it.

#[derive(Clone, Debug, PartialEq)]
pub struct Track { pub ids: Vec<u32>, first: f32, len: Vec<f32> }

impl Default for Track { fn default() -> Track { Track { ids: vec![0], first: 0.0, len: vec![1.0] } } }

impl Track {
    /// From events by their start (0 to 1); the last runs on into the first.
    pub fn of(events: &[(u32, f32)]) -> Track {
        let mut e: Vec<(u32, f32)> = events.iter().map(|&(i, t)| (i, t.clamp(0.0, 1.0))).filter(|e| e.1 < 1.0).collect();
        e.sort_by(|a, b| a.1.total_cmp(&b.1));
        e.dedup_by(|a, b| a.1 - b.1 < 1e-5);
        if e.is_empty() { return Track::default(); }
        let len = (0..e.len()).map(|i| if i + 1 < e.len() { e[i + 1].1 - e[i].1 } else { 1.0 - e[i].1 + e[0].1 }).collect();
        Track { ids: e.iter().map(|e| e.0).collect(), first: e[0].1, len }
    }
    pub fn count(&self) -> usize { self.len.len() }
    /// Event `i`: its ID, start and length.
    pub fn event(&self, i: usize) -> Option<(u32, f32, f32)> {
        let start = self.first + self.len.get(..i)?.iter().sum::<f32>();
        Some((*self.ids.get(i)?, if start >= 1.0 { start - 1.0 } else { start }, *self.len.get(i)?))
    }

    /// The time (0 to 1) at a position; `ending`: gone forward to it, so its
    /// end is the end and not the start again.
    pub fn time(&self, pos: f32, ending: bool) -> f32 {
        let n = self.count() as f32;
        let p = pos.rem_euclid(n);
        if ending && self.first < 1e-5 && (p < 1e-5 || n - p < 1e-5) && pos > 0.5 { return 1.0; }
        let k = (p as usize).min(self.count() - 1);
        let t = self.first + self.len[..k].iter().sum::<f32>() + (p - k as f32) * self.len[k];
        if t > 1.0 + 1e-6 { t - 1.0 } else if ending { t.min(1.0) } else if t > 1.0 - 1e-6 { 0.0 } else { t }
    }
    pub fn pos(&self, time: f32) -> f32 {
        if time >= 1.0 && self.first < 1e-5 { return self.count() as f32; }
        let mut d = (time - self.first).rem_euclid(1.0);
        for (k, &l) in self.len.iter().enumerate() {
            if d < l || k + 1 == self.count() { return k as f32 + (d / l.max(1e-9)).min(1.0); }
            d -= l;
        }
        0.0
    }
    /// The position a share of the whole on from one (back, if it's less than nothing).
    pub fn on(&self, pos: f32, share: f32) -> f32 {
        let n = self.count() as f32;
        let whole = share.trunc();
        let share = share - whole;
        // where the position ends, it goes on from the start
        let to = self.pos((self.time(pos, false) + share).rem_euclid(1.0));
        let from = pos.rem_euclid(n);
        let mut d = to - from;
        if share >= 0.0 && d < -1e-4 { d += n; }
        if share < 0.0 && d > 1e-4 { d -= n; }
        pos + d + whole * n
    }
    /// The first event with an ID; the closest to a position, if one's given.
    pub fn find(&self, id: u32, near: Option<f32>) -> Option<usize> {
        let of = || self.ids.iter().enumerate().filter(|(_, &i)| i == id).map(|(k, _)| k);
        match near {
            None => of().next(),
            Some(p) => { let n = self.count() as f32; let d = |k: usize| { let d = (k as f32 - p).rem_euclid(n); d.min(n - d) }; of().min_by(|&a, &b| d(a).total_cmp(&d(b))) }
        }
    }

    /// Two tracks at once: as many events as both go into, each between theirs.
    pub fn mix(a: &Track, b: &Track, w: f32) -> Track {
        let (n, m) = (a.count(), b.count());
        fn gcd(a: usize, b: usize) -> usize { if b == 0 { a } else { gcd(b, a % b) } }
        let l = n / gcd(n, m) * m;
        // more than anybody made: the one there's more of
        if l > 256 { return if w < 0.5 { a.clone() } else { b.clone() }; }
        let (ra, rb) = (n as f32 / l as f32, m as f32 / l as f32);
        let lead = if w < 0.5 { a } else { b };
        Track {
            ids: (0..l).map(|i| lead.ids[i % lead.count()]).collect(),
            first: a.first * ra * (1.0 - w) + b.first * rb * w,
            len: (0..l).map(|i| a.len[i % n] * ra * (1.0 - w) + b.len[i % m] * rb * w).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_and_a_time_are_one() {
        for t in [Track::default(), Track::of(&[(1, 0.0), (2, 0.25), (3, 0.5)]), Track::of(&[(1, 0.1), (2, 0.6)]), Track::mix(&Track::of(&[(1, 0.1), (2, 0.6)]), &Track::of(&[(1, 0.0), (2, 0.2), (3, 0.5)]), 0.3)] {
            assert!((t.len.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{t:?}");
            for i in 0..20 { let x = i as f32 / 20.0; assert!((t.time(t.pos(x), false) - x).abs() < 1e-4, "{t:?} at {x}"); }
        }
        assert_eq!(Track::default().time(1.0, true), 1.0);
        assert_eq!(Track::default().time(1.0, false), 0.0);
    }

    #[test]
    fn a_position_goes_on_past_the_end_and_back_past_the_start() {
        let t = Track::of(&[(1, 0.0), (2, 0.25)]);
        assert!((t.on(1.9, 0.2) - 2.5).abs() < 1e-3, "{}", t.on(1.9, 0.2));
        assert!((t.on(0.4, -0.2) + 0.1333).abs() < 1e-3, "{}", t.on(0.4, -0.2));
        assert!((t.on(0.0, 0.1) - 0.4).abs() < 1e-3);
        assert_eq!(t.find(2, None), Some(1));
        assert_eq!(Track::mix(&t, &Track::of(&[(1, 0.0), (2, 0.2), (3, 0.5)]), 0.5).count(), 6);
    }
}
