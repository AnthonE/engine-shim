//! KeyValues 3 managed builds or changes (`KeyValues3.Create`, `LoadKV3`,
//! `LoadKeyValues3`): each value a node of its own, so what managed holds
//! stays what it was while others are added beside it. A value that's only
//! read (a model's key values) isn't here: impls.rs lends those as they are.
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::assets::kv3::Value;

enum Node {
    /// neither an array nor a table
    Leaf(Value),
    Array(Vec<usize>),
    Table(Vec<(String, usize)>),
}

fn nodes() -> MutexGuard<'static, HashMap<usize, Node>> {
    static N: OnceLock<Mutex<HashMap<usize, Node>>> = OnceLock::new();
    N.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

type Nodes = HashMap<usize, Node>;

fn plant(n: &mut Nodes, v: Value) -> usize {
    let p = crate::handles::object();
    fill(n, p, v);
    p
}

fn fill(n: &mut Nodes, p: usize, v: Value) {
    let node = match v {
        Value::Array(a) => Node::Array(a.into_iter().map(|x| plant(n, x)).collect()),
        Value::Object(o) => Node::Table(o.into_iter().map(|(k, x)| (k, plant(n, x))).collect()),
        v => Node::Leaf(v),
    };
    n.insert(p, node);
}

/// A node and all under it, gone.
fn fell(n: &mut Nodes, p: usize) {
    match n.remove(&p) {
        Some(Node::Array(a)) => a.into_iter().for_each(|c| fell(n, c)),
        Some(Node::Table(t)) => t.into_iter().for_each(|(_, c)| fell(n, c)),
        _ => {}
    }
}

fn value(n: &Nodes, p: usize) -> Option<Value> {
    Some(match n.get(&p)? {
        Node::Leaf(v) => v.clone(),
        Node::Array(a) => Value::Array(a.iter().filter_map(|&c| value(n, c)).collect()),
        Node::Table(t) => Value::Object(t.iter().filter_map(|(k, c)| Some((k.clone(), value(n, *c)?))).collect()),
    })
}

/// A tree of nodes of its own.
pub fn make(v: Value) -> usize { plant(&mut nodes(), v) }
pub fn is(p: usize) -> bool { nodes().contains_key(&p) }
/// What a node and all under it say.
pub fn get(p: usize) -> Option<Value> { value(&nodes(), p) }
pub fn delete(p: usize) { fell(&mut nodes(), p) }

/// A node made something else; what was under it is gone.
pub fn set(p: usize, v: Value) {
    let mut n = nodes();
    if !n.contains_key(&p) { return; }
    fell(&mut n, p);
    fill(&mut n, p, v);
}

/// How many are in an array or a table.
pub fn len(p: usize) -> usize {
    match nodes().get(&p) { Some(Node::Array(a)) => a.len(), Some(Node::Table(t)) => t.len(), _ => 0 }
}
pub fn element(p: usize, i: usize) -> usize {
    match nodes().get(&p) { Some(Node::Array(a)) => a.get(i).copied().unwrap_or(0), _ => 0 }
}
/// The `i`th member of a table: its name, and its node.
pub fn member_at(p: usize, i: usize) -> Option<(String, usize)> {
    match nodes().get(&p) { Some(Node::Table(t)) => t.get(i).cloned(), _ => None }
}
pub fn member(p: usize, name: &str) -> usize {
    match nodes().get(&p) { Some(Node::Table(t)) => t.iter().rev().find(|(k, _)| k == name).map_or(0, |m| m.1), _ => 0 }
}

/// A table's member of this name, made (null) if it has none. What isn't a
/// table becomes one.
pub fn member_or_new(p: usize, name: &str) -> usize {
    let found = member(p, name);
    if found != 0 { return found; }
    let mut n = nodes();
    if !n.contains_key(&p) { return 0; }
    if !matches!(n.get(&p), Some(Node::Table(_))) { fell(&mut n, p); n.insert(p, Node::Table(Vec::new())); }
    let new = plant(&mut n, Value::Null);
    if let Some(Node::Table(t)) = n.get_mut(&p) { t.push((name.to_string(), new)); }
    new
}

/// A new (null) element at an array's end. What isn't an array becomes one.
pub fn push(p: usize) -> usize {
    let mut n = nodes();
    if !n.contains_key(&p) { return 0; }
    if !matches!(n.get(&p), Some(Node::Array(_))) { fell(&mut n, p); n.insert(p, Node::Array(Vec::new())); }
    let new = plant(&mut n, Value::Null);
    if let Some(Node::Array(a)) = n.get_mut(&p) { a.push(new); }
    new
}

pub fn remove(p: usize, from: usize, count: usize) {
    let mut n = nodes();
    let Some(Node::Array(a)) = n.get_mut(&p) else { return };
    let from = from.min(a.len());
    let gone: Vec<usize> = a.drain(from..from.saturating_add(count).min(a.len())).collect();
    gone.into_iter().for_each(|c| fell(&mut n, c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_is_built_as_managed_builds_a_models_control_block() {
        let root = make(Value::Null);
        let meshes = member_or_new(root, "embedded_meshes");
        set(meshes, Value::Array(Vec::new()));
        for i in 0..40 {
            let m = push(meshes);
            set(member_or_new(m, "name"), Value::String(format!("mesh#{i}")));
            set(member_or_new(m, "mesh_index"), Value::Int(i));
        }
        // held since before what was added beside it
        let physics = member_or_new(root, "embedded_physics");
        set(member_or_new(physics, "phys_data_block"), Value::Int(3));
        assert_eq!((len(meshes), len(root), member(root, "nothing")), (40, 2, 0));
        assert_eq!(member_or_new(root, "embedded_physics"), physics);
        let v = get(root).unwrap();
        assert_eq!(v.get("embedded_meshes").unwrap().as_array()[39].get("name").unwrap().as_str(), Some("mesh#39"));
        assert_eq!(crate::assets::kv3::read(&crate::assets::kv3::write(&v).unwrap()).unwrap(), v);
        remove(meshes, 1, 100);
        assert_eq!(len(meshes), 1);
        delete(root);
        assert!(!is(root) && !is(meshes) && !is(physics));
    }
}
