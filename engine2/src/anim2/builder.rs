//! Graphs, skeletons and clips as managed builds them. A graph's nodes are
//! C++ objects it sets fields of through a slot each (gen/ routes them here
//! by their names in Definitions/resources/animgraphbuilder.def): kept as the
//! compiled form has them, so what's built and what's loaded read the same.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use super::res::{id_of, Clip, Skeleton};
use super::run::Loaded;
use crate::animation::Xf;
use crate::assets::kv3::Value;
use crate::slots::{S_Rotation, S_Vector2, S_Vector3};

#[derive(Clone)]
enum Field { Value(Value), Id(u32), Part(usize) }

enum Thing { Empty, Table(Vec<(&'static str, Field)>), List(Vec<Field>) }

#[derive(Default)]
pub struct Graph {
    nodes: Vec<usize>,
    names: HashMap<u32, String>,
    pub error: String,
    skeleton: Option<Value>,
    pub rig: Option<Arc<Skeleton>>,
    animations: Vec<Value>,
    pub clips: Vec<Option<Arc<Clip>>>,
    referenced: Vec<Value>,
    pub graphs: Vec<Option<Arc<Loaded>>>,
    pub persistent: Vec<i32>,
    pub parameters: Vec<String>,
    pub described: Vec<(String, i64, f32, f32, Vec<String>)>,
    pub virtuals: Vec<(String, i32)>,
    pub graph_slots: Vec<(String, i32)>,
    pub pose_slots: Vec<(String, i32)>,
}

#[derive(Default)]
struct All { things: HashMap<usize, (usize, Thing)>, graphs: HashMap<usize, Graph> }
fn all() -> MutexGuard<'static, All> {
    static A: OnceLock<Mutex<All>> = OnceLock::new();
    A.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}
/// Something for managed to name one by: nothing's there, only these slots take it.
fn address() -> usize { static NEXT: AtomicUsize = AtomicUsize::new(0x0A62_0000_0000); NEXT.fetch_add(16, Ordering::Relaxed) }

pub fn create() -> usize { let p = address(); all().graphs.insert(p, Graph::default()); p }
pub fn delete(p: usize) { let mut a = all(); a.graphs.remove(&p); a.things.retain(|_, t| t.0 != p); }
pub fn with<R>(p: usize, f: impl FnOnce(&mut Graph) -> R) -> Option<R> { all().graphs.get_mut(&p).map(f) }

impl Graph {
    pub fn intern(&mut self, name: &str) -> u32 { let id = id_of(name); if id != 0 { self.names.insert(id, name.to_string()); } id }
    /// A path, and its GUID if it has one (a named resource's ID).
    fn named(path: &str, guid: &str) -> Value { if guid.is_empty() { Value::String(path.into()) } else { Value::Object(vec![("Id".into(), Value::String(guid.into())), ("Path".into(), Value::String(path.into()))]) } }
    pub fn set_skeleton(&mut self, path: &str, guid: &str) { self.skeleton = Some(Graph::named(path, guid)); }
    pub fn add_animation(&mut self, path: &str, guid: &str) -> i32 { self.animations.push(Graph::named(path, guid)); self.animations.len() as i32 - 1 }
    pub fn add_graph(&mut self, path: &str, guid: &str, variation: &str) -> i32 {
        self.referenced.push(Value::Object(vec![("m_graph".into(), Graph::named(path, guid)), ("m_variation".into(), Value::String(variation.into()))]));
        self.referenced.len() as i32 - 1
    }
}

/// A node of the class, the builder's next.
pub fn node(builder: usize, class: &'static str) -> usize {
    let mut a = all();
    let p = address();
    let Some(g) = a.graphs.get_mut(&builder) else { return 0 };
    g.nodes.push(p);
    a.things.insert(p, (builder, Thing::Table(vec![("_class", Field::Value(Value::String(class.into())))])));
    p
}
fn put(p: usize, name: &'static str, f: Field) {
    let mut a = all();
    let Some((_, t)) = a.things.get_mut(&p) else { return };
    if matches!(t, Thing::Empty) { *t = Thing::Table(vec![]); }
    if let Thing::Table(m) = t { match m.iter_mut().find(|(k, _)| *k == name) { Some(e) => e.1 = f, None => m.push((name, f)) } }
}
/// A part of a node with fields or elements of its own.
pub fn part(p: usize, name: &'static str) -> usize {
    let mut a = all();
    let Some((owner, t)) = a.things.get(&p) else { return 0 };
    let owner = *owner;
    if let Thing::Table(m) = t { if let Some((_, Field::Part(c))) = m.iter().find(|(k, _)| *k == name) { return *c; } }
    let c = address();
    a.things.insert(c, (owner, Thing::Empty));
    drop(a);
    put(p, name, Field::Part(c));
    c
}
fn put_last(p: usize, f: Field) {
    let mut a = all();
    let Some((_, t)) = a.things.get_mut(&p) else { return };
    if matches!(t, Thing::Empty) { *t = Thing::List(vec![]); }
    if let Thing::List(l) = t { l.push(f); }
}
/// An element that has fields of its own, a list's next.
pub fn add_part(p: usize) -> usize {
    let c = address();
    { let mut a = all(); let Some((owner, _)) = a.things.get(&p) else { return 0 }; let owner = *owner; a.things.insert(c, (owner, Thing::Empty)); }
    put_last(p, Field::Part(c));
    c
}

/// What a field holds, as managed passes it.
pub trait Held: Copy { fn value(self) -> Value; fn from(v: &Value) -> Self; }
macro_rules! whole { ($($t:ty),*) => { $(impl Held for $t { fn value(self) -> Value { Value::Int(self as i64) } fn from(v: &Value) -> $t { v.as_i64().unwrap_or(0) as $t } })* } }
whole!(i16, i32, u8, u32, i64);
impl Held for f32 { fn value(self) -> Value { Value::Double(self as f64) } fn from(v: &Value) -> f32 { v.as_f64().unwrap_or(0.0) as f32 } }
/// A struct of floats, as an array of them.
macro_rules! floats { ($($t:ty: $n:literal),*) => { $(impl Held for $t {
    fn value(self) -> Value { let f: [f32; $n] = unsafe { core::mem::transmute(self) }; Value::Array(f.iter().map(|&x| Value::Double(x as f64)).collect()) }
    fn from(v: &Value) -> $t { let mut f = [0f32; $n]; for (a, b) in f.iter_mut().zip(v.floats()) { *a = b; } unsafe { core::mem::transmute(f) } }
})* } }
floats!(S_Vector2: 2, S_Vector3: 3, S_Rotation: 4);

pub fn set<T: Held>(p: usize, name: &'static str, v: T) { put(p, name, Field::Value(v.value())) }
/// From where managed has it.
/// # Safety
/// `v` is a `T` managed lends for the call.
pub unsafe fn set_from<T: Held>(p: usize, name: &'static str, v: usize) { if v != 0 { set(p, name, unsafe { core::ptr::read_unaligned(v as *const T) }) } }
pub fn set_id(p: usize, name: &'static str, id: u32) { put(p, name, Field::Id(id)) }
pub fn get<T: Held>(p: usize, name: &str) -> T {
    let a = all();
    let v = match a.things.get(&p) { Some((_, Thing::Table(m))) => m.iter().find(|(k, _)| *k == name).and_then(|(_, f)| match f { Field::Value(v) => Some(v.clone()), _ => None }), _ => None };
    T::from(&v.unwrap_or(Value::Null))
}
pub fn push<T: Held>(p: usize, v: T) { put_last(p, Field::Value(v.value())) }
/// # Safety
/// As [`set_from`].
pub unsafe fn push_from<T: Held>(p: usize, v: usize) { if v != 0 { push(p, unsafe { core::ptr::read_unaligned(v as *const T) }) } }
pub fn push_id(p: usize, id: u32) { put_last(p, Field::Id(id)) }
/// It's a part of a node here, and not a list of managed's own.
pub fn is_part(p: usize) -> bool { all().things.contains_key(&p) }

fn told(a: &All, names: &HashMap<u32, String>, f: &Field) -> Value {
    match f {
        Field::Value(v) => v.clone(),
        Field::Id(id) => Value::String(names.get(id).cloned().unwrap_or_default()),
        Field::Part(p) => match a.things.get(p) {
            Some((_, Thing::Table(m))) => Value::Object(m.iter().map(|(k, f)| (k.to_string(), told(a, names, f))).collect()),
            Some((_, Thing::List(l))) => Value::Array(l.iter().map(|f| told(a, names, f)).collect()),
            _ => Value::Array(vec![]),
        },
    }
}

/// The graph as compiled.
pub fn compile(p: usize, root: i32, model: &str, variation: &str) -> Option<Value> {
    let a = all();
    let g = a.graphs.get(&p)?;
    let o = |m: Vec<(&str, Value)>| Value::Object(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    let texts = |v: &mut dyn Iterator<Item = &String>| Value::Array(v.map(|s| Value::String(s.clone())).collect());
    let ints = |v: &mut dyn Iterator<Item = i32>| Value::Array(v.map(|i| Value::Int(i as i64)).collect());
    let slots = |v: &[(String, i32)]| Value::Array(v.iter().map(|(n, i)| o(vec![("m_nodeIdx", Value::Int(*i as i64)), ("m_slotID", Value::String(n.clone()))])).collect());
    let num = |f: f32| Value::Double(f as f64);
    Some(o(vec![
        ("m_variationID", Value::String(variation.into())),
        ("m_modelName", Value::String(model.into())),
        ("m_skeleton", g.skeleton.clone().unwrap_or(Value::String(String::new()))),
        ("m_graphDefinition", o(vec![
            ("m_persistentNodeIndices", ints(&mut g.persistent.iter().copied())),
            ("m_rootNodeIdx", Value::Int(root as i64)),
            ("m_controlParameterIDs", texts(&mut g.parameters.iter())),
            ("m_virtualParameterIDs", texts(&mut g.virtuals.iter().map(|v| &v.0))),
            ("m_virtualParameterNodeIndices", ints(&mut g.virtuals.iter().map(|v| v.1))),
            ("m_externalGraphSlots", slots(&g.graph_slots)),
            ("m_externalPoseSlots", slots(&g.pose_slots)),
            ("m_nodeDefinitions", Value::Array(g.nodes.iter().map(|n| told(&a, &g.names, &Field::Part(*n))).collect())),
        ])),
        ("m_animationSlots", Value::Array(g.animations.clone())),
        ("m_referencedGraphs", Value::Array(g.referenced.clone())),
        ("m_parameters", Value::Array(g.described.iter().map(|(n, t, min, max, options)| o(vec![("m_name", Value::String(n.clone())), ("m_type", Value::Int(*t)), ("m_min", num(*min)), ("m_max", num(*max)), ("m_options", texts(&mut options.iter()))])).collect())),
    ]))
}

// skeletons and clips

#[derive(Default)]
pub struct Bones { pub bones: Vec<(String, i32, Xf)>, pub sets: Vec<String>, pub channels: Vec<(usize, String)>, pub masks: Vec<(String, Vec<f32>, f32)> }

impl Bones {
    pub fn finish(&self, name: &str, low: i32, prop: bool) -> Option<Skeleton> {
        // a set's channels together, in the sets' order
        let mut channels: Vec<&(usize, String)> = self.channels.iter().collect();
        channels.sort_by_key(|c| c.0);
        let channels: Vec<(String, String)> = channels.iter().map(|(s, c)| Some((self.sets.get(*s)?.clone(), c.clone()))).collect::<Option<_>>()?;
        let names: Vec<String> = self.bones.iter().map(|b| b.0.clone()).chain(channels.iter().map(|c| c.1.clone())).collect();
        let mut s = Skeleton::new(name, self.bones.iter().map(|b| b.0.clone()).collect(), self.bones.iter().map(|b| b.1).collect(), self.bones.iter().map(|b| b.2).collect(), channels)?;
        if low > 0 { s.low_lod = (low as usize).min(s.bones.len()); }
        s.prop = prop;
        for (mask, weights, others) in &self.masks {
            // less than nothing: it wasn't given one
            let given = names.iter().zip(weights).filter(|(_, w)| **w >= 0.0).map(|(n, w)| (id_of(n), *w)).collect();
            s.add_mask(mask, &given, *others);
        }
        Some(s)
    }
}

#[derive(Default)]
pub struct Frames { pub rig: Option<Arc<Skeleton>>, pub bones: Vec<Vec<Xf>>, pub root: Vec<Xf>, pub channels: Vec<(usize, Vec<f32>)>, pub sync: Vec<(u32, f32)>, pub events: Vec<super::res::ClipEvent> }

impl Frames {
    pub fn finish(self, name: &str, rig_name: &str, fps: f32, additive: bool, hold: bool) -> Option<Clip> {
        let (rig, n) = (self.rig?, self.bones.len());
        if n == 0 || fps <= 0.0 { return None; }
        let mut channels = Vec::new();
        if !self.channels.is_empty() {
            channels = vec![vec![f32::NAN; rig.channels.len()]; n];
            for (c, v) in &self.channels { for (row, x) in channels.iter_mut().zip(v) { row[*c] = *x; } }
        }
        Some(Clip { name: name.into(), skeleton_name: rig_name.into(), skeleton: Some(rig), frames: n, duration: (n - 1) as f32 / fps, additive, hold, bones: self.bones, channels, root: self.root, sync: self.sync, events: self.events })
    }
}

/// Builders of one kind, by their addresses.
pub struct Many<T>(Mutex<Option<HashMap<usize, T>>>);
impl<T> Many<T> {
    pub const fn new() -> Many<T> { Many(Mutex::new(None)) }
    pub fn add(&self, t: T) -> usize { let p = address(); self.0.lock().unwrap().get_or_insert_default().insert(p, t); p }
    pub fn take(&self, p: usize) -> Option<T> { self.0.lock().unwrap().as_mut()?.remove(&p) }
    pub fn with<R>(&self, p: usize, f: impl FnOnce(&mut T) -> R) -> Option<R> { self.0.lock().unwrap().as_mut()?.get_mut(&p).map(f) }
}
pub static SKELETONS: Many<Bones> = Many::new();
pub static CLIPS: Many<Frames> = Many::new();

