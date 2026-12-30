//! An animation graph running: its nodes, from the root down, once an update.
//!
//! A value node works its value out when one first asks for it in an update.
//! A pose node plays: on by so many seconds, or, kept in step with another,
//! from one sync position to another (track.rs); it gives a pose, how far the
//! root moved and what its clips said on the way. A state machine looks at its
//! state's routes first, by what the last update left (its times, its events),
//! so a transition's first frame is the one it's taken on.
use std::collections::HashMap;
use std::sync::Arc;

use rapier3d::math::{Rotation, Vector};

use super::def::*;
use super::ik;
use super::res::*;
use super::track::Track;
use crate::animation::Xf;
use crate::assets::kv3::Value;

/// A graph and all it plays.
pub struct Loaded {
    pub graph: Graph,
    pub skeleton: Option<Arc<Skeleton>>,
    pub clips: Vec<Option<Arc<Clip>>>,
    pub graphs: Vec<Option<Arc<Loaded>>>,
    /// names of what the graph says, by ID
    pub names: HashMap<u32, std::ffi::CString>,
    /// nodes more than one plays: their pose is kept for the next
    pub shared: Vec<bool>,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Weights { pub bones: Vec<f32>, pub channels: Vec<f32> }

/// Something to reach or look at: a place, or a bone; with what's to be put on it.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Aim { pub at: Option<Xf>, pub bone: Option<u32>, pub offsets: Vec<(Vector, Rotation, bool, bool)> }

#[derive(Clone, PartialEq, Debug)]
pub enum Val { None, Bool(bool), Float(f32), Id(u32), Vector(Vector), Target(Aim), Mask(Arc<Weights>) }

impl Val {
    pub fn of(kind: Kind, v: &Value) -> Val {
        match kind {
            Kind::Bool => Val::Bool(v.as_i64().unwrap_or(0) != 0),
            Kind::Float => Val::Float(v.as_f64().unwrap_or(0.0) as f32),
            Kind::Id => Val::Id(match v { Value::String(s) => id_of(s), v => v.as_i64().unwrap_or(0) as u32 }),
            Kind::Vector => { let f = v.floats(); Val::Vector(if f.len() >= 3 { Vector::new(f[0], f[1], f[2]) } else { Vector::ZERO }) }
            Kind::Target => Val::Target(Aim::default()),
            _ => Val::None,
        }
    }
}

/// What a value node keeps from one update to the next.
#[derive(Clone)]
enum Mem { None, Held(Val), Ease { from: f32, to: f32, at: f32, now: f32 }, Spring { now: f32, speed: f32 }, Masks { from: Arc<Weights>, to: usize, at: f32 } }

/// What a pose node keeps.
enum Part { None, Machine(Machine), Choice(Option<usize>), Weight(f32), Graph(Box<Instance>), Mix { of: (usize, usize), weight: f32, at: [f32; 2] }, Layers(Vec<f32>) }

pub struct Machine { pub active: usize, pub taken: Option<Box<Taken>>, last: Option<Pose> }
/// A transition being made.
pub struct Taken { pub node: usize, to: usize, pub from: From, pub progress: f32, time: f32, synced: bool, pos: f32 }
pub enum From { State(usize), Taken(Box<Taken>), Still(Pose) }
impl Taken {
    fn uses(&self, state: usize) -> bool { self.to == state || match &self.from { From::State(s) => *s == state, From::Taken(t) => t.uses(state), From::Still(_) => false } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Entering = 0, In = 1, Leaving = 2 }

pub struct St {
    seen: u64,
    pub val: Val,
    mem: Mem,
    /// the update it last played in, and was last started in
    pub played: u64,
    started: u64,
    pub time: f32,
    pub previous: f32,
    pub duration: f32,
    pub track: Arc<Track>,
    /// where a blend of clips in step is (NaN: where its time says)
    pos: f32,
    loops: u32,
    begun: bool,
    pub valid: bool,
    // a state's
    inside: f32,
    phase: Phase,
    said: (usize, usize),
    before: (usize, usize),
    part: Part,
    kept: Option<Out>,
}
impl St {
    fn new() -> St {
        St { seen: 0, val: Val::None, mem: Mem::None, played: 0, started: 0, time: 0.0, previous: 0.0, duration: 0.0, track: Default::default(), pos: f32::NAN, loops: 0, begun: false, valid: false,
            inside: 0.0, phase: Phase::In, said: (0, 0), before: (0, 0), part: Part::None, kept: None }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Saying { Entry = 0, FullyIn = 1, Exit = 2, Timed = 3, Generic = 4 }
/// Something the graph said in an update.
#[derive(Clone, Copy, Debug)]
pub struct Said { pub id: u32, pub kind: Saying, pub weight: f32, pub idle: bool, quiet: bool }
/// A clip's event passed in an update.
#[derive(Clone)]
pub struct Passed { pub clip: Arc<Clip>, pub event: usize, pub weight: f32, quiet: bool }

#[derive(Clone)]
struct AsLayer { weight: f32, root: f32, mask: Option<Arc<Weights>> }
#[derive(Clone)]
struct Out { pose: Option<Pose>, root: Xf, layer: Option<AsLayer> }

pub struct Instance {
    pub g: Arc<Loaded>,
    pub st: Vec<St>,
    pub params: Vec<Val>,
    /// parameters true for the next update only
    pub pulsed: Vec<bool>,
    pub tick: u64,
    /// where the model is
    at: Xf,
    /// how deep in what's being left
    idle: u32,
    phase: Phase,
    pub said: Vec<Said>,
    heard: Vec<Said>,
    pub passed: Vec<Passed>,
    pub pose: Pose,
    pub root: Xf,
    pub external: HashMap<u32, Arc<Loaded>>,
    seed: u32,
    /// the seconds what is playing now goes on by
    step: f32,
}

fn blend(a: Pose, b: &Pose, w: f32, mask: Option<&Weights>) -> Pose {
    if mask.is_none() { if w <= 0.0 { return a; } if w >= 1.0 && !b.additive { return b.clone(); } }
    let of = |m: Option<&Vec<f32>>, i: usize| w * m.and_then(|m| m.get(i)).copied().unwrap_or(1.0);
    let mut out = a;
    if b.additive && !out.additive { add(&mut out, b, w, mask); return out; }
    for (i, (x, y)) in out.bones.iter_mut().zip(&b.bones).enumerate() { *x = mix(x, y, of(mask.map(|m| &m.bones), i)); }
    for (i, (x, y)) in out.channels.iter_mut().zip(&b.channels).enumerate() { *x += (y - *x) * of(mask.map(|m| &m.channels), i); }
    out
}
fn add(out: &mut Pose, b: &Pose, w: f32, mask: Option<&Weights>) {
    let of = |m: Option<&Vec<f32>>, i: usize| w * m.and_then(|m| m.get(i)).copied().unwrap_or(1.0);
    for (i, (x, y)) in out.bones.iter_mut().zip(&b.bones).enumerate() {
        let w = of(mask.map(|m| &m.bones), i);
        if w > 0.0 { *x = Xf { pos: x.pos + y.pos * w, rot: (x.rot * Rotation::IDENTITY.slerp(y.rot, w)).normalize(), scale: x.scale + y.scale * w }; }
    }
    for (i, (x, y)) in out.channels.iter_mut().zip(&b.channels).enumerate() { *x += y * of(mask.map(|m| &m.channels), i); }
}
/// `b` over `a` by its turns (and, `all`, its places) in the model's space.
fn over(s: &Skeleton, a: &Pose, b: &Pose, w: f32, mask: Option<&Weights>, all: bool) -> Pose {
    let (ma, mb) = (to_model(&s.parents, &a.bones), to_model(&s.parents, &b.bones));
    let mut out = blend(a.clone(), b, w, mask);
    let mut now: Vec<Xf> = Vec::with_capacity(ma.len());
    for i in 0..ma.len() {
        let w = w * mask.and_then(|m| m.bones.get(i)).copied().unwrap_or(1.0);
        let local = if all { out.bones[i] } else { Xf { rot: out.bones[i].rot, ..a.bones[i] } };
        let up = match s.parents[i] { p if p >= 0 => now[p as usize], _ => Xf::IDENTITY };
        let mut m = up.to_world(&local);
        if w > 0.0 { m.rot = ma[i].rot.slerp(mb[i].rot, w).normalize(); out.bones[i] = Xf { rot: (up.rot.inverse() * m.rot).normalize(), ..local }; }
        // what isn't covered stays as it was to its parent
        else { out.bones[i] = a.bones[i]; m = up.to_world(&a.bones[i]); }
        now.push(m);
    }
    out
}

pub fn ease(how: i64, t: f32) -> f32 {
    use std::f32::consts::{FRAC_PI_2, PI};
    let t = t.clamp(0.0, 1.0);
    if !(1..=21).contains(&how) { return t; }
    let (curve, side) = ((how - 1) / 3, (how - 1) % 3);
    let into = |t: f32| match curve {
        0..=3 => t.powi(curve as i32 + 2),
        4 => 1.0 - (t * FRAC_PI_2).cos(),
        5 => if t <= 0.0 { 0.0 } else { 2f32.powf(10.0 * (t - 1.0)) },
        _ => 1.0 - (1.0 - t * t).max(0.0).sqrt(),
    };
    match side {
        0 => into(t),
        1 => 1.0 - into(1.0 - t),
        _ if curve == 4 => (1.0 - (PI * t).cos()) / 2.0,
        _ => if t < 0.5 { into(2.0 * t) / 2.0 } else { 1.0 - into(2.0 - 2.0 * t) / 2.0 },
    }
}

/// A value on a curve of points (where, what, slope in, slope out).
fn curve(points: &[[f32; 4]], x: f32) -> f32 {
    let (Some(a), Some(b)) = (points.first(), points.last()) else { return 0.0 };
    if x <= a[0] { return a[1]; }
    if x >= b[0] { return b[1]; }
    let k = points.windows(2).position(|w| x < w[1][0]).unwrap_or(points.len() - 2);
    let (a, b) = (points[k], points[k + 1]);
    let d = b[0] - a[0];
    if d < 1e-9 { return b[1]; }
    let t = (x - a[0]) / d;
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * a[1] + (t3 - 2.0 * t2 + t) * d * a[3] + (3.0 * t2 - 2.0 * t3) * b[1] + (t3 - t2) * d * b[2]
}

/// Three sources and their weights for a place among points: in the triangle
/// it's in, or on the nearest edge.
fn place(at: &[[f32; 2]], triangles: &[usize], hull: &[usize], p: [f32; 2]) -> Vec<(usize, f32)> {
    for t in triangles.chunks_exact(3) {
        let (a, b, c) = (at[t[0]], at[t[1]], at[t[2]]);
        let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if d.abs() < 1e-9 { continue; }
        let u = ((b[1] - c[1]) * (p[0] - c[0]) + (c[0] - b[0]) * (p[1] - c[1])) / d;
        let v = ((c[1] - a[1]) * (p[0] - c[0]) + (a[0] - c[0]) * (p[1] - c[1])) / d;
        if u >= -1e-5 && v >= -1e-5 && u + v <= 1.0 + 1e-5 { return vec![(t[0], u.max(0.0)), (t[1], v.max(0.0)), (t[2], (1.0 - u - v).max(0.0))]; }
    }
    // without triangles, the points' own line
    let edges: Vec<(usize, usize)> = if hull.len() >= 2 { (0..hull.len()).map(|i| (hull[i], hull[(i + 1) % hull.len()])).collect() } else { (0..at.len()).flat_map(|i| (i + 1..at.len()).map(move |j| (i, j))).collect() };
    let mut best = (f32::MAX, vec![(0, 1.0)]);
    for (i, j) in edges {
        let (a, b) = (at[i], at[j]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
        let d = (a[0] + dx * t - p[0]).powi(2) + (a[1] + dy * t - p[1]).powi(2);
        if d < best.0 { best = (d, vec![(i, 1.0 - t), (j, t)]); }
    }
    best.1
}

type Drive = Option<(f32, f32)>;

impl Instance {
    pub fn new(g: Arc<Loaded>) -> Instance {
        let params: Vec<Val> = g.graph.parameters.iter().map(|(_, k, v)| Val::of(*k, v)).collect();
        let pose = reference(&g);
        Instance { st: (0..g.graph.nodes.len()).map(|_| St::new()).collect(), pulsed: vec![false; params.len()], params, tick: 1, at: Xf::IDENTITY, idle: 0, phase: Phase::In, said: vec![], heard: vec![], passed: vec![], pose, root: Xf::IDENTITY, external: HashMap::new(), seed: 0x9E37_79B9, step: 0.0, g }
    }

    pub fn parameter(&self, id: u32) -> Option<usize> { self.g.graph.parameters.iter().position(|p| p.0 == id) }
    /// Sets a parameter to a value of its kind; no if there's none such.
    pub fn set(&mut self, id: u32, v: Val) -> bool {
        let Some(i) = self.parameter(id) else { return false };
        if std::mem::discriminant(&self.params[i]) != std::mem::discriminant(&v) { return false; }
        self.params[i] = v;
        self.pulsed[i] = false;
        true
    }
    pub fn reset_parameter(&mut self, i: usize) {
        let (_, k, v) = &self.g.graph.parameters[i];
        self.params[i] = Val::of(*k, v);
        self.pulsed[i] = false;
    }
    /// A bool is true for one update.
    pub fn pulse(&mut self, id: u32) -> bool {
        match self.parameter(id) { Some(i) if matches!(self.params[i], Val::Bool(_)) => { self.pulsed[i] = true; true } _ => false }
    }
    /// The graph is saying this now.
    pub fn tagged(&self, id: u32) -> bool { self.said.iter().any(|s| s.id == id && !s.quiet) }

    /// On by `dt` seconds, the model at `at`.
    pub fn run(&mut self, dt: f32, at: Xf) {
        let g = self.g.clone();
        let out = self.update(&g, dt, None, at);
        self.pulsed.iter_mut().for_each(|p| *p = false);
        self.root = out.root;
        self.pose = self.whole(&g, out.pose);
    }

    fn update(&mut self, g: &Loaded, dt: f32, drive: Drive, at: Xf) -> Out {
        self.tick += 1;
        self.at = at;
        self.step = dt;
        self.heard = std::mem::take(&mut self.said);
        self.passed.clear();
        for i in 0..self.st.len() { if g.graph.persistent[i] { self.val(g, i as Idx); } }
        self.play(g, g.graph.root, dt, drive)
    }

    /// A pose, whatever was given: what adds goes on the reference pose.
    fn whole(&self, g: &Loaded, p: Option<Pose>) -> Pose {
        match p { Some(p) if !p.additive => p, Some(p) => { let mut r = reference(g); add(&mut r, &p, 1.0, None); r } None => reference(g) }
    }

    // values

    fn bool(&mut self, g: &Loaded, i: Idx, or: bool) -> bool { match self.val(g, i) { Val::Bool(b) => b, _ => or } }
    fn float(&mut self, g: &Loaded, i: Idx, or: f32) -> f32 { match self.val(g, i) { Val::Float(f) if f.is_finite() => f, _ => or } }
    fn id(&mut self, g: &Loaded, i: Idx) -> u32 { match self.val(g, i) { Val::Id(v) => v, _ => 0 } }
    fn vector(&mut self, g: &Loaded, i: Idx) -> Option<Vector> { match self.val(g, i) { Val::Vector(v) => Some(v), _ => None } }
    fn aim(&mut self, g: &Loaded, i: Idx) -> Aim { match self.val(g, i) { Val::Target(t) => t, _ => Aim::default() } }
    fn mask(&mut self, g: &Loaded, i: Idx) -> Option<Arc<Weights>> { match self.val(g, i) { Val::Mask(m) => Some(m), _ => None } }

    fn val(&mut self, g: &Loaded, i: Idx) -> Val {
        if i < 0 { return Val::None; }
        let i = i as usize;
        if self.st[i].seen == self.tick { return self.st[i].val.clone(); }
        // asked for last update too: goes on; else begins again
        let on = self.st[i].seen + 1 == self.tick;
        let v = self.work_out(g, i, on);
        let st = &mut self.st[i];
        st.seen = self.tick;
        st.val = v.clone();
        v
    }

    fn work_out(&mut self, g: &Loaded, i: usize, on: bool) -> Val {
        use Node::*;
        let mem = std::mem::replace(&mut self.st[i].mem, Mem::None);
        match &g.graph.nodes[i] {
            Parameter(_) => match self.params.get(i) { Some(_) if self.pulsed[i] => Val::Bool(true), Some(v) => v.clone(), None => Val::None },
            Virtual(c) => self.val(g, *c),
            Bool(b) => Val::Bool(*b),
            Float(f) => Val::Float(*f),
            Id(v) => Val::Id(*v),
            Vector(v) => Val::Vector(self::Vector::from_array(*v)),
            Target { at, turn, set, bone } => Val::Target(Aim { at: (*set && bone.is_none()).then(|| Xf { pos: self::Vector::from_array(*at), rot: Rotation::from_array(*turn).normalize(), scale: self::Vector::ONE }), bone: if *set { *bone } else { None }, offsets: vec![] }),
            Not(a) => Val::Bool(!self.bool(g, *a, false)),
            // all of them, though the first may settle it: some keep time
            And(a) => Val::Bool(a.iter().fold(true, |x, &a| self.bool(g, a, false) && x)),
            Or(a) => Val::Bool(a.iter().fold(false, |x, &a| self.bool(g, a, false) || x)),
            Cached { from, on_init, .. } => {
                let held = match mem { Mem::Held(v) if on && (*on_init || self.idle > 0) => v, _ => self.val(g, *from) };
                self.st[i].mem = Mem::Held(held.clone());
                held
            }
            Compare { a, b, with, how, near } => {
                let (x, y) = (self.float(g, *a, 0.0), self.float(g, *b, *with));
                Val::Bool(match how { 0 => x >= y, 1 => x <= y, 2 => (x - y).abs() <= near.max(1e-6), 3 => x > y, _ => x < y })
            }
            Within { a, min, max, inclusive } => { let x = self.float(g, *a, 0.0); Val::Bool(if *inclusive { x >= *min && x <= *max } else { x > *min && x < *max }) }
            Math { a, b, with, how, abs, negate } => {
                let (x, y) = (self.float(g, *a, 0.0), self.float(g, *b, *with));
                let v = match how { 0 => x + y, 1 => x - y, 2 => x * y, 3 => if y == 0.0 { 0.0 } else { x / y }, 4 => if y == 0.0 { 0.0 } else { x % y }, 5 => x.abs(), 6 => -x, 7 => x.floor(), 8 => x.ceil(), 9 => x.trunc(), 10 => x.fract(), _ => 1.0 - x.fract() };
                let v = if *abs { v.abs() } else { v };
                Val::Float(if *negate { -v } else { v })
            }
            Random(min, max) => {
                let v = match mem { Mem::Held(v) if on => v, _ => { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; Val::Float(min + (max - min) * (self.seed as f32 / u32::MAX as f32)) } };
                self.st[i].mem = Mem::Held(v.clone());
                v
            }
            Clamp(a, min, max) => Val::Float(self.float(g, *a, 0.0).max(*min).min(*max)),
            Remap(a, [a0, a1, b0, b1]) => { let x = self.float(g, *a, 0.0); let t = if a1 == a0 { 0.0 } else { ((x - a0) / (a1 - a0)).clamp(0.0, 1.0) }; Val::Float(b0 + (b1 - b0) * t) }
            Switch { when, yes, no, y, n } => Val::Float(if self.bool(g, *when, false) { self.float(g, *yes, *y) } else { self.float(g, *no, *n) }),
            Ease { a, time, how, start } => { let to = self.float(g, *a, 0.0); Val::Float(self.eased(i, mem, on, to, *time, *how, *start)) }
            Cases { when, values, other, time, how } => {
                let mut to = None;
                for (w, v) in when.iter().zip(values) { if self.bool(g, *w, false) && to.is_none() { to = Some(*v); } }
                Val::Float(self.eased(i, mem, on, to.unwrap_or(*other), *time, *how, None))
            }
            Spring { a, hertz, damping, start } => {
                let to = self.float(g, *a, 0.0);
                let (mut now, mut speed) = match mem { Mem::Spring { now, speed } if on => (now, speed), _ => (start.unwrap_or(to), 0.0) };
                // implicit, so it settles whatever the step
                let (w, dt) = (std::f32::consts::TAU * hertz.max(0.0), self.dt());
                speed = (speed - dt * w * w * (now - to)) / (1.0 + 2.0 * dt * damping * w + dt * dt * w * w);
                now += speed * dt;
                self.st[i].mem = Mem::Spring { now, speed };
                Val::Float(now)
            }
            Curve(a, points) => { let x = self.float(g, *a, 0.0); Val::Float(curve(points, x)) }
            Angle(a, how) => { let x = self.float(g, *a, 0.0); Val::Float(match how { 0 => ik::near(x), 1 => x.rem_euclid(360.0), 2 => ik::near(x + 180.0), _ => -ik::near(x + 180.0) }) }
            Is { a, ids, not } => { let v = self.id(g, *a); Val::Bool(ids.contains(&v) != *not) }
            IdToFloat { a, ids, values, other } => { let v = self.id(g, *a); Val::Float(ids.iter().position(|&x| x == v).and_then(|k| values.get(k)).copied().unwrap_or(*other)) }
            IdSwitch { when, yes, no, y, n } => { let (from, or) = if self.bool(g, *when, false) { (*yes, *y) } else { (*no, *n) }; Val::Id(if from >= 0 { self.id(g, from) } else { or }) }
            IdCases { when, values, other } => {
                let mut to = None;
                for (w, v) in when.iter().zip(values) { if self.bool(g, *w, false) && to.is_none() { to = Some(*v); } }
                Val::Id(to.unwrap_or(*other))
            }
            VectorInfo(a, how) => {
                let v = self.vector(g, *a).unwrap_or(self::Vector::ZERO);
                Val::Float(match how { 0 => v.x, 1 => v.y, 2 => v.z, 3 => v.length(), 4 => ik::angles(v).1, _ => ik::angles(v).0 })
            }
            VectorOf { base, x, y, z } => { let v = self.vector(g, *base).unwrap_or(self::Vector::ZERO); Val::Vector(self::Vector::new(self.float(g, *x, v.x), self.float(g, *y, v.y), self.float(g, *z, v.z))) }
            VectorNegate(a) => Val::Vector(-self.vector(g, *a).unwrap_or(self::Vector::ZERO)),
            TargetSet(a) => { let t = self.aim(g, *a); Val::Bool(t.at.is_some() || t.bone.is_some()) }
            TargetPoint(a, world) => { let t = self.aim(g, *a); Val::Vector(self.found(g, &t, *world, None).map_or(self::Vector::ZERO, |x| x.pos)) }
            TargetInfo { a, from, how, world } => {
                let (t, f) = (self.aim(g, *a), self.aim(g, *from));
                let of = self.found(g, &f, *world, None).unwrap_or(Xf::IDENTITY);
                let Some(x) = self.found(g, &t, *world, None).map(|x| of.to_local(&x)) else { return Val::Float(0.0) };
                let turn = || { let (p, y) = ik::angles(x.rot * self::Vector::X); let side = x.rot * self::Vector::Y; let (sp, cy) = (p.to_radians(), y.to_radians()); let flat = self::Vector::new(-cy.sin(), cy.cos(), 0.0); let up = self::Vector::new(sp.sin() * cy.cos(), sp.sin() * cy.sin(), sp.cos()); (side.dot(up).atan2(side.dot(flat)).to_degrees(), p, y) };
                Val::Float(match how { 0 => ik::angles(x.pos).1, 1 => ik::angles(x.pos).0, 2 => x.pos.length(), 3 => x.pos.x.hypot(x.pos.y), 4 => x.pos.z, 5 => turn().0, 6 => turn().1, _ => turn().2 })
            }
            TargetOffset { a, place, turn, by, bone_space, follow } => {
                let mut t = self.aim(g, *a);
                let place = self.vector(g, *by).unwrap_or(self::Vector::from_array(*place));
                t.offsets.push((place, Rotation::from_array(*turn).normalize(), *bone_space, *follow));
                Val::Target(t)
            }
            Mask(id) => match g.skeleton.as_ref().and_then(|s| s.masks.iter().find(|m| m.id == *id)) {
                Some(m) => Val::Mask(Arc::new(Weights { bones: m.bones.clone(), channels: m.channels.clone() })),
                None => Val::Mask(whole_mask(g, 1.0)),
            },
            MaskOf(w) => Val::Mask(whole_mask(g, *w)),
            MaskBlend { a, b, by } => { let (a, b, w) = (self.mask(g, *a), self.mask(g, *b), self.float(g, *by, 0.0).clamp(0.0, 1.0)); Val::Mask(mix_masks(&a.unwrap_or_else(|| whole_mask(g, 1.0)), &b.unwrap_or_else(|| whole_mask(g, 1.0)), w)) }
            MaskCases { by, ids, masks, other, time, live } => {
                let v = self.id(g, *by);
                let k = ids.iter().position(|&x| x == v).filter(|&k| k < masks.len()).unwrap_or(masks.len());
                let of: Vec<Idx> = masks.iter().copied().chain([*other]).collect();
                self.switched(g, i, mem, on, &of, k, *time, *live)
            }
            MaskSwitch { when, yes, no, time, live } => { let k = !self.bool(g, *when, false) as usize; self.switched(g, i, mem, on, &[*yes, *no], k, *time, *live) }
            Done { state, within, or, fully } => {
                let within = self.float(g, *or, *within);
                let Some(st) = self.state(*state) else { return Val::Bool(false) };
                Val::Bool((!fully || st.phase == Phase::In) && (st.loops > 0 || (1.0 - st.time) * st.duration <= within.max(0.0) + 1e-5))
            }
            Time { state, with, or, what, how } => {
                let with = self.float(g, *or, *with);
                let Some(st) = self.state(*state) else { return Val::Bool(false) };
                let x = match what { 0 => st.time, 1 => st.track.pos(st.time).fract(), 2 => st.time * st.duration, _ => st.inside };
                Val::Bool(match how { 0 => x < with, 1 => x <= with, 2 => x > with, _ => x >= with })
            }
            GraphEvents { state, rules, of } => {
                let heard = self.heard_from(*state, *rules);
                let mut each = of.iter().map(|&(id, kind)| heard.iter().any(|s| s.id == id && (kind >= 5 || s.kind as i64 == kind)));
                Val::Bool(if rules & 1 << 5 != 0 { each.all(|x| x) } else { each.any(|x| x) })
            }
            IdEvents { state, rules, ids } => {
                // clips' own ID events aren't here: only the graph's can be heard
                let heard = if rules & 1 << 7 != 0 { vec![] } else { self.heard_from(*state, *rules) };
                let mut each = ids.iter().map(|id| heard.iter().any(|s| s.id == *id));
                Val::Bool(if rules & 1 << 5 != 0 { each.all(|x| x) } else { each.any(|x| x) })
            }
            SyncAt { state, index, or_later } => { let Some(st) = self.state(*state) else { return Val::Bool(false) }; let k = event_at(st); Val::Bool(if *or_later { k as i64 >= *index } else { k as i64 == *index }) }
            SyncId(state) => Val::Id(self.state(*state).map_or(0, |st| st.track.ids[event_at(st)])),
            SyncTime(state, how) => { let Some(st) = self.state(*state) else { return Val::Float(0.0) }; let p = st.track.pos(st.time); Val::Float(match how { 0 => p, 1 => event_at(st) as f32, _ => p - event_at(st) as f32 }) }
            NoEvent(k, f, id, or) => match k { Kind::Bool => Val::Bool(false), Kind::Id => Val::Id(*id), _ => Val::Float(self.float(g, *or, *f)) },
            SlotFilled(n) => Val::Bool(g.graph.slots.iter().any(|(id, at)| *at == *n as usize && self.external.contains_key(id))),
            _ => Val::None,
        }
    }

    fn dt(&self) -> f32 { self.step.abs() }

    fn eased(&mut self, i: usize, mem: Mem, on: bool, to: f32, time: f32, how: i64, start: Option<f32>) -> f32 {
        let (mut from, mut last, mut at, mut now) = match mem { Mem::Ease { from, to, at, now } if on => (from, to, at, now), _ => { let s = start.unwrap_or(to); (s, to, 0.0, s) } };
        if to != last { from = now; last = to; at = 0.0; }
        at += self.dt();
        let t = if time <= 0.0 { 1.0 } else { (at / time).min(1.0) };
        now = if t >= 1.0 { to } else { from + (to - from) * ease(how, t) };
        self.st[i].mem = Mem::Ease { from, to: last, at, now };
        now
    }

    /// One of several masks, chosen as it begins (`live`: at any time, over `time`).
    #[allow(clippy::too_many_arguments)]
    fn switched(&mut self, g: &Loaded, i: usize, mem: Mem, on: bool, of: &[Idx], choice: usize, time: f32, live: bool) -> Val {
        let (mut from, mut to, mut at) = match mem { Mem::Masks { from, to, at } if on => (Some(from), to, at + self.dt()), _ => (None, choice, time) };
        if live && to != choice {
            from = match &self.st[i].val { Val::Mask(m) => Some(m.clone()), _ => None };
            (to, at) = (choice, self.dt());
        }
        let now = self.mask(g, of[to]).unwrap_or_else(|| whole_mask(g, 1.0));
        let from = from.unwrap_or_else(|| now.clone());
        let out = if at >= time { now } else { mix_masks(&from, &now, at / time) };
        self.st[i].mem = Mem::Masks { from, to, at };
        Val::Mask(out)
    }

    /// A state's node, if it played last update (or has in this one).
    fn state(&self, i: Idx) -> Option<&St> { self.st.get(usize::try_from(i).ok()?).filter(|s| s.played > 0 && s.played + 1 >= self.tick) }
    fn heard_from(&self, state: Idx, rules: u32) -> Vec<Said> {
        let all = &self.heard[..];
        let from = if rules & 1 != 0 && state >= 0 {
            match self.state(state) { Some(s) => { let (a, b) = if s.played == self.tick { s.before } else { s.said }; all.get(a..b).unwrap_or(&[]) } None => &[] }
        } else { all };
        from.iter().filter(|s| !s.quiet && (rules & 2 == 0 || !s.idle)).copied().collect()
    }

    /// Where a target is, in the model's space: a bone's by `pose` (the model's
    /// space; none: as the last update left it).
    fn found(&self, g: &Loaded, t: &Aim, world: bool, pose: Option<&[Xf]>) -> Option<Xf> {
        let (mut x, parent, world) = match (t.bone, t.at) {
            (Some(id), _) => {
                let s = g.skeleton.as_ref()?;
                let b = s.bone(id)?;
                let own; let m = match pose { Some(p) => p, None => { own = to_model(&s.parents, &self.pose.bones); &own } };
                (*m.get(b)?, usize::try_from(s.parents[b]).ok().and_then(|p| m.get(p)).copied(), false)
            }
            (None, Some(x)) => (x, None, world),
            _ => return None,
        };
        for (place, turn, bone_space, follow) in &t.offsets {
            x.pos += if *follow { x.rot * (x.scale * *place) } else if let (true, Some(p)) = (*bone_space, parent) { p.rot * *place } else { *place };
            x.rot = (x.rot * *turn).normalize();
        }
        Some(if world { let mut m = self.at.to_local(&x); m.scale = Vector::ONE; m } else { x })
    }

    // poses

    /// Node `i` begins: at its start, its choices made.
    fn start(&mut self, g: &Loaded, i: usize) {
        use Node::*;
        let tick = self.tick;
        {
            let st = &mut self.st[i];
            st.started = tick;
            (st.time, st.previous, st.duration, st.pos, st.loops, st.begun, st.inside, st.phase) = (0.0, 0.0, 0.0, f32::NAN, 0, true, 0.0, Phase::In);
            st.track = Default::default();
            st.kept = None;
        }
        match &g.graph.nodes[i] {
            Virtual(c) | Pass(c) => { self.start(g, *c as usize); self.as_child(i, *c as usize); }
            Clip { slot, .. } | TimedClip { slot, .. } => {
                if let Some(c) = &g.clips[*slot] { self.st[i].duration = c.duration; self.st[i].track = Arc::new(Track::of(&c.sync)); }
                self.st[i].valid = playable(g, *slot).is_some();
            }
            Select { of, how } => {
                let c = self.choose(g, of, how);
                self.st[i].part = Part::Choice(c);
                if let Some(c) = c.map(|c| self.option(of, how, c)) { self.start(g, c); self.as_child(i, c); }
            }
            Blend { .. } | Blend2 { .. } | SpeedBlend { .. } => {
                let of = self.mixed(g, i);
                for (c, _) in &of { if self.st[*c].started != tick { self.start(g, *c); } }
                let (track, duration) = self.together(&of);
                self.st[i].track = Arc::new(track);
                self.st[i].duration = duration;
            }
            Rate { child, how } => { let c = *child as usize; self.start(g, c); self.as_child(i, c); let k = self.rate(g, c, how); if k.abs() > 1e-6 { self.st[i].duration /= k.abs(); } }
            Layers { base, .. } => { self.start(g, *base as usize); self.as_child(i, *base as usize); self.st[i].part = Part::None; }
            State { child, .. } => if *child >= 0 { self.start(g, *child as usize); self.as_child(i, *child as usize); },
            Machine { states, first } => {
                let mut active = None;
                for (k, s) in states.iter().enumerate() { if active.is_none() && s.entry >= 0 && self.bool(g, s.entry, false) { active = Some(k); } }
                let active = active.unwrap_or(*first);
                self.st[i].part = Part::Machine(self::Machine { active, taken: None, last: None });
                self.start(g, states[active].node);
                self.as_child(i, states[active].node);
            }
            Graph { fallback, .. } => {
                let of = self.played_graph(g, i);
                self.st[i].part = match of { Some(l) => Part::Graph(Box::new(Instance::new(l))), None => Part::None };
                if matches!(self.st[i].part, Part::None) && *fallback >= 0 { self.start(g, *fallback as usize); self.as_child(i, *fallback as usize); }
            }
            TwoBone { child, .. } | Feet { child, .. } | LookAt { child, .. } | Drive { child, .. } => { self.start(g, *child as usize); self.as_child(i, *child as usize); self.st[i].part = Part::None; }
            _ => {}
        }
    }

    /// Node `i`, just begun, is at a time (0 to 1) of it.
    fn seek(&mut self, g: &Loaded, i: usize, time: f32) {
        use Node::*;
        let time = time.clamp(0.0, 1.0);
        (self.st[i].time, self.st[i].previous, self.st[i].pos) = (time, time, f32::NAN);
        // what it doesn't start from isn't passed
        if time > 0.0 { self.st[i].begun = false; }
        let child = match &g.graph.nodes[i] {
            Virtual(c) | Pass(c) | Rate { child: c, .. } | Layers { base: c, .. } | State { child: c, .. } | TwoBone { child: c, .. } | Feet { child: c, .. } | LookAt { child: c, .. } | Drive { child: c, .. } => *c,
            Select { of, how } => match self.st[i].part { Part::Choice(Some(c)) => self.option(of, how, c) as Idx, _ => -1 },
            Machine { states, .. } => match &self.st[i].part { Part::Machine(m) => states[m.active].node as Idx, _ => -1 },
            Blend { .. } | Blend2 { .. } | SpeedBlend { .. } => {
                let pos = self.st[i].track.pos(time);
                for (c, _) in self.mixed(g, i) { let t = self.st[c].track.time(pos, time >= 1.0); self.seek(g, c, t); }
                -1
            }
            _ => -1,
        };
        if child >= 0 { self.seek(g, child as usize, time); }
    }

    /// Node `i`'s time is its child's.
    fn as_child(&mut self, i: usize, c: usize) {
        let c = &self.st[c];
        let (time, previous, duration, loops, track, valid) = (c.time, c.previous, c.duration, c.loops, c.track.clone(), c.valid);
        let st = &mut self.st[i];
        (st.time, st.previous, st.duration, st.loops, st.track, st.valid) = (time, previous, duration, loops, track, valid);
    }

    fn option(&self, of: &[Idx], how: &Choice, c: usize) -> usize { match how { Choice::Named { fallback, .. } if c >= of.len() => *fallback as usize, _ => of[c] as usize } }
    fn choose(&mut self, g: &Loaded, of: &[Idx], how: &Choice) -> Option<usize> {
        if of.is_empty() { return None; }
        Some(match how {
            Choice::First(when) => { let mut c = None; for (k, w) in when.iter().enumerate() { if self.bool(g, *w, false) && c.is_none() { c = Some(k); } } c.unwrap_or(0) }
            Choice::Number { by, weights } => {
                let x = self.float(g, *by, 0.0);
                match weights {
                    // a share of all the weights: the number's part of one
                    Some(w) => {
                        let all: i32 = w.iter().sum();
                        if all <= 0 { return Some(0); }
                        let mut at = if (0.0..=1.0).contains(&x) { x } else { x.rem_euclid(1.0) } * all as f32;
                        w.iter().position(|&w| { at -= w as f32; w > 0 && at < 0.0 }).unwrap_or(w.iter().rposition(|&w| w > 0).unwrap_or(0))
                    }
                    None => (x as i64).rem_euclid(of.len() as i64) as usize,
                }
            }
            Choice::Named { by, ids, fallback } => { let v = self.id(g, *by); ids.iter().position(|&x| x == v).unwrap_or(if *fallback >= 0 { of.len() } else { 0 }) }
            Choice::Nearest { to, place, turn, world } => {
                let t = self.aim(g, *to);
                let Some(x) = self.found(g, &t, *world, None) else { return Some(0) };
                let score = |i: Idx| match &g.graph.nodes[i as usize] {
                    Node::Clip { slot, .. } => g.clips[*slot].as_ref().map_or(f32::MAX, |c| { let e = c.root_at(1.0); (e.pos - x.pos).length() * place + e.rot.angle_between(x.rot).to_degrees() * turn }),
                    _ => f32::MAX,
                };
                (0..of.len()).min_by(|&a, &b| score(of[a]).total_cmp(&score(of[b]))).unwrap_or(0)
            }
        })
    }

    /// What a blend plays now, and how much of each.
    fn mixed(&mut self, g: &Loaded, i: usize) -> Vec<(usize, f32)> {
        let (of, at, what): (Vec<(usize, f32)>, [f32; 2], &Vec<Idx>) = match &g.graph.nodes[i] {
            Node::Blend { by, of, ranges, .. } => {
                let x = self.float(g, *by, 0.0);
                // in order: the first it isn't past
                let r = ranges.iter().find(|r| x <= r.3).or(ranges.last());
                (match r { Some(r) => { let w = if r.3 > r.2 { ((x - r.2) / (r.3 - r.2)).clamp(0.0, 1.0) } else { 1.0 }; vec![(r.0, 1.0 - w), (r.1, w)] } None => vec![(0, 1.0)] }, [x, 0.0], of)
            }
            Node::Blend2 { x, y, of, at, triangles, hull, .. } => { let p = [self.float(g, *x, 0.0), self.float(g, *y, 0.0)]; (place(at, triangles, hull, p), p, of) }
            Node::SpeedBlend { by, of } => {
                let x = self.float(g, *by, 0.0);
                let mut speeds: Vec<(f32, usize)> = of.iter().enumerate().map(|(k, &c)| (self.clip_of(g, c as usize).map_or(0.0, |c| c.speed()), k)).collect();
                speeds.sort_by(|a, b| a.0.total_cmp(&b.0));
                let k = speeds.iter().position(|s| x <= s.0).unwrap_or(speeds.len() - 1);
                (if k == 0 || x >= speeds[k].0 { vec![(speeds[k].1, 1.0)] } else { let (a, b) = (speeds[k - 1], speeds[k]); let w = (x - a.0) / (b.0 - a.0).max(1e-6); vec![(a.1, 1.0 - w), (b.1, w)] }, [x, 0.0], of)
            }
            _ => return vec![],
        };
        let mut out: Vec<(usize, f32)> = Vec::new();
        for &(k, w) in &of { if w > 1e-4 { let n = what[k] as usize; match out.iter_mut().find(|o| o.0 == n) { Some(o) => o.1 += w, None => out.push((n, w)) } } }
        let (a, b) = (of[0], of.get(1).copied().unwrap_or(of[0]));
        self.st[i].part = Part::Mix { of: (what[a.0] as usize, what[b.0] as usize), weight: if of.len() > 1 { b.1 } else { 0.0 }, at };
        out
    }
    /// Several nodes in step: their track, and how long it takes.
    fn together(&self, of: &[(usize, f32)]) -> (Track, f32) {
        let mut all: Option<(Track, f32, f32)> = None;
        for &(c, w) in of {
            let st = &self.st[c];
            all = Some(match all { None => ((*st.track).clone(), st.duration, w), Some((t, d, sum)) => { let k = w / (sum + w); let (t, d) = in_step(&t, d, &st.track, st.duration, k); (t, d, sum + w) } });
        }
        all.map_or((Track::default(), 0.0), |(t, d, _)| (t, d))
    }

    fn clip_of(&self, g: &Loaded, i: usize) -> Option<Arc<Clip>> {
        match &g.graph.nodes[i] { Node::Clip { slot, .. } => g.clips[*slot].clone(), Node::Select { of, how } => match self.st[i].part { Part::Choice(Some(c)) => self.clip_of(g, self.option(of, how, c)), _ => self.clip_of(g, of[0] as usize) }, _ => None }
    }
    fn rate(&mut self, g: &Loaded, child: usize, how: &Rate) -> f32 {
        match how {
            Rate::Times(a) => self.float(g, *a, 1.0),
            Rate::Lasts(a, or) => { let want = self.float(g, *a, *or); if want > 0.0 { self.st[child].duration / want } else { 1.0 } }
            Rate::Moves(a, or) => { let want = self.float(g, *a, *or); match self.clip_of(g, child).map(|c| c.speed()) { Some(s) if s > 1e-3 && want > 0.0 => want / s, _ => 1.0 } }
        }
    }
    /// The graph a node plays within this: its own, or the one put in its slot.
    fn played_graph(&self, g: &Loaded, i: usize) -> Option<Arc<Loaded>> {
        let Node::Graph { index, .. } = &g.graph.nodes[i] else { return None };
        if let Some((id, _)) = g.graph.slots.iter().find(|s| s.1 == i) { return self.external.get(id).cloned(); }
        g.graphs.get(usize::try_from(*index).ok()?)?.clone()
    }

    fn play(&mut self, g: &Loaded, i: usize, dt: f32, drive: Drive) -> Out {
        if self.st[i].played == self.tick { if let Some(o) = &self.st[i].kept { return o.clone(); } }
        if self.st[i].started != self.tick && self.st[i].played + 1 != self.tick {
            self.start(g, i);
            if let Some((a, _)) = drive { let t = self.st[i].track.time(a, false); self.seek(g, i, t); }
        }
        let outer = std::mem::replace(&mut self.step, dt);
        let out = self.play_as(g, i, dt, drive);
        self.step = outer;
        self.st[i].played = self.tick;
        self.st[i].kept = g.shared[i].then(|| out.clone());
        out
    }

    fn play_as(&mut self, g: &Loaded, i: usize, dt: f32, drive: Drive) -> Out {
        use Node::*;
        let none = || Out { pose: None, root: Xf::IDENTITY, layer: None };
        match &g.graph.nodes[i] {
            Virtual(c) | Pass(c) => { let o = self.play(g, *c as usize, dt, drive); self.as_child(i, *c as usize); o }
            Reference | External => Out { pose: Some(reference(g)), ..none() },
            Zero => { let r = reference(g); Out { pose: Some(super::res::Pose { bones: vec![Xf::IDENTITY; r.bones.len()], channels: vec![0.0; r.channels.len()], additive: false }), ..none() } }
            Clip { slot, reverse, reset, offset, root, looped, speed, says } => {
                let (back, again) = (self.bool(g, *reverse, false), self.bool(g, *reset, false));
                let Some(c) = playable(g, *slot) else { return Out { pose: Some(reference(g)), ..none() } };
                let st = &mut self.st[i];
                if again { st.time = 0.0; st.begun = true; }
                let begun = std::mem::take(&mut st.begun);
                let (from, to, wrapped);
                match drive {
                    None => {
                        from = st.time;
                        let t = if c.duration > 0.0 { from + dt * speed / c.duration } else { from };
                        (to, wrapped) = if *looped && !(0.0..=1.0).contains(&t) { (t.rem_euclid(1.0), true) } else { (t.clamp(0.0, 1.0), false) };
                    }
                    Some((a, b)) => {
                        let (a, b) = (a + *offset as f32, b + *offset as f32);
                        // one that has ended and doesn't loop stays there
                        let ended = !looped && b > a && st.time >= 1.0;
                        from = if ended { 1.0 } else { st.track.time(a, false) };
                        let t = if ended { 1.0 } else { st.track.time(b, b > a) };
                        let around = (b > a && t < from - 1e-5) || (b < a && t > from + 1e-5);
                        (to, wrapped) = if around && !looped { (if b > a { 1.0 } else { 0.0 }, false) } else { (t, around) };
                    }
                }
                let forward = match drive { Some((a, b)) => b >= a, None => dt * speed >= 0.0 };
                (st.previous, st.time, st.duration, st.valid) = (from, to, if *speed != 0.0 { c.duration / speed.abs() } else { c.duration }, true);
                if wrapped { st.loops += 1; }
                let of = |t: f32| if back { 1.0 - t } else { t };
                // its two stretches, if it went around
                let end = if forward { 1.0 } else { 0.0 };
                let parts: &[(f32, f32)] = if wrapped { &[(from, end), (1.0 - end, to)] } else { &[(from, to)] };
                let mut moved = Xf::IDENTITY;
                if *root { for &(a, b) in parts { moved = moved.to_world(&c.moved(of(a), of(b))); } }
                for (k, e) in c.events.iter().enumerate() {
                    let at = of(e.start);
                    let hit = parts.iter().enumerate().any(|(n, &(a, b))| {
                        if forward { (at > a && at <= b) || (at == a && (n > 0 || begun)) } else { (at < a && at >= b) || (at == a && (n > 0 || begun)) }
                    });
                    if hit { self.pass(&c, k); }
                }
                self.say(says, Saying::Generic);
                Out { pose: Some(c.sample(of(to))), root: moved, layer: None }
            }
            TimedClip { slot, reverse, time, root, says } => {
                let (back, t) = (self.bool(g, *reverse, false), self.float(g, *time, 0.0).clamp(0.0, 1.0));
                let Some(c) = playable(g, *slot) else { return Out { pose: Some(reference(g)), ..none() } };
                let st = &mut self.st[i];
                let from = if std::mem::take(&mut st.begun) { t } else { st.time };
                (st.previous, st.time, st.duration, st.valid) = (from, t, c.duration, true);
                let of = |t: f32| if back { 1.0 - t } else { t };
                for (k, e) in c.events.iter().enumerate() { let at = of(e.start); if (at > from && at <= t) || (at < from && at >= t) { self.pass(&c, k); } }
                self.say(says, Saying::Generic);
                Out { pose: Some(c.sample(of(t))), root: if *root { c.moved(of(from), of(t)) } else { Xf::IDENTITY }, layer: None }
            }
            Pose { slot, time, range, frames, fixed } => {
                let x = if *time >= 0 {
                    let x = self.float(g, *time, 0.0);
                    if range.1 != range.0 { ((x - range.0) / (range.1 - range.0)).clamp(0.0, 1.0) * if *frames { range.1 - range.0 } else { 1.0 } + if *frames { range.0 } else { 0.0 } } else { x }
                } else { *fixed };
                let Some(c) = playable(g, *slot) else { return Out { pose: Some(reference(g)), ..none() } };
                let t = if *frames { if c.frames > 1 { x / (c.frames - 1) as f32 } else { 0.0 } } else { x }.clamp(0.0, 1.0);
                (self.st[i].time, self.st[i].previous, self.st[i].valid) = (t, t, true);
                Out { pose: Some(c.sample(t)), ..none() }
            }
            Select { of, how } => match self.st[i].part { Part::Choice(Some(c)) => { let c = self.option(of, how, c); let o = self.play(g, c, dt, drive); self.as_child(i, c); o } _ => Out { pose: Some(reference(g)), ..none() } },
            Blend { looped, .. } | Blend2 { looped, .. } => self.play_mixed(g, i, dt, drive, *looped),
            SpeedBlend { .. } => self.play_mixed(g, i, dt, drive, true),
            Rate { child, how } => {
                let c = *child as usize;
                let k = self.rate(g, c, how);
                let o = self.play(g, c, dt * k, drive);
                self.as_child(i, c);
                if k.abs() > 1e-6 { self.st[i].duration /= k.abs(); }
                o
            }
            State { child, off, weight, mask, root, enter, stay, leave, elapsed, left, actual } => {
                let first = self.said.len();
                let phase = std::mem::replace(&mut self.phase, Phase::In);
                let o = if *child >= 0 && !off { let o = self.play(g, *child as usize, dt, drive); self.as_child(i, *child as usize); o } else { none() };
                // a layer's, whether or not there's a pose for it
                let w = if *off { 0.0 } else { self.float(g, *weight, 1.0).clamp(0.0, 1.0) };
                let layer = Some(AsLayer { weight: w, root: if *off { 0.0 } else { self.float(g, *root, w).clamp(0.0, 1.0) }, mask: self.mask(g, *mask) });
                let st = &mut self.st[i];
                st.inside += dt.abs();
                st.phase = phase;
                let (at, rest) = (if *actual { st.inside } else { st.time * st.duration }, (1.0 - st.time) * st.duration);
                match phase { Phase::Entering => self.say(enter, Saying::Entry), Phase::In => self.say(stay, Saying::FullyIn), Phase::Leaving => self.say(leave, Saying::Exit) }
                for (of, x) in [(elapsed, at), (left, rest)] { for t in of { if if t.at_least { x >= t.time } else { x <= t.time } { self.say(&[t.id], Saying::Timed); } } }
                let last = self.said.len();
                let st = &mut self.st[i];
                st.before = std::mem::replace(&mut st.said, (first, last));
                Out { layer, ..o }
            }
            Machine { states, .. } => self.play_machine(g, i, states, dt, drive),
            Transition { .. } => none(),
            Graph { fallback, .. } => {
                let now = self.played_graph(g, i);
                // another put in its slot, or taken out: that one from its start
                let same = match (&self.st[i].part, &now) { (Part::Graph(a), Some(b)) => Arc::ptr_eq(&a.g, b), (Part::Graph(_), None) => false, (_, b) => b.is_none() };
                if !same { self.start(g, i); }
                let mut part = std::mem::replace(&mut self.st[i].part, Part::None);
                let out = if let Part::Graph(child) = &mut part {
                    // what they have in common, it has from this
                    for k in 0..child.params.len() { if let Some(p) = self.parameter(child.g.graph.parameters[k].0) { if std::mem::discriminant(&child.params[k]) == std::mem::discriminant(&self.params[p]) { child.params[k] = self.params[p].clone(); child.pulsed[k] = self.pulsed[p]; } } }
                    let l = child.g.clone();
                    let o = child.update(&l, dt, drive, self.at);
                    let (idle, r) = (self.idle > 0, &child.st[l.graph.root]);
                    self.said.extend(child.said.iter().map(|s| Said { idle: s.idle || idle, ..*s }));
                    for p in &child.passed { if !self.passed.iter().any(|q| Arc::ptr_eq(&q.clip, &p.clip) && q.event == p.event) { self.passed.push(p.clone()); } }
                    let st = &mut self.st[i];
                    (st.time, st.previous, st.duration, st.loops, st.track, st.valid) = (r.time, r.previous, r.duration, r.loops, r.track.clone(), r.valid);
                    child.pose = child.whole(&l, o.pose);
                    // a skeleton of its own: its bones by name
                    let pose = match (&g.skeleton, &l.skeleton) { (Some(a), Some(b)) if a.bones != b.bones => { let mut p = reference(g); for (k, id) in a.ids.iter().enumerate() { if let Some(j) = b.bone(*id) { p.bones[k] = child.pose.bones[j]; } } p } _ => child.pose.clone() };
                    Out { pose: Some(pose), root: o.root, layer: o.layer }
                } else if *fallback >= 0 { let o = self.play(g, *fallback as usize, dt, drive); self.as_child(i, *fallback as usize); o } else { Out { pose: Some(reference(g)), ..none() } };
                self.st[i].part = part;
                out
            }
            Layers { base, layers, base_root } => self.play_layers(g, i, *base as usize, layers, *base_root, dt, drive),
            TwoBone { child, target, enable, weight, bone, blend: time, world, chain, pole, swivel, as_pose } => {
                let mut o = self.play(g, *child as usize, dt, drive);
                self.as_child(i, *child as usize);
                if *chain != 0.0 { crate::trace::note("animation: Two Bone IK doesn't turn its chain with the target"); }
                let amount = self.fade(g, i, *enable, *time) * self.float(g, *weight, 1.0).clamp(0.0, 1.0);
                let (t, p) = (self.aim(g, *target), self.aim(g, *pole));
                self.reach(g, &mut o, *bone, &t, &p, *world, *swivel, amount, *as_pose);
                o
            }
            Feet { child, bones, targets, poles, enable, blend: time, world, swivel, as_pose } => {
                let mut o = self.play(g, *child as usize, dt, drive);
                self.as_child(i, *child as usize);
                let amount = self.fade(g, i, *enable, *time);
                for k in 0..2 { let (t, p) = (self.aim(g, targets[k]), self.aim(g, poles[k])); self.reach(g, &mut o, bones[k], &t, &p, *world, *swivel, amount, *as_pose); }
                o
            }
            LookAt { child, pitch, yaw, target, place, world, weight, bone, turn, bones, limits } => {
                let mut o = self.play(g, *child as usize, dt, drive);
                self.as_child(i, *child as usize);
                let amount = self.float(g, *weight, 1.0).clamp(0.0, 1.0);
                self.st[i].part = Part::Weight(amount);
                let (Some(s), Some(p)) = (&g.skeleton, &mut o.pose) else { return o };
                let Some(from) = s.bone(*bone).filter(|_| amount > 0.0 && !p.additive) else { return o };
                let model = to_model(&s.parents, &p.bones);
                let want = if *target >= 0 { let t = self.aim(g, *target); self.found(g, &t, *world, Some(&model)).map(|x| x.pos - model[from].pos) }
                    else if *place >= 0 { self.vector(g, *place).map(|v| if *world { self.at.to_local(&Xf { pos: v, ..Xf::IDENTITY }).pos } else { v } - model[from].pos) }
                    else { Some(ik::way(self.float(g, *pitch, 0.0), self.float(g, *yaw, 0.0))) };
                let Some(want) = want.filter(|w| w.length() > 1e-4) else { return o };
                let bones: Vec<(usize, f32)> = bones.iter().filter_map(|(b, w)| Some((s.bone(*b)?, *w))).collect();
                ik::look(s, &mut p.bones, &bones, model[from].rot * Rotation::from_array(*turn) * self::Vector::X, want.normalize(), *limits, amount);
                o
            }
            Drive { child, velocity, facing, flags, limit, turn_limit, or, or_turn } => {
                let mut o = self.play(g, *child as usize, dt, drive);
                self.as_child(i, *child as usize);
                let (v, f) = (self.vector(g, *velocity), self.vector(g, *facing));
                let (limit, turn_limit) = (self.float(g, *or, *limit), self.float(g, *or_turn, *turn_limit));
                if let Some(mut v) = v {
                    if limit >= 0.0 { v = v.clamp_length_max(limit); }
                    let d = v * dt;
                    if flags & 1 != 0 { o.root.pos.x = d.x; }
                    if flags & 2 != 0 { o.root.pos.y = d.y; }
                    if flags & 4 != 0 { o.root.pos.z = d.z; }
                }
                if let Some(mut f) = f {
                    if flags & 8 == 0 { f.z = 0.0; }
                    if f.length() > 1e-4 {
                        let (p, y) = ik::angles(f);
                        let mut q = Rotation::from_rotation_z(y.to_radians()) * Rotation::from_rotation_y(p.to_radians());
                        let a = q.angle_between(Rotation::IDENTITY);
                        if turn_limit >= 0.0 && a > 1e-5 { q = Rotation::IDENTITY.slerp(q, (turn_limit.to_radians() * dt.abs() / a).min(1.0)); }
                        o.root.rot = q;
                    }
                }
                o
            }
            _ => none(),
        }
    }

    fn pass(&mut self, c: &Arc<Clip>, event: usize) {
        // the same clip twice in a blend says it once
        if !self.passed.iter().any(|p| Arc::ptr_eq(&p.clip, c) && p.event == event) { self.passed.push(Passed { clip: c.clone(), event, weight: 1.0, quiet: false }); }
    }
    fn say(&mut self, ids: &[u32], kind: Saying) {
        let idle = self.idle > 0;
        self.said.extend(ids.iter().filter(|&&id| id != 0).map(|&id| Said { id, kind, weight: 1.0, idle, quiet: false }));
    }
    fn faint(&mut self, said: usize, passed: usize, w: f32) {
        self.said[said..].iter_mut().for_each(|s| s.weight *= w);
        if let Some(p) = self.passed.get_mut(passed..) { p.iter_mut().for_each(|s| s.weight *= w); }
    }

    /// How much of its work a node that's turned on and off does, over `time`.
    fn fade(&mut self, g: &Loaded, i: usize, enable: Idx, time: f32) -> f32 {
        let on = self.bool(g, enable, true) as u8 as f32;
        let was = match self.st[i].part { Part::Weight(w) if self.st[i].started != self.tick => w, _ => on };
        let step = if time > 0.0 { self.dt() / time } else { 1.0 };
        let now = was + (on - was).clamp(-step, step);
        self.st[i].part = Part::Weight(now);
        ease(3, now)
    }

    #[allow(clippy::too_many_arguments)]
    fn reach(&self, g: &Loaded, o: &mut Out, bone: u32, t: &Aim, pole: &Aim, world: bool, swivel: f32, amount: f32, as_pose: bool) {
        let (Some(s), Some(p)) = (&g.skeleton, &mut o.pose) else { return };
        let Some(bone) = s.bone(bone).filter(|_| amount > 0.0 && !p.additive) else { return };
        let model = to_model(&s.parents, &p.bones);
        let Some(t) = self.found(g, t, world, Some(&model)) else { return };
        let pole = self.found(g, pole, world, Some(&model)).map(|x| x.pos);
        if as_pose && amount < 1.0 {
            let mut whole = p.bones.clone();
            ik::two_bone(s, &mut whole, bone, &t, pole, swivel, 1.0);
            for (a, b) in p.bones.iter_mut().zip(&whole) { *a = mix(a, b, amount); }
        } else { ik::two_bone(s, &mut p.bones, bone, &t, pole, swivel, amount) }
    }

    fn play_mixed(&mut self, g: &Loaded, i: usize, dt: f32, drive: Drive, looped: bool) -> Out {
        let of = self.mixed(g, i);
        // one that wasn't playing comes in where the others are
        let was = if self.st[i].pos.is_nan() { self.st[i].track.pos(self.st[i].time) } else { self.st[i].pos };
        for &(c, _) in &of {
            if self.st[c].started != self.tick && self.st[c].played + 1 != self.tick { self.start(g, c); let t = self.st[c].track.time(was, false); self.seek(g, c, t); }
        }
        let (track, duration) = self.together(&of);
        let n = track.count() as f32;
        let (a, b) = match drive {
            Some(d) => d,
            None => {
                let a = if was > n { was.rem_euclid(n) } else { was };
                let mut b = if duration > 0.0 && !(!looped && a >= n) { track.on(if a >= n { 0.0 } else { a }, dt / duration) } else { a };
                if !looped { b = b.clamp(0.0, n); }
                (if a >= n && b != a { 0.0 } else { a }, b)
            }
        };
        let (mut pose, mut root, mut sum) = (None, Xf::IDENTITY, 0.0);
        for &(c, w) in &of {
            let (s, p) = (self.said.len(), self.passed.len());
            let o = self.play(g, c, dt, Some((a, b)));
            self.faint(s, p, w);
            sum += w;
            let k = if sum > 0.0 { w / sum } else { 1.0 };
            root = if pose.is_none() { o.root } else { mix(&root, &o.root, k) };
            pose = match (pose, o.pose) { (None, p) => p, (Some(p), Some(q)) => Some(blend(p, &q, k, None)), (p, None) => p };
        }
        let st = &mut self.st[i];
        st.previous = track.time(a, false);
        st.time = track.time(b, b > a);
        if b >= n && looped && b > a || b < 0.0 { st.loops += 1; }
        st.pos = if b > n || b < 0.0 { b.rem_euclid(n) } else { b };
        (st.track, st.duration, st.valid) = (Arc::new(track), duration, true);
        Out { pose, root, layer: None }
    }

    #[allow(clippy::too_many_arguments)]
    fn play_layers(&mut self, g: &Loaded, i: usize, base: usize, layers: &[Layer], base_root: bool, dt: f32, drive: Drive) -> Out {
        let mut o = self.play(g, base, dt, drive);
        self.as_child(i, base);
        let st = &self.st[base];
        let step = drive.unwrap_or_else(|| { let a = st.track.pos(st.previous); let mut b = st.track.pos(st.time); let n = st.track.count() as f32; if dt >= 0.0 && b < a { b += n } else if dt < 0.0 && b > a { b -= n } (a, b) });
        let mut weights = Vec::with_capacity(layers.len());
        for l in layers {
            let (s, p) = (self.said.len(), self.passed.len());
            let mut w = self.float(g, l.weight, 1.0).clamp(0.0, 1.0);
            // nothing of it to be seen: it isn't played (a machine is, to know when there is)
            if w <= 0.0 && !l.machine { weights.push(0.0); continue; }
            let c = self.play(g, l.input as usize, dt, l.synced.then_some(step));
            let mut mask = self.mask(g, l.mask);
            let mut r = self.float(g, l.root, w).clamp(0.0, 1.0);
            if let (true, Some(a)) = (l.machine, &c.layer) {
                (w, r) = (w * a.weight, a.root);
                mask = match (mask, &a.mask) { (Some(m), Some(n)) => Some(Arc::new(Weights { bones: m.bones.iter().zip(&n.bones).map(|(a, b)| a * b).collect(), channels: m.channels.iter().zip(&n.channels).map(|(a, b)| a * b).collect() })), (m, n) => m.or(n.clone()) };
            }
            weights.push(w);
            self.faint(s, p, w);
            if l.quiet || w <= 0.0 { self.said[s..].iter_mut().for_each(|s| s.quiet = true); self.passed[p..].iter_mut().for_each(|s| s.quiet = true); }
            if w <= 0.0 { continue; }
            if !base_root { o.root = if l.op == Op::Additive { o.root.to_world(&mix(&Xf::IDENTITY, &c.root, r)) } else { mix(&o.root, &c.root, r) }; }
            let Some(over_it) = c.pose else { continue };
            let under = self.whole(g, o.pose.take());
            let m = mask.as_deref();
            o.pose = Some(match (l.op, &g.skeleton) {
                (Op::Additive, _) if !over_it.additive => { let d = apart(&reference(g), &over_it); let mut u = under; add(&mut u, &d, w, m); u }
                (Op::ModelSpace, Some(s)) if !over_it.additive => over(s, &under, &over_it, w, m, true),
                (Op::ModelRotation, Some(s)) if !over_it.additive => over(s, &under, &over_it, w, m, false),
                _ => blend(under, &over_it, w, m),
            });
        }
        self.st[i].part = Part::Layers(weights);
        o
    }

    fn play_machine(&mut self, g: &Loaded, i: usize, states: &[StateOf], dt: f32, drive: Drive) -> Out {
        let Part::Machine(mut m) = std::mem::replace(&mut self.st[i].part, Part::None) else { return Out { pose: None, root: Xf::IDENTITY, layer: None } };
        let phase = self.phase;
        if m.taken.as_ref().is_some_and(|t| t.progress >= 1.0) { m.taken = None; m.last = None; }
        // begun this very update, it hasn't been anywhere to leave; what's being left goes nowhere else
        if self.idle == 0 && self.st[i].started != self.tick {
            let mut route = None;
            for r in &states[m.active].routes {
                let used = r.to == m.active || m.taken.as_ref().is_some_and(|t| t.uses(r.to));
                if used && (!r.forced || r.to == m.active) { continue; }
                if self.bool(g, r.when, false) { route = Some((r, used)); break; }
            }
            if let Some((r, used)) = route { self.take(g, &mut m, states, r, used); }
        }
        let mut out = match &mut m.taken {
            None => { self.phase = Phase::In; self.play(g, states[m.active].node, dt, drive) }
            Some(t) => self.play_taken(g, states, t, dt, drive),
        };
        self.phase = phase;
        self.as_child(i, states[m.active].node);
        m.last = if m.taken.is_some() { out.pose.clone() } else { None };
        // not a layer, with nothing playing: as it stands
        if out.pose.is_none() && out.layer.as_ref().is_none_or(|l| l.weight > 0.0) { out.pose = Some(reference(g)); }
        self.st[i].part = Part::Machine(m);
        out
    }

    /// Onto a route: its transition begun, its state at the time it says.
    fn take(&mut self, g: &Loaded, m: &mut Machine, states: &[StateOf], r: &Route, used: bool) {
        let Node::Transition { time, or, offset, or_offset, options, sync, .. } = &g.graph.nodes[r.node] else { return };
        let (from, to) = (states[m.active].node, states[r.to].node);
        let bit = |k: u32| options & 1 << k != 0;
        let mut time = self.float(g, *or, *time).max(0.0);
        let offset = self.float(g, *or_offset, *offset);
        let wanted = self.id(g, *sync);
        let src = &self.st[from];
        let (track, at, seconds, left) = (src.track.clone(), src.track.pos(src.time), src.time * src.duration, (1.0 - src.time) * src.duration);
        if bit(0) && src.duration > 0.0 { time = time.min(left); }
        // its state may be the one being left: that goes on as it last was
        let source = match (used, m.taken.take(), m.last.take()) { (true, _, Some(p)) => From::Still(p), (false, Some(t), _) => From::Taken(t), _ => From::State(m.active) };
        self.start(g, to);
        let dst = &self.st[to];
        let (n, duration) = (dst.track.count() as f32, dst.duration);
        let whole = (at.floor()).min(track.count() as f32 - 1.0);
        let seek = if bit(2) && bit(7) { if duration > 0.0 { (seconds / duration).rem_euclid(1.0) } else { 0.0 } } else {
            let k = if !bit(2) { 0.0 } else if bit(4) {
                let id = if wanted != 0 { wanted } else { track.ids[whole as usize] };
                dst.track.find(id, bit(6).then_some(at)).unwrap_or(0) as f32
            } else if bit(3) { whole.rem_euclid(n) } else { 0.0 };
            let part = if bit(2) && bit(5) { (at - whole).clamp(0.0, 1.0) } else { 0.0 };
            dst.track.time(k + part + if bit(8) { 0.0 } else { offset }, false)
        };
        let seek = if bit(8) && duration > 0.0 { (seek + offset / duration).rem_euclid(1.0) } else { seek };
        let synced = bit(1) && !matches!(source, From::Still(_));
        if seek > 0.0 && !synced { self.seek(g, to, seek); }
        m.taken = Some(Box::new(Taken { node: r.node, to: r.to, from: source, progress: 0.0, time, synced, pos: at }));
        m.active = r.to;
    }

    fn play_taken(&mut self, g: &Loaded, states: &[StateOf], t: &mut Taken, dt: f32, drive: Drive) -> Out {
        let Node::Transition { offset, how, root, options, mask, mask_in, .. } = &g.graph.nodes[t.node] else { return Out { pose: None, root: Xf::IDENTITY, layer: None } };
        let to = states[t.to].node;
        t.progress = if t.time > 0.0 { (t.progress + dt.abs() / t.time).min(1.0) } else { 1.0 };
        if t.progress > 1.0 - 1e-4 { t.progress = 1.0; }
        let mut steps = (drive, drive);
        let source = match &t.from { From::State(s) => Some(states[*s].node), From::Taken(f) => Some(states[f.to].node), From::Still(_) => None };
        if let (true, None, Some(s)) = (t.synced, drive, source) {
            let step = |me: &Self, p: f32| { let (track, d) = in_step(&me.st[s].track, me.st[s].duration, &me.st[to].track, me.st[to].duration, ease(*how, p)); let b = if d > 0.0 { track.on(t.pos, dt / d) } else { t.pos }; (track, b) };
            let (track, mut b) = step(self, t.progress);
            // kept to its source's time, it's over before that is: not a frame of its start again
            if options & 1 != 0 && dt > 0.0 && t.progress < 1.0 && self.st[s].duration > 0.0 {
                let end = self.st[s].track.count() as f32;
                let round = |p: f32| track.time(p, false);
                if (t.pos / end).floor() != ((b - 1e-5) / end).floor() || round(b) < round(t.pos) { t.progress = 1.0; b = step(self, 1.0).1; }
            }
            steps = (Some((t.pos, b)), Some((t.pos + offset, b + offset)));
            t.pos = b;
        }
        let w = ease(*how, t.progress);
        let (s0, p0) = (self.said.len(), self.passed.len());
        let from = if t.progress >= 1.0 { None } else {
            self.idle += 1;
            self.phase = Phase::Leaving;
            let o = match &mut t.from {
                From::State(s) => self.play(g, states[*s].node, dt, steps.0),
                From::Taken(f) => self.play_taken(g, states, f, dt, steps.0),
                From::Still(p) => Out { pose: Some(p.clone()), root: Xf::IDENTITY, layer: None },
            };
            self.idle -= 1;
            self.faint(s0, p0, 1.0 - w);
            Some(o)
        };
        let (s1, p1) = (self.said.len(), self.passed.len());
        // in it, from the update it's all the way there
        self.phase = if t.progress >= 1.0 { Phase::In } else { Phase::Entering };
        let into = self.play(g, to, dt, steps.1);
        self.faint(s1, p1, w);
        let Some(from) = from else { return into };
        let start = self.mask(g, *mask);
        let moved = match root { 1 => from.root.to_world(&into.root), 2 => into.root, 3 => from.root, _ => mix(&from.root, &into.root, w) };
        // a mask's bones first, the rest after
        let mask = start.map(|m| { let k = if *mask_in > 0.0 { (t.progress / mask_in).min(1.0) } else { 1.0 }; mix_masks(&m, &whole_mask(g, 1.0), k) });
        let pose = match (from.pose, into.pose) { (Some(a), Some(b)) => Some(if a.additive != b.additive { blend(self.whole(g, Some(a)), &self.whole(g, Some(b)), w, mask.as_deref()) } else { blend(a, &b, w, mask.as_deref()) }), (a, b) => a.or(b) };
        let layer = match (from.layer, into.layer) {
            (Some(a), Some(b)) => Some(AsLayer { weight: a.weight + (b.weight - a.weight) * w, root: a.root + (b.root - a.root) * w,
                // an off state has no mask of its own: the other's
                mask: match (a.mask, b.mask) { (Some(x), Some(y)) if a.weight > 0.0 && b.weight > 0.0 => Some(mix_masks(&x, &y, w)), (Some(x), None) if b.weight > 0.0 => Some(mix_masks(&x, &whole_mask(g, 1.0), w)), (None, Some(y)) if a.weight > 0.0 => Some(mix_masks(&whole_mask(g, 1.0), &y, w)), (x, y) => if b.weight > 0.0 { y } else { x } } }),
            (a, b) => b.or(a),
        };
        Out { pose, root: moved, layer }
    }

    // for managed to look at

    pub fn machine(&self, i: usize) -> Option<&Machine> { match &self.st.get(i)?.part { Part::Machine(m) => Some(m), _ => None } }
    pub fn choice(&self, i: usize) -> Option<usize> { match self.st.get(i)?.part { Part::Choice(c) => c, _ => None } }
    pub fn blending(&self, i: usize) -> Option<((usize, usize), f32, [f32; 2])> { match self.st.get(i)?.part { Part::Mix { of, weight, at } => Some((of, weight, at)), _ => None } }
    pub fn weight(&self, i: usize) -> Option<f32> { match self.st.get(i)?.part { Part::Weight(w) => Some(w), _ => None } }
    pub fn layer(&self, i: usize, l: usize) -> Option<f32> { match &self.st.get(i)?.part { Part::Layers(w) => w.get(l).copied(), _ => None } }
    pub fn within(&self, i: usize) -> Option<&Instance> { match &self.st.get(i)?.part { Part::Graph(g) => Some(g), _ => None } }
    /// The value node `i` had, if this update asked for one.
    pub fn value(&self, i: usize) -> Option<&Val> { self.st.get(i).filter(|s| s.seen == self.tick).map(|s| &s.val) }
    /// What an ID was called, here or in a graph within.
    pub fn name(&self, id: u32) -> Option<std::ffi::CString> { self.g.names.get(&id).cloned().or_else(|| self.st.iter().find_map(|s| match &s.part { Part::Graph(g) => g.name(id), _ => None })) }
    pub fn active(&self, i: usize) -> bool { self.st.get(i).is_some_and(|s| s.seen == self.tick || s.played == self.tick) }
    /// How far a transition's node is.
    pub fn progress(&self, node: usize) -> Option<f32> {
        fn of(t: &Taken, node: usize) -> Option<f32> { if t.node == node { return Some(t.progress); } match &t.from { From::Taken(f) => of(f, node), _ => None } }
        self.st.iter().find_map(|s| match &s.part { Part::Machine(m) => of(m.taken.as_ref()?, node), _ => None })
    }
    /// Events for managed: not those of layers that keep theirs to themselves.
    pub fn loud(&self) -> impl Iterator<Item = &Passed> { self.passed.iter().filter(|p| !p.quiet) }
}

impl Passed { pub fn at(&self) -> &ClipEvent { &self.clip.events[self.event] } }

fn event_at(st: &St) -> usize { (st.track.pos(st.time) as usize).min(st.track.count() - 1) }
fn in_step(a: &Track, da: f32, b: &Track, db: f32, w: f32) -> (Track, f32) {
    let t = Track::mix(a, b, w);
    let (n, da, db) = (t.count() as f32, da / a.count() as f32, db / b.count() as f32);
    // one with no time of its own takes the other's
    let d = if da <= 0.0 { db } else if db <= 0.0 { da } else { da + (db - da) * w };
    (t, d * n)
}
pub fn reference(g: &Loaded) -> Pose { g.skeleton.as_ref().map_or_else(Pose::default, |s| Pose { bones: s.reference.clone(), channels: vec![0.0; s.channels.len()], additive: false }) }
fn whole_mask(g: &Loaded, w: f32) -> Arc<Weights> { Arc::new(g.skeleton.as_ref().map_or_else(Weights::default, |s| Weights { bones: vec![w; s.bones.len()], channels: vec![w; s.channels.len()] })) }
fn mix_masks(a: &Arc<Weights>, b: &Arc<Weights>, w: f32) -> Arc<Weights> {
    if w <= 0.0 { return a.clone(); }
    if w >= 1.0 { return b.clone(); }
    let of = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a + (b - a) * w).collect();
    Arc::new(Weights { bones: of(&a.bones, &b.bones), channels: of(&a.channels, &b.channels) })
}
/// What makes `b` of `a`, to add to another.
pub fn apart(a: &Pose, b: &Pose) -> Pose {
    Pose { bones: a.bones.iter().zip(&b.bones).map(|(a, b)| Xf { pos: b.pos - a.pos, rot: (a.rot.inverse() * b.rot).normalize(), scale: b.scale - a.scale }).collect(), channels: a.channels.iter().zip(&b.channels).map(|(a, b)| b - a).collect(), additive: true }
}
/// A slot's clip, if it was made for as many bones as the graph's skeleton has.
fn playable(g: &Loaded, slot: usize) -> Option<Arc<Clip>> { g.clips.get(slot)?.clone().filter(|c| g.skeleton.as_ref().is_some_and(|s| c.bones[0].len() == s.bones.len())) }
