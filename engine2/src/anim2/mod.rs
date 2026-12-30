//! s&box's animation graphs (AnimGraph 2): skeletons, clips and graphs as
//! resources, loaded by name, handed over compiled, or built by managed
//! (builder.rs); def.rs reads a graph, run.rs runs one.
//!
//! Made from what s&box publishes: its builder and editor nodes (MIT), which
//! say what each setting does, and its tests, which say what comes out.
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use crate::assets::kv3::Value;

pub mod builder;
pub mod def;
pub mod ik;
pub mod res;
pub mod run;
pub mod track;
#[cfg(test)]
mod tests;

use def::{Graph, Kind};
use res::{Clip, Skeleton};
use run::Loaded;

#[derive(Clone)]
pub enum Res { Skeleton(Arc<Skeleton>), Clip(Arc<Clip>), Graph(Arc<Loaded>) }

struct Held { res: Res, name: String, refs: i32, built: bool }

#[derive(Default)]
struct All { held: HashMap<usize, Held>, by_name: HashMap<String, usize> }
fn all() -> MutexGuard<'static, All> {
    static A: OnceLock<Mutex<All>> = OnceLock::new();
    A.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

pub fn skeleton(p: usize) -> Option<Arc<Skeleton>> { match &all().held.get(&p)?.res { Res::Skeleton(s) => Some(s.clone()), _ => None } }
pub fn clip(p: usize) -> Option<Arc<Clip>> { match &all().held.get(&p)?.res { Res::Clip(s) => Some(s.clone()), _ => None } }
pub fn graph(p: usize) -> Option<Arc<Loaded>> { match &all().held.get(&p)?.res { Res::Graph(s) => Some(s.clone()), _ => None } }
pub fn is(p: usize) -> bool { all().held.contains_key(&p) }
pub fn is_built(p: usize) -> bool { all().held.get(&p).is_some_and(|h| h.built) }
pub fn copy(p: usize) -> usize { if let Some(h) = all().held.get_mut(&p) { h.refs += 1; } p }
/// One made here goes with the last who holds it; one loaded stays.
pub fn release(p: usize) {
    let mut a = all();
    let gone = a.held.get_mut(&p).is_some_and(|h| { h.refs -= 1; h.built && h.refs <= 0 });
    if gone { a.held.remove(&p); }
}
/// The object a skeleton is, for managed to hold.
pub fn object_of(s: &Arc<Skeleton>) -> usize {
    let found = all().held.iter().find(|(_, h)| matches!(&h.res, Res::Skeleton(t) if Arc::ptr_eq(s, t))).map(|(p, _)| *p);
    found.map_or_else(|| made(&s.name, Res::Skeleton(s.clone())), copy)
}
/// A resource managed made.
pub fn made(name: &str, res: Res) -> usize {
    let p = crate::handles::object();
    all().held.insert(p, Held { res, name: name.to_string(), refs: 1, built: true });
    p
}

#[derive(Clone, Copy, PartialEq)]
pub enum What { Skeleton, Clip, Graph }

/// A compiled resource by its name (0: none, or not one that reads).
pub fn load(name: &str, what: What) -> usize {
    let key = crate::fs::normal(name.trim_end_matches("_c"));
    if key.is_empty() { return 0; }
    let known = all().by_name.get(&key).copied();
    if let Some(p) = known { return copy(p); }
    let data = crate::fs::read_compiled(&key).and_then(|b| crate::assets::resource::Resource::parse(b).ok()).and_then(|r| r.kv3("DATA")?.ok());
    let Some(data) = data else { crate::trace::note(&format!("animation: {name}: nothing compiled to read")); return 0 };
    let res = match what {
        What::Skeleton => Skeleton::read(&key, &data).map(|s| Res::Skeleton(Arc::new(s))).ok_or("not a skeleton".to_string()),
        What::Clip => Clip::read(&key, &data, find_skeleton).map(|c| Res::Clip(Arc::new(c))).ok_or("not a clip".to_string()),
        What::Graph => {
            // while it loads, what plays it within itself finds nothing
            thread_local! { static LOADING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
            if LOADING.with(|l| l.borrow().contains(&key)) { crate::trace::note(&format!("animation: {name} plays itself")); return 0; }
            LOADING.with(|l| l.borrow_mut().push(key.clone()));
            let g = compiled(&key, &data);
            LOADING.with(|l| l.borrow_mut().pop());
            g.map(|g| Res::Graph(Arc::new(g)))
        }
    };
    match res {
        Ok(res) => {
            let mut a = all();
            if let Some(&p) = a.by_name.get(&key) { return p; }
            let p = crate::handles::object();
            a.held.insert(p, Held { res, name: key.clone(), refs: 1, built: false });
            a.by_name.insert(key, p);
            p
        }
        Err(e) => { crate::trace::note(&format!("animation: {name}: {e}")); 0 }
    }
}

/// The path a resource is named by: a string, or an ID with one.
pub fn path_of(v: &Value) -> &str { match v { Value::String(s) => s, o => o.get("Path").or(o.get("path")).and_then(Value::as_str).unwrap_or("") } }
fn find_skeleton(v: &Value) -> Option<Arc<Skeleton>> { skeleton(load(path_of(v), What::Skeleton)) }

/// A graph as it's compiled, and all it names.
pub fn compiled(name: &str, data: &Value) -> Result<Loaded, String> { linked(name, data, None, &[], &[]) }

/// A graph, with what managed gave for its skeleton, clips and graphs
/// (by their slots); the rest by name.
pub fn linked(name: &str, data: &Value, rig: Option<Arc<Skeleton>>, clips: &[Option<Arc<Clip>>], graphs: &[Option<Arc<Loaded>>]) -> Result<Loaded, String> {
    let g = Graph::read(name, data)?;
    let rig = rig.or_else(|| find_skeleton(&g.skeleton));
    if rig.is_none() { return Err(format!("no skeleton ({})", path_of(&g.skeleton))); }
    let mut names = HashMap::new();
    name_all(data, &mut names);
    let clips = g.clips.iter().enumerate().map(|(i, v)| clips.get(i).cloned().flatten().or_else(|| match path_of(v) { "" => None, p => clip(load(p, What::Clip)) })).collect();
    let graphs = g.graphs.iter().enumerate().map(|(i, (v, _))| graphs.get(i).cloned().flatten().or_else(|| match path_of(v) { "" => None, p => graph(load(p, What::Graph)) })).collect();
    let mut parents = vec![0u32; g.nodes.len()];
    for i in 0..g.nodes.len() { for c in g.under(i) { if g.kind(c) == Kind::Pose { parents[c] += 1; } } }
    Ok(Loaded { skeleton: rig, clips, graphs, names, shared: parents.iter().map(|&n| n > 1).collect(), graph: g })
}

/// Every string there is, by its hash: what an ID was called.
fn name_all(v: &Value, into: &mut HashMap<u32, CString>) {
    match v {
        Value::String(s) if s.len() < 256 => { if let Ok(c) = CString::new(s.as_str()) { into.insert(crate::string_token(s), c); } }
        Value::Array(a) => a.iter().for_each(|x| name_all(x, into)),
        Value::Object(o) => o.iter().for_each(|(_, x)| name_all(x, into)),
        _ => {}
    }
}

pub fn from_json(v: &serde_json::Value) -> Value {
    use serde_json::Value as J;
    match v {
        J::Null => Value::Null,
        J::Bool(b) => Value::Bool(*b),
        J::Number(n) => n.as_i64().map(Value::Int).or(n.as_u64().map(Value::UInt)).unwrap_or_else(|| Value::Double(n.as_f64().unwrap_or(0.0))),
        J::String(s) => Value::String(s.clone()),
        J::Array(a) => Value::Array(a.iter().map(from_json).collect()),
        J::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), from_json(x))).collect()),
    }
}

/// A turn in 48 bits (res.rs unpacks it).
#[cfg(test)]
pub fn pack_turn(q: rapier3d::math::Rotation) -> (u16, u16, u16) {
    let v = [q.x, q.y, q.z, q.w];
    let big = (0..4).max_by(|&a, &b| v[a].abs().total_cmp(&v[b].abs())).unwrap();
    let sign = if v[big] < 0.0 { -1.0 } else { 1.0 };
    let p: Vec<u16> = (0..4).filter(|&i| i != big).map(|i| ((v[i] * sign / core::f32::consts::SQRT_2 + 0.5) * 32767.0).round().clamp(0.0, 32767.0) as u16).collect();
    (p[0] | ((big as u16) >> 1) << 15, p[1] | ((big as u16) & 1) << 15, p[2])
}
