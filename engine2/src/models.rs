//! Models made at runtime (managed's ModelBuilder: an editor mesh's
//! collision, a procedural prop), and what physics reads back from them.
//!
//! The builder hands native a description of each body (CPhysBodyDesc:
//! spheres, capsules, boxes, hulls from points, triangle meshes) in an
//! array (CPhysBodyDescArray); native makes a model whose physics container
//! (CPhysicsData) gives the parts back (VPhysXBodyPart_t), each hull and
//! mesh an object of its own (RnHull_t, RnMesh_t) that a body is then given
//! as a shape (IPhysicsBody's AddHullShape, AddMeshShape).
//!
//! Here a body's description and the part it becomes are the same object;
//! a hull's or mesh's description (RnHullDesc_t, RnMeshDesc_t) and the
//! hull or mesh itself are too. Objects are found by pointer; none is
//! freed (managed's handles may outlive what it deletes).
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use rapier3d::math::{Pose, Vector};

/// A convex hull: its vertices, and its edges as vertex pairs.
#[derive(Clone, Default)]
pub struct Hull {
    pub points: Vec<Vector>,
    pub edges: Vec<(u32, u32)>,
}

impl Hull {
    /// The hull of `points` (None for fewer than four, or all in a plane).
    pub fn of(points: &[Vector]) -> Option<Hull> {
        let (points, triangles) = rapier3d::parry::transformation::try_convex_hull(points).ok()?;
        if points.len() < 4 { return None; }
        let mut edges: Vec<(u32, u32)> = triangles
            .iter()
            .flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])])
            .map(|(a, b)| (a.min(b), a.max(b)))
            .collect();
        edges.sort_unstable();
        edges.dedup();
        Some(Hull { points, edges })
    }

    pub fn bounds(&self) -> (Vector, Vector) {
        bounds(&self.points)
    }
}

/// A triangle mesh and each triangle's material.
#[derive(Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vector>,
    pub triangles: Vec<[u32; 3]>,
    pub materials: Vec<u8>,
}

impl Mesh {
    pub fn bounds(&self) -> (Vector, Vector) {
        bounds(&self.vertices)
    }
}

fn bounds(points: &[Vector]) -> (Vector, Vector) {
    if points.is_empty() { return (Vector::ZERO, Vector::ZERO); }
    points.iter().fold((Vector::splat(f32::MAX), Vector::splat(f32::MIN)), |(lo, hi), &p| (lo.min(p), hi.max(p)))
}

/// One body of a model, as its builder described it.
#[derive(Clone)]
pub struct Part {
    pub spheres: Vec<usize>,
    pub capsules: Vec<usize>,
    pub hulls: Vec<usize>,
    pub meshes: Vec<usize>,
    pub mass: f32,
    pub inertia_scale: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub gravity_scale: f32,
    pub flags: u32,
    pub override_mass_center: bool,
    pub mass_center: Vector,
    pub bone: String,
    pub bind_pose: Pose,
    pub surface: u32,
    /// each shape's collision attribute (its tags), in the order managed adds them
    pub collision_attributes: Vec<u16>,
}

impl Default for Part {
    fn default() -> Self {
        Part {
            spheres: Vec::new(),
            capsules: Vec::new(),
            hulls: Vec::new(),
            meshes: Vec::new(),
            mass: 0.0,
            inertia_scale: 1.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 1.0,
            flags: 0,
            override_mass_center: false,
            mass_center: Vector::ZERO,
            bone: String::new(),
            bind_pose: Pose::IDENTITY,
            surface: 0,
            collision_attributes: Vec::new(),
        }
    }
}

/// Bodies, their joints and their surfaces: a builder's description, and
/// the physics container of the model made from it.
#[derive(Clone, Default)]
pub struct Bodies {
    pub parts: Vec<usize>,
    pub joints: Vec<usize>,
    pub surfaces: Vec<i32>,
    /// a model file's surfaces instead, by their names' hashes (found when asked for: they may load after it)
    pub surface_hashes: Vec<u32>,
    /// the collision attributes its shapes name: each one's tags
    pub attributes: Vec<Vec<std::ffi::CString>>,
    /// the bone each part follows, and its bind pose (a model file's; none for a built one)
    pub bones: Vec<(String, Pose)>,
}

pub enum Obj {
    Builder { physics: usize },
    Bodies(Bodies),
    Part(Part),
    Sphere(Vector, f32),
    Capsule(Vector, Vector, f32),
    Hull(Hull),
    Mesh(Mesh),
    Model { physics: usize, file: Option<&'static ModelFile> },
}

/// What a model file holds that managed reads by pointer: a hitbox set, a
/// hitbox, an attachment (each the model's own, at its own address).
#[derive(Clone, Copy)]
pub enum Piece {
    HitBoxSet(&'static HitBoxSet),
    HitBox(&'static HitBox),
    Attachment(&'static Attachment),
}

pub struct Models {
    pub objs: HashMap<usize, Obj>,
    /// models loaded from files, by name, and each one's name
    pub by_name: HashMap<String, usize>,
    pub names: HashMap<usize, String>,
    pub pieces: HashMap<usize, Piece>,
}

pub fn models() -> MutexGuard<'static, Models> {
    static M: OnceLock<Mutex<Models>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(Models { objs: HashMap::new(), by_name: HashMap::new(), names: HashMap::new(), pieces: HashMap::new() })).lock().unwrap_or_else(|e| e.into_inner())
}

/// A new object: its pointer.
pub fn make(o: Obj) -> usize {
    let p = crate::handles::object();
    models().objs.insert(p, o);
    p
}

impl Models {
    pub fn part(&mut self, p: usize) -> Option<&mut Part> {
        match self.objs.get_mut(&p) {
            Some(Obj::Part(x)) => Some(x),
            _ => None,
        }
    }

    pub fn bodies(&mut self, p: usize) -> Option<&mut Bodies> {
        match self.objs.get_mut(&p) {
            Some(Obj::Bodies(x)) => Some(x),
            _ => None,
        }
    }

    pub fn hull(&self, p: usize) -> Option<&Hull> {
        match self.objs.get(&p) {
            Some(Obj::Hull(x)) => Some(x),
            _ => None,
        }
    }

    pub fn mesh(&self, p: usize) -> Option<&Mesh> {
        match self.objs.get(&p) {
            Some(Obj::Mesh(x)) => Some(x),
            _ => None,
        }
    }

    /// The physics container of a model (0 if none).
    pub fn physics_of(&self, model: usize) -> usize {
        match self.objs.get(&model) {
            Some(Obj::Model { physics, .. }) => *physics,
            _ => 0,
        }
    }

    /// What a model's file holds (None for a model built at runtime, or one
    /// whose file isn't here).
    pub fn file(&self, model: usize) -> Option<&'static ModelFile> {
        match self.objs.get(&model) {
            Some(Obj::Model { file, .. }) => *file,
            _ => None,
        }
    }
}

/// What a model's file holds, by the model's pointer.
pub fn file(model: usize) -> Option<&'static ModelFile> {
    models().file(model)
}

/// A piece of a model file, by the pointer managed was given for it.
pub fn piece(p: usize) -> Option<Piece> {
    models().pieces.get(&p).copied()
}

/// A model file's pieces, known by their addresses.
fn index_pieces(m: &mut Models, f: &'static ModelFile) {
    for mesh in &f.meshes {
        for set in &mesh.hitbox_sets {
            m.pieces.insert(set as *const HitBoxSet as usize, Piece::HitBoxSet(set));
            for b in &set.boxes { m.pieces.insert(b as *const HitBox as usize, Piece::HitBox(b)); }
        }
        for a in &mesh.attachments { m.pieces.insert(a as *const Attachment as usize, Piece::Attachment(a)); }
    }
}

/// A body array of `n` bodies and `joints` joints, each its own object.
pub fn new_bodies(n: i32, joints: i32) -> usize {
    let parts = (0..n.max(0)).map(|_| make(Obj::Part(Part::default()))).collect();
    let joints = (0..joints.max(0)).map(|_| crate::handles::object()).collect();
    make(Obj::Bodies(Bodies { parts, joints, ..Default::default() }))
}

/// The model a builder makes: its physics container a copy of the bodies
/// it was given (managed deletes the builder's array once the model is made).
pub fn build(builder: usize) -> usize {
    let mut m = models();
    let physics = match m.objs.get(&builder) {
        Some(Obj::Builder { physics }) => *physics,
        _ => 0,
    };
    let copy = m.bodies(physics).cloned();
    drop(m);
    let physics = copy.map(|b| make(Obj::Bodies(b))).unwrap_or(0);
    let draft = drafts().remove(&builder);
    let Some(draft) = draft.filter(|d| !d.is_empty()) else { return make(Obj::Model { physics, file: None }) };
    let meshes: Vec<usize> = draft.meshes.iter().map(|m| m.0).collect();
    let model = from_file(physics, Some(draft.file()));
    if !meshes.is_empty() { runtime_meshes().insert(model, meshes); }
    model
}

// ---- what a builder is given besides collision: render meshes, bones,
// attachments, mesh groups, hitboxes (rendermesh.rs holds the meshes)

/// A hitbox as managed describes it to a builder (CBuilderHitBox).
#[derive(Clone, Default)]
pub struct HitBoxDraft {
    pub set: String,
    pub name: String,
    pub bone: String,
    pub surface: String,
    pub tags: Vec<String>,
    /// 0 box, 1 sphere, 2 capsule: as a model file's
    pub shape: u8,
    pub min: Vector,
    pub max: Vector,
    pub radius: f32,
}

#[derive(Default)]
pub struct Draft {
    /// each mesh, its mesh group mask and its LOD mask
    pub meshes: Vec<(usize, u64, i32)>,
    /// name, parent's name, place and turn in the parent's space
    pub bones: Vec<(String, String, Vector, rapier3d::math::Rotation)>,
    pub attachments: Vec<(String, String, Vector, rapier3d::math::Rotation)>,
    pub groups: Vec<String>,
    pub default_mask: Option<u64>,
    /// the hitboxes, by the objects managed fills in
    pub hitboxes: Vec<usize>,
    pub lod_switch: Vec<(i32, f32)>,
}

impl Draft {
    fn is_empty(&self) -> bool {
        self.meshes.is_empty() && self.bones.is_empty() && self.attachments.is_empty() && self.groups.is_empty() && self.hitboxes.is_empty()
    }

    /// What a model made of this holds, as a compiled model's file would.
    fn file(&self) -> ModelFile {
        use crate::assets::model::{Bone, DrawCall, RenderMesh, SceneObject};
        use rapier3d::math::Rotation;
        let cs = |s: &str| std::ffi::CString::new(s.replace('\0', "")).unwrap_or_default();
        // bones, each placed in the model by its parent (named, whichever order they came in)
        let index = |name: &str| self.bones.iter().position(|b| b.0.eq_ignore_ascii_case(name)).map(|i| i as i32).unwrap_or(-1);
        let parents: Vec<i32> = self.bones.iter().map(|b| if b.1.is_empty() { -1 } else { index(&b.1) }).collect();
        let mut model: Vec<Option<Pose>> = vec![None; self.bones.len()];
        fn place(i: usize, bones: &[(String, String, Vector, Rotation)], parents: &[i32], model: &mut Vec<Option<Pose>>, depth: usize) -> Pose {
            if let Some(p) = model[i] { return p; }
            let local = Pose::from_parts(bones[i].2, bones[i].3);
            let p = match parents[i] {
                j if j >= 0 && j as usize != i && depth < bones.len() => place(j as usize, bones, parents, model, depth + 1) * local,
                _ => local,
            };
            model[i] = Some(p);
            p
        }
        let bones = (0..self.bones.len()).map(|i| {
            let pose = place(i, &self.bones, &parents, &mut model, 0);
            Bone { name: cs(&self.bones[i].0), parent: parents[i], pos: self.bones[i].2, rot: self.bones[i].3, flags: 0, model: pose }
        }).collect();

        let mut meshes: Vec<RenderMesh> = self.meshes.iter().map(|&(m, _, _)| {
            let s = crate::rendermesh::summary(m);
            let objects = s.map(|s| vec![SceneObject {
                min: Vector::new(s.min[0], s.min[1], s.min[2]),
                max: Vector::new(s.max[0], s.max[1], s.max[2]),
                draws: s.draws.iter().map(|d| DrawCall { primitive: d.primitive, base_vertex: d.start_vertex, vertices: d.vertex_count, start_index: d.start_index, indices: d.index_count, instances: 1, uv_density: s.uv_density,
                    material: crate::camera::material_name(d.material).unwrap_or_default(), material_object: d.material }).collect(),
            }]).unwrap_or_default();
            RenderMesh { name: cs(""), objects, hitbox_sets: Vec::new(), attachments: Vec::new() }
        }).collect();
        // a model's hitboxes and attachments ride on its first mesh, as a file's do
        let hitbox_sets = self.hitbox_sets();
        if (!hitbox_sets.is_empty() || !self.attachments.is_empty()) && meshes.is_empty() {
            meshes.push(RenderMesh { name: cs(""), objects: Vec::new(), hitbox_sets: Vec::new(), attachments: Vec::new() });
        }
        if let Some(first) = meshes.first_mut() {
            first.hitbox_sets = hitbox_sets;
            first.attachments = self.attachments.iter().map(|a| Attachment { name: cs(&a.0), influences: vec![(cs(&a.1), a.2, a.3)], ignore_rotation: false }).collect();
        }
        let mesh_groups: Vec<std::ffi::CString> = self.groups.iter().map(|g| cs(g)).collect();
        let mut lod_switch = Vec::new();
        for &(lod, d) in &self.lod_switch {
            if (0..8).contains(&lod) { if lod_switch.len() <= lod as usize { lod_switch.resize(lod as usize + 1, 0.0); } lod_switch[lod as usize] = d; }
        }
        ModelFile {
            bones,
            mesh_group_masks: self.meshes.iter().map(|m| m.1).chain(std::iter::repeat(u64::MAX)).take(meshes.len()).collect(),
            lod_masks: self.meshes.iter().map(|m| m.2 as u32 as u64).chain(std::iter::repeat(0xff)).take(meshes.len()).collect(),
            meshes,
            body_parts: crate::assets::model::body_parts(&mesh_groups),
            default_mask: self.default_mask.unwrap_or(u64::MAX),
            mesh_groups,
            lod_switch,
            ..Default::default()
        }
    }

    fn hitbox_sets(&self) -> Vec<HitBoxSet> {
        let cs = |s: &str| std::ffi::CString::new(s.replace('\0', "")).unwrap_or_default();
        let mut sets: Vec<HitBoxSet> = Vec::new();
        let drafts = hitbox_drafts();
        for h in self.hitboxes.iter().filter_map(|h| drafts.get(h)) {
            let i = match sets.iter().position(|s| s.name.to_bytes() == h.set.as_bytes()) {
                Some(i) => i,
                None => { sets.push(HitBoxSet { name: cs(&h.set), source: cs(""), boxes: Vec::new() }); sets.len() - 1 }
            };
            let index = sets[i].boxes.len() as u16;
            sets[i].boxes.push(HitBox {
                name: cs(&h.name), surface: cs(&h.surface), bone: cs(&h.bone), min: h.min, max: h.max, radius: h.radius, shape: h.shape,
                bone_hash: 0, color: [255, 255, 255, 255], index, translation_only: false, visible: true, tags: h.tags.iter().map(|t| cs(t)).collect(),
            });
        }
        sets
    }
}

// ---- a model as a compiled one's blocks say it, for managed to read
// (VmdlWriter: Borealis draws a model built at runtime from these)

fn numbers(f: &[f32]) -> Value { Value::Array(f.iter().map(|&x| Value::Double(x as f64)).collect()) }
fn vector(v: Vector) -> Value { numbers(&[v.x, v.y, v.z]) }
fn table(m: Vec<(&str, Value)>) -> Value { Value::Object(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
fn text(s: &std::ffi::CStr) -> Value { Value::String(s.to_string_lossy().into_owned()) }
fn list<T>(of: &[T], f: impl FnMut(&T) -> Value) -> Value { Value::Array(of.iter().map(f).collect()) }

/// PrimitiveTopology's names, by RenderPrimitiveType_t's numbers.
fn primitive(p: i32) -> Value {
    Value::String(match p {
        0 => "RENDER_PRIM_POINTS",
        1 => "RENDER_PRIM_LINES",
        3 => "RENDER_PRIM_LINE_STRIP",
        7 => "RENDER_PRIM_TRIANGLE_STRIP",
        _ => "RENDER_PRIM_TRIANGLES",
    }.to_string())
}

pub fn mesh_data(model: usize, mesh: usize) -> Option<Value> {
    let f = file(model)?;
    let m = f.meshes.get(mesh)?;
    // a mesh built at runtime is what it's been made since
    let now = meshes_of(model).and_then(|all| crate::rendermesh::summary(*all.get(mesh)?));
    struct Drawn { primitive: i32, base: i32, vertices: i32, start: i32, indices: i32, density: f32, material: String }
    type Object = (Vector, Vector, Vec<Drawn>);
    let objects: Vec<Object> = match now {
        Some(s) => vec![(Vector::from(s.min), Vector::from(s.max), s.draws.iter().map(|d| Drawn {
            primitive: d.primitive, base: d.start_vertex, vertices: d.vertex_count, start: d.start_index, indices: d.index_count, density: s.uv_density, material: crate::camera::material_name(d.material).unwrap_or_default(),
        }).collect())],
        None => m.objects.iter().map(|o| (o.min, o.max, o.draws.iter().map(|d| Drawn {
            primitive: d.primitive, base: d.base_vertex, vertices: d.vertices, start: d.start_index, indices: d.indices, density: d.uv_density, material: d.material.clone(),
        }).collect())).collect(),
    };
    let binding = || table(vec![("m_hBuffer", Value::Int(0)), ("m_nBindOffsetBytes", Value::Int(0))]);
    let bones = list(&f.bones, |b| {
        let inverse = b.model.inverse();
        let turn = rapier3d::math::glamx::Mat3::from_quat(inverse.rotation);
        let (x, y, z, at) = (turn.x_axis, turn.y_axis, turn.z_axis, inverse.translation);
        table(vec![
            ("m_boneName", text(&b.name)), ("m_parentName", usize::try_from(b.parent).ok().and_then(|p| f.bones.get(p)).map_or(Value::String(String::new()), |p| text(&p.name))),
            ("m_invBindPose", numbers(&[x.x, y.x, z.x, at.x, x.y, y.y, z.y, at.y, x.z, y.z, z.z, at.z])), ("m_flSphereRadius", Value::Double(0.0)),
        ])
    });
    Some(table(vec![
        ("m_sceneObjects", list(&objects, |(min, max, draws)| table(vec![
            ("m_vMinBounds", vector(*min)), ("m_vMaxBounds", vector(*max)),
            ("m_drawCalls", list(draws, |d| table(vec![
                ("m_nPrimitiveType", primitive(d.primitive)), ("m_nBaseVertex", Value::Int(d.base as i64)), ("m_nVertexCount", Value::Int(d.vertices as i64)),
                ("m_nStartIndex", Value::Int(d.start as i64)), ("m_nIndexCount", Value::Int(d.indices as i64)), ("m_nInstanceCount", Value::Int(0)), ("m_flUvDensity", Value::Double(d.density as f64)),
                ("m_vTintColor", numbers(&[1.0; 3])), ("m_flAlpha", Value::Double(1.0)), ("m_material", Value::String(d.material.clone())),
                ("m_vertexBuffers", Value::Array(vec![binding()])), ("m_indexBuffer", binding()), ("m_CullDataIndex", Value::Int(-1)), ("m_nMeshID", Value::Int(0)),
            ]))),
        ]))),
        ("m_skeleton", table(vec![("m_bones", bones), ("m_nBoneWeightCount", Value::Int(4))])),
        ("m_attachments", Value::Array(Vec::new())), ("m_hitboxsets", Value::Array(Vec::new())),
    ]))
}

pub fn model_data(model: usize) -> Option<Value> {
    const MODEL_DOC: i64 = 1 << 23;
    const SKINNED: i64 = 1 << 10;
    let f = file(model)?;
    let mask = |m: u64| Value::Int(m as i64);
    // every bone, in order, for each mesh
    let (n, bones) = (f.meshes.len(), f.bones.len());
    let materials: Vec<String> = {
        let mut all = Vec::new();
        for i in 0..n {
            let worn: Vec<String> = match meshes_of(model).and_then(|all| crate::rendermesh::summary(*all.get(i)?)) {
                Some(s) => s.draws.iter().filter_map(|d| crate::camera::material_name(d.material)).collect(),
                None => f.meshes[i].objects.iter().flat_map(|o| &o.draws).map(|d| d.material.clone()).collect(),
            };
            for m in worn { if !m.is_empty() && !all.contains(&m) { all.push(m); } }
        }
        all
    };
    let groups = if f.group_materials.is_empty() { vec![("default".to_string(), materials)] } else {
        f.group_materials.iter().enumerate().map(|(i, m)| (f.material_groups.get(i).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), m.clone())).collect()
    };
    Some(table(vec![
        ("m_name", Value::String(name_of(model).unwrap_or_default())),
        ("m_modelInfo", table(vec![("m_nFlags", Value::Int(MODEL_DOC | if bones > 0 { SKINNED } else { 0 })), ("m_keyValueText", Value::String(String::new()))])),
        ("m_refMeshes", Value::Array(vec![Value::Null; n])),
        ("m_refMeshGroupMasks", Value::Array((0..n).map(|i| mask(f.mesh_group_masks.get(i).copied().unwrap_or(u64::MAX))).collect())),
        ("m_refLODGroupMasks", Value::Array((0..n).map(|i| mask(f.lod_masks.get(i).copied().unwrap_or(0xff) & 0xff)).collect())),
        ("m_lodGroupSwitchDistances", numbers(&f.lod_switch)),
        ("m_refPhysicsData", Value::Array(Vec::new())),
        ("m_meshGroups", list(&f.mesh_groups, |g| text(g))),
        ("m_nDefaultMeshGroupMask", mask(f.default_mask)),
        ("m_materialGroups", list(&groups, |(n, m)| table(vec![("m_name", Value::String(n.clone())), ("m_materials", list(m, |x| Value::String(x.clone())))]))),
        ("m_modelSkeleton", table(vec![
            ("m_boneName", list(&f.bones, |b| text(&b.name))), ("m_nParent", list(&f.bones, |b| Value::Int(b.parent as i64))),
            ("m_boneSphere", list(&f.bones, |_| Value::Double(0.0))), ("m_nFlag", list(&f.bones, |b| Value::Int(if b.flags != 0 { b.flags } else { 0x7cc0 }))),
            ("m_bonePosParent", list(&f.bones, |b| vector(b.pos))), ("m_boneRotParent", list(&f.bones, |b| numbers(&[b.rot.x, b.rot.y, b.rot.z, b.rot.w]))),
        ])),
        ("m_remappingTable", Value::Array((0..n).flat_map(|_| 0..bones as i64).map(Value::Int).collect())),
        ("m_remappingTableStarts", Value::Array((0..n as i64).map(|i| Value::Int(i * bones as i64)).collect())),
    ]))
}

/// Each builder's draft, until its model is made.
pub fn drafts() -> MutexGuard<'static, HashMap<usize, Draft>> {
    static D: OnceLock<Mutex<HashMap<usize, Draft>>> = OnceLock::new();
    D.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// A change to a builder's draft.
pub fn draft(builder: usize, f: impl FnOnce(&mut Draft)) {
    f(drafts().entry(builder).or_default())
}

pub fn hitbox_drafts() -> MutexGuard<'static, HashMap<usize, HitBoxDraft>> {
    static H: OnceLock<Mutex<HashMap<usize, HitBoxDraft>>> = OnceLock::new();
    H.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// A hitbox added to a builder: the object managed fills in.
pub fn add_hitbox(builder: usize, set: &str, name: &str) -> usize {
    let p = crate::handles::object();
    hitbox_drafts().insert(p, HitBoxDraft { set: set.to_string(), name: name.to_string(), ..Default::default() });
    draft(builder, |d| d.hitboxes.push(p));
    p
}

pub fn hitbox(p: usize, f: impl FnOnce(&mut HitBoxDraft)) {
    if let Some(h) = hitbox_drafts().get_mut(&p) { f(h) }
}

/// The render meshes (rendermesh.rs) a model built at runtime draws.
pub fn runtime_meshes() -> MutexGuard<'static, HashMap<usize, Vec<usize>>> {
    static R: OnceLock<Mutex<HashMap<usize, Vec<usize>>>> = OnceLock::new();
    R.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

pub fn meshes_of(model: usize) -> Option<Vec<usize>> {
    runtime_meshes().get(&model).cloned()
}

// ---- models from files: a compiled model (`.vmdl_c`) as the same objects

use crate::assets::kv3::Value;
use crate::assets::model::{Attachment, HitBox, HitBoxSet, ModelFile};

/// The model a name names: loaded once, the same object after. A name with
/// no file yet (one still downloading), or one that can't be read, is a
/// model with no collision, and is looked for again next time.
pub fn load(name: &str) -> usize {
    let key = crate::fs::normal(name);
    if let Some(&m) = models().by_name.get(&key) { return m; }
    let (m, error) = match read_model(name) {
        Ok((physics, file)) => (from_file(physics, file), None),
        // the default player's, which comes only with Facepunch's download: ours (standin.rs)
        Err(e) => match crate::standin::model(name) {
            Some(file) => { crate::trace::note(&format!("models: {name}: {e}; the stand-in answers")); (from_file(0, Some(file)), None) }
            None => (from_file(0, None), Some(e)),
        },
    };
    let mut all = models();
    all.names.insert(m, name.to_string());
    match error {
        None => { all.by_name.insert(key, m); }
        Some(e) => crate::trace::note(&format!("models: {name}: {e}")),
    }
    m
}

/// A model of a file's collision and the rest of what it holds, kept for
/// good: managed holds a model's pieces by pointer.
pub fn from_file(physics: usize, file: Option<ModelFile>) -> usize {
    let file: Option<&'static ModelFile> = file.map(|f| &*Box::leak(Box::new(f)));
    let m = make(Obj::Model { physics, file });
    if let Some(f) = file { index_pieces(&mut models(), f); }
    m
}

pub fn name_of(model: usize) -> Option<String> {
    models().names.get(&model).cloned()
}

/// A model file: its collision (the physics container, 0 for none) and the
/// rest of what it holds (assets/model.rs), if that reads.
fn read_model(name: &str) -> Result<(usize, Option<ModelFile>), String> {
    let bytes = crate::fs::read_compiled(name).ok_or("no file")?;
    let r = crate::assets::resource::Resource::parse(bytes)?;
    let file = match crate::assets::model::read(&r, crate::fs::read_compiled) {
        Ok(f) => Some(f),
        Err(e) => { crate::trace::note(&format!("models: {name}: {e}")); None }
    };
    Ok((read_collision(&r)?, file))
}

/// A model file's collision: its PHYS block, or the physics resources its
/// DATA names (`m_refPhysicsData`). The physics container (0: none).
fn read_collision(r: &crate::assets::resource::Resource) -> Result<usize, String> {
    if let Some(phys) = r.kv3("PHYS") {
        return Ok(physics(&phys.map_err(|e| e.to_string())?));
    }
    let data = r.kv3("DATA").ok_or("no DATA")?.map_err(|e| e.to_string())?;
    for refd in data.get("m_refPhysicsData").map(Value::as_array).unwrap_or(&[]) {
        let Some(path) = refd.as_str() else { continue };
        let Some(bytes) = crate::fs::read_compiled(path) else { continue };
        let r = crate::assets::resource::Resource::parse(bytes)?;
        if let Some(Ok(v)) = r.kv3("DATA") { return Ok(physics(&v)); }
    }
    Ok(0)
}

/// A vector: an array of three numbers.
fn vec3(v: Option<&Value>) -> Vector {
    let f = v.map(Value::floats).unwrap_or_default();
    Vector::new(f.first().copied().unwrap_or(0.0), f.get(1).copied().unwrap_or(0.0), f.get(2).copied().unwrap_or(0.0))
}

/// Points kept as an array of vectors, or packed as floats in a blob.
fn points(v: Option<&Value>) -> Vec<Vector> {
    match v {
        Some(Value::Blob(b)) => b.chunks_exact(12).map(|c| {
            let f = |i: usize| f32::from_le_bytes(c[i * 4..i * 4 + 4].try_into().unwrap());
            Vector::new(f(0), f(1), f(2))
        }).collect(),
        Some(Value::Array(a)) => a.iter().map(|p| vec3(Some(p))).collect(),
        _ => Vec::new(),
    }
}

/// Triangles kept as `{ m_nIndex = [a, b, c] }`s, or packed as ints in a blob.
fn triangles(v: Option<&Value>) -> Vec<[u32; 3]> {
    match v {
        Some(Value::Blob(b)) => b.chunks_exact(12).map(|c| core::array::from_fn(|i| u32::from_le_bytes(c[i * 4..i * 4 + 4].try_into().unwrap()))).collect(),
        Some(Value::Array(a)) => a.iter().filter_map(|t| {
            let f = t.get("m_nIndex")?.as_array().iter().filter_map(Value::as_i64).collect::<Vec<_>>();
            (f.len() == 3).then(|| [f[0] as u32, f[1] as u32, f[2] as u32])
        }).collect(),
        _ => Vec::new(),
    }
}

/// A bind pose: a 3x4 matrix (rows of rotation and translation) as twelve
/// numbers, or as three rows of four.
fn bind_pose(v: &Value) -> Pose {
    let f: Vec<f32> = match v {
        Value::Array(rows) if rows.iter().all(|r| matches!(r, Value::Array(_))) => rows.iter().flat_map(Value::floats).collect(),
        _ => v.floats(),
    };
    if f.len() < 12 { return Pose::IDENTITY; }
    let m = rapier3d::math::glamx::Mat3::from_cols(Vector::new(f[0], f[4], f[8]), Vector::new(f[1], f[5], f[9]), Vector::new(f[2], f[6], f[10]));
    Pose::from_parts(Vector::new(f[3], f[7], f[11]), rapier3d::math::Rotation::from_mat3(&m).normalize())
}

/// A shape description's surface and collision attribute: which of its
/// model's each is, where managed reads them (`m_nSurfacePropertyIndex`,
/// `m_nCollisionAttributeIndex`).
fn surface_of(ptr: usize, desc: &Value, (surface, attribute): (u32, u32)) -> usize {
    crate::state::set(ptr, surface, desc.i64("m_nSurfacePropertyIndex") as u32);
    crate::state::set(ptr, attribute, desc.i64("m_nCollisionAttributeIndex") as u32);
    ptr
}

/// VPhysXAggregateData_t as the objects a built model's physics is.
fn physics(agg: &Value) -> usize {
    use crate::slots::*;
    const SPHERE: (u32, u32) = (PROP__RnSphereDesc_t_m_nSurfacePropertyIndex, PROP__RnSphereDesc_t_m_nCollisionAttributeIndex);
    const CAPSULE: (u32, u32) = (PROP__RnCapsuleDesc_t_m_nSurfacePropertyIndex, PROP__RnCapsuleDesc_t_m_nCollisionAttributeIndex);
    const HULL: (u32, u32) = (PROP__RnHullDesc_t_m_nSurfacePropertyIndex, PROP__RnHullDesc_t_m_nCollisionAttributeIndex);
    const MESH: (u32, u32) = (PROP__RnMeshDesc_t_m_nSurfacePropertyIndex, PROP__RnMeshDesc_t_m_nCollisionAttributeIndex);
    let mut parts = Vec::new();
    for p in agg.get("m_parts").map(Value::as_array).unwrap_or(&[]) {
        let shape = p.get("m_rnShape");
        let list = |name: &str| shape.and_then(|s| s.get(name)).map(Value::as_array).unwrap_or(&[]).to_vec();
        let mut part = Part {
            mass: p.f32("m_flMass"),
            inertia_scale: p.get("m_flInertiaScale").and_then(Value::as_f64).map(|f| f as f32).unwrap_or(1.0),
            linear_damping: p.f32("m_flLinearDamping"),
            angular_damping: p.f32("m_flAngularDamping"),
            flags: p.i64("m_nFlags") as u32,
            override_mass_center: p.i64("m_bOverrideMassCenter") != 0,
            mass_center: vec3(p.get("m_vMassCenterOverride")),
            collision_attributes: shape.and_then(|s| s.get("m_CollisionAttributeIndices")).map(Value::as_array).unwrap_or(&[]).iter().filter_map(Value::as_i64).map(|i| i as u16).collect(),
            ..Default::default()
        };
        for s in list("m_spheres") {
            let sphere = s.get("m_Sphere");
            let o = Obj::Sphere(vec3(sphere.and_then(|x| x.get("m_vCenter"))), sphere.map(|x| x.f32("m_flRadius")).unwrap_or(0.0));
            part.spheres.push(surface_of(make(o), &s, SPHERE));
        }
        for c in list("m_capsules") {
            let cap = c.get("m_Capsule");
            let ends = cap.and_then(|x| x.get("m_vCenter")).map(Value::as_array).unwrap_or(&[]);
            let o = Obj::Capsule(vec3(ends.first()), vec3(ends.get(1)), cap.map(|x| x.f32("m_flRadius")).unwrap_or(0.0));
            part.capsules.push(surface_of(make(o), &c, CAPSULE));
        }
        for h in list("m_hulls") {
            let Some(hull) = h.get("m_Hull") else { continue };
            // explicit vertex indices (2023 on): the positions are apart
            let pts = if hull.get("m_VertexPositions").is_some() { points(hull.get("m_VertexPositions")) } else { points(hull.get("m_Vertices")) };
            if let Some(hull) = Hull::of(&pts) { part.hulls.push(surface_of(make(Obj::Hull(hull)), &h, HULL)); }
        }
        for m in list("m_meshes") {
            let Some(mesh) = m.get("m_Mesh") else { continue };
            let materials = mesh.get("m_Materials").map(Value::bytes).unwrap_or_default();
            let o = Obj::Mesh(Mesh { vertices: points(mesh.get("m_Vertices")), triangles: triangles(mesh.get("m_Triangles")), materials });
            part.meshes.push(surface_of(make(o), &m, MESH));
        }
        let ptr = make(Obj::Part(part));
        crate::state::set(ptr, PROP__VPhysXBodyPart_t_m_nCollisionAttributeIndex, p.i64("m_nCollisionAttributeIndex") as u16);
        parts.push(ptr);
    }
    let names: Vec<String> = agg.get("m_boneNames").map(Value::as_array).unwrap_or(&[]).iter().filter_map(|n| n.as_str().map(String::from)).collect();
    let poses: Vec<Pose> = agg.get("m_bindPose").map(Value::as_array).unwrap_or(&[]).iter().map(bind_pose).collect();
    let bones = names.into_iter().enumerate().map(|(i, n)| (n, poses.get(i).copied().unwrap_or(Pose::IDENTITY))).collect();
    let surface_hashes = agg.get("m_surfacePropertyHashes").map(Value::as_array).unwrap_or(&[]).iter().filter_map(Value::as_i64).map(|h| h as u32).collect();
    let attributes = agg.get("m_collisionAttributes").map(Value::as_array).unwrap_or(&[]).iter()
        .map(|a| a.get("m_PhysicsTagStrings").map(Value::as_array).unwrap_or(&[]).iter().filter_map(|t| t.as_str()).map(cs).collect())
        .collect();
    make(Obj::Bodies(Bodies { parts, bones, surface_hashes, attributes, ..Default::default() }))
}

fn cs(s: &str) -> std::ffi::CString {
    std::ffi::CString::new(s.replace('\0', "")).unwrap_or_default()
}

/// A physics resource of its own (`maps/x/world_physics.vphys`, a map's
/// collision): its physics container, read once (0: none to be read).
pub fn load_physics(name: &str) -> usize {
    static LOADED: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();
    let key = crate::fs::normal(name.trim_end_matches("_c"));
    let loaded = LOADED.get_or_init(Default::default);
    if let Some(&p) = loaded.lock().unwrap().get(&key) { return p; }
    let Some(bytes) = crate::fs::read_compiled(&key) else { return 0 };
    let p = match crate::assets::resource::Resource::parse(bytes).map(|r| r.kv3("DATA")) {
        Ok(Some(Ok(v))) => physics(&v),
        _ => { crate::trace::note(&format!("models: {name}: no collision to read")); return 0 }
    };
    loaded.lock().unwrap().insert(key, p);
    p
}

/// A planar polygon (convex or not, wound either way) as triangles: indices
/// into its points, three to a triangle. Ears are clipped in the plane the
/// polygon faces most nearly (its Newell normal's largest axis dropped).
pub fn triangulate(points: &[Vector]) -> Vec<u32> {
    let n = points.len();
    if n < 3 { return Vec::new(); }
    let mut normal = Vector::ZERO;
    for i in 0..n {
        let (a, b) = (points[i], points[(i + 1) % n]);
        normal += Vector::new((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y));
    }
    let abs = normal.abs();
    let (u, v, sign) = if abs.x >= abs.y && abs.x >= abs.z {
        (1, 2, normal.x)
    } else if abs.y >= abs.z {
        (2, 0, normal.y)
    } else {
        (0, 1, normal.z)
    };
    let flat: Vec<(f32, f32)> = points.iter().map(|p| (p[u], p[v])).collect();
    // counter-clockwise in the projection when the normal points along the dropped axis
    let ccw = sign >= 0.0;
    let cross = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let convex = |a, b, c| if ccw { cross(a, b, c) > 0.0 } else { cross(a, b, c) < 0.0 };
    let inside = |p: (f32, f32), a, b, c| {
        let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
        let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
        let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
        !(neg && pos)
    };
    let mut left: Vec<usize> = (0..n).collect();
    let mut out = Vec::with_capacity((n - 2) * 3);
    let mut guard = 0;
    while left.len() > 3 && guard < n * n {
        guard += 1;
        let m = left.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
            let (a, b, c) = (flat[ia], flat[ib], flat[ic]);
            if !convex(a, b, c) { continue; }
            if left.iter().any(|&k| k != ia && k != ib && k != ic && inside(flat[k], a, b, c)) { continue; }
            out.extend([ia as u32, ib as u32, ic as u32]);
            left.remove(i);
            clipped = true;
            break;
        }
        if !clipped { break; }
    }
    // what's left (a triangle, or a degenerate run): as a fan
    for i in 1..left.len().saturating_sub(1) {
        out.extend([left[0] as u32, left[i] as u32, left[i + 1] as u32]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polygons_triangulate_whichever_way_they_face_or_wind() {
        // a square in z, wound both ways: two triangles covering it
        let sq = [Vector::new(0.0, 0.0, 5.0), Vector::new(10.0, 0.0, 5.0), Vector::new(10.0, 10.0, 5.0), Vector::new(0.0, 10.0, 5.0)];
        let area = |pts: &[Vector], t: &[u32]| -> f32 {
            t.chunks(3).map(|c| (pts[c[1] as usize] - pts[c[0] as usize]).cross(pts[c[2] as usize] - pts[c[0] as usize]).length() / 2.0).sum()
        };
        let t = triangulate(&sq);
        assert_eq!(t.len(), 6);
        assert!((area(&sq, &t) - 100.0).abs() < 1e-3);
        let mut rev = sq;
        rev.reverse();
        assert!((area(&rev, &triangulate(&rev)) - 100.0).abs() < 1e-3);
        // an L in a wall (facing y): concave, six corners, four triangles, area 75
        let l = [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (5.0, 5.0), (5.0, 10.0), (0.0, 10.0)].map(|(x, z)| Vector::new(x, 3.0, z));
        let t = triangulate(&l);
        assert_eq!(t.len(), 12);
        assert!((area(&l, &t) - 75.0).abs() < 1e-3, "{}", area(&l, &t));
    }

    #[test]
    fn a_hull_of_a_cube_has_its_eight_corners() {
        let mut points = Vec::new();
        for i in 0..8 {
            points.push(Vector::new((i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32) * 10.0);
        }
        points.push(Vector::splat(5.0)); // inside: not a vertex
        let h = Hull::of(&points).unwrap();
        assert_eq!(h.points.len(), 8);
        // a cube's faces split into triangles: its 12 edges and a diagonal on each of its 6 faces
        assert_eq!(h.edges.len(), 18);
        assert_eq!(h.bounds(), (Vector::ZERO, Vector::splat(10.0)));
        assert!(Hull::of(&points[..3]).is_none());
    }

    #[test]
    fn a_downloaded_model_has_its_collision() {
        // s&box's own download cache, if this machine has one: Facepunch's
        // content, read where it lies, never copied here
        let Ok(dir) = std::env::var("ENGINE2_SAMPLE_ASSETS") else { return };
        let dir = std::path::Path::new(&dir).join("models/props/washing_machine");
        let Some(file) = std::fs::read_dir(&dir).ok().and_then(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).find(|p| p.to_string_lossy().ends_with(".vmdl_c") && p.to_string_lossy().contains("washing_machine."))) else { return };
        crate::fs::add_link("models/props/washing_machine/washing_machine.vmdl_c", file.to_str().unwrap());
        let m = load("models/props/washing_machine/washing_machine.vmdl");
        assert_eq!(load("Models/Props/Washing_Machine/washing_machine.vmdl"), m, "loaded once");
        let mut all = models();
        let physics = all.physics_of(m);
        let parts = all.bodies(physics).unwrap().parts.clone();
        assert_eq!(parts.len(), 1);
        let part = all.part(parts[0]).unwrap().clone();
        assert_eq!(part.mass, 80.0);
        assert!(!part.hulls.is_empty());
        let (lo, hi) = part.hulls.iter().map(|&h| all.hull(h).unwrap().bounds()).fold((Vector::splat(f32::MAX), Vector::splat(f32::MIN)), |(a, b), (c, d)| (a.min(c), b.max(d)));
        // a washing machine: about 30 wide, 28 deep, 40 tall
        assert!((hi - lo).z > 30.0 && (hi - lo).x > 20.0, "{lo:?} {hi:?}");
    }

    #[test]
    fn a_model_names_its_materials_as_managed_indexes_them() {
        // the first compiled model with materials in the content folders (ENGINE2_CONTENT), if any
        let Ok(roots) = std::env::var("ENGINE2_CONTENT") else { return };
        fn find(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() { find(&p, out) } else if p.to_string_lossy().ends_with(".vmdl_c") { out.push(p) }
            }
        }
        let mut files = Vec::new();
        for root in roots.split(':') { find(std::path::Path::new(root), &mut files); }
        for path in files.iter().take(40) {
            let root = roots.split(':').find(|r| path.starts_with(r)).unwrap();
            let name = path.strip_prefix(root).unwrap().to_string_lossy().trim_end_matches("_c").to_string();
            crate::fs::add_link(&format!("{name}_c"), path.to_str().unwrap());
            let m = load(&name);
            let Some(f) = file(m) else { continue };
            let Some(group) = f.group_materials.first().filter(|g| !g.is_empty()) else { continue };
            unsafe {
                assert_eq!(crate::impls::CModel_GetMaterialIndexCount(m), group.len() as i32, "{name}");
                for (i, want) in group.iter().enumerate() {
                    let got = crate::impls::CModel_GetMaterialByIndex(m, i as i32);
                    assert_ne!(got, 0, "{name} material {i}");
                    assert_eq!(crate::camera::material_name(got).as_deref(), Some(want.as_str()), "{name} material {i}");
                    assert_eq!(crate::impls::CModel_GetMaterialInGroup(m, 0, i as i32), got, "one object a material");
                }
                assert_eq!(crate::impls::CModel_GetMaterialByIndex(m, group.len() as i32), 0, "past the end: none");
                // a draw call's material is one of the model's
                let drawn = crate::impls::CModel_GetMaterial(m, 0, 0, 0);
                if drawn != 0 { assert!(group.iter().any(|g| crate::fs::normal(g) == crate::fs::normal(&crate::camera::material_name(drawn).unwrap()))); }
            }
            eprintln!("{name}: {} materials ({})", group.len(), group.join(", "));
            return;
        }
        eprintln!("no model with materials found: skipped");
    }

    #[test]
    fn a_model_keeps_its_bodies_after_its_builder_lets_go() {
        let builder = make(Obj::Builder { physics: 0 });
        let bodies = new_bodies(2, 0);
        if let Some(Obj::Builder { physics }) = models().objs.get_mut(&builder) { *physics = bodies; }
        let model = build(builder);
        let physics = models().physics_of(model);
        assert_ne!(physics, bodies, "a copy of its own");
        assert_eq!(models().bodies(physics).unwrap().parts.len(), 2);
    }
}
