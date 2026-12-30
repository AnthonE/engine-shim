//! What an animation graph plays: a skeleton (`.skel`) and the clips made
//! on it (`.anim`), read from s&box's compiled form (its tests, MIT, write
//! one: Tests/Sandbox.Test.Integration/Resources/CompiledAnimationBoundsTests.cs)
//! or built by managed (SkeletonBuilder, ClipBuilder).
use std::collections::HashMap;
use std::sync::Arc;

use rapier3d::math::{Rotation, Vector};

use crate::animation::Xf;
use crate::assets::kv3::Value;
use crate::string_token;

/// A set of bone weights a skeleton names, each bone's its own.
#[derive(Clone, Default)]
pub struct Mask {
    pub name: String,
    pub id: u32,
    pub bones: Vec<f32>,
    /// the float channels', in the skeleton's order
    pub channels: Vec<f32>,
}

#[derive(Clone, Default)]
pub struct Skeleton {
    pub name: String,
    pub bones: Vec<String>,
    pub ids: Vec<u32>,
    pub parents: Vec<i32>,
    /// the reference pose, in each bone's parent's space and in the model's
    pub reference: Vec<Xf>,
    pub model: Vec<Xf>,
    pub low_lod: usize,
    pub prop: bool,
    pub masks: Vec<Mask>,
    /// float channels: the set's name and the channel's, sets in order
    pub channels: Vec<(String, String)>,
}

/// Poses in each bone's parent's space, as poses in the model's.
pub fn to_model(parents: &[i32], local: &[Xf]) -> Vec<Xf> {
    let mut out: Vec<Xf> = Vec::with_capacity(local.len());
    for (i, x) in local.iter().enumerate() {
        out.push(match parents[i] { p if p >= 0 => out[p as usize].to_world(x), _ => *x });
    }
    out
}
pub fn to_local(parents: &[i32], model: &[Xf]) -> Vec<Xf> {
    model.iter().enumerate().map(|(i, x)| match parents[i] { p if p >= 0 => model[p as usize].to_local(x), _ => *x }).collect()
}

/// A transform as compiled animation data has it: place, scale, turn.
fn transform(v: &Value) -> Option<Xf> {
    let f = v.floats();
    if f.len() < 8 || f.iter().any(|x| !x.is_finite()) { return None; }
    Some(Xf { pos: Vector::new(f[0], f[1], f[2]), rot: unit(Rotation::from_xyzw(f[4], f[5], f[6], f[7])), scale: Vector::splat(f[3]) })
}
fn unit(q: Rotation) -> Rotation { if q.length_squared() > 1e-12 { q.normalize() } else { Rotation::IDENTITY } }
pub fn transform_value(x: &Xf) -> Value {
    Value::Array([x.pos.x, x.pos.y, x.pos.z, x.scale.x, x.rot.x, x.rot.y, x.rot.z, x.rot.w].iter().map(|&f| Value::Double(f as f64)).collect())
}
fn texts(v: Option<&Value>) -> Vec<String> {
    v.map(Value::as_array).unwrap_or(&[]).iter().filter_map(|x| x.as_str().map(String::from)).collect()
}
/// A name as a hash, no name as none.
pub fn id_of(name: &str) -> u32 { if name.is_empty() { 0 } else { string_token(name) } }

/// Weights for every bone from those given for some: one between two that
/// have theirs is between them, any other is its nearest such ancestor's.
fn feathered(parents: &[i32], given: &[Option<f32>]) -> Vec<f32> {
    let mut w: Vec<Option<f32>> = given.to_vec();
    for i in 0..parents.len() {
        let Some(end) = given[i] else { continue };
        let (mut run, mut p) = (Vec::new(), parents[i]);
        while p >= 0 && given[p as usize].is_none() { run.push(p as usize); p = parents[p as usize]; }
        if p < 0 { continue; }
        let start = given[p as usize].unwrap();
        for (k, &b) in run.iter().enumerate() {
            if w[b].is_none() { w[b] = Some(end + (start - end) * (k + 1) as f32 / (run.len() + 1) as f32); }
        }
    }
    let mut out = vec![0.0; parents.len()];
    for i in 0..parents.len() {
        out[i] = w[i].unwrap_or(if parents[i] >= 0 { out[parents[i] as usize] } else { 0.0 });
    }
    out
}

impl Skeleton {
    /// The skeleton these bones make; None if a bone doesn't follow its parent.
    pub fn new(name: &str, bones: Vec<String>, parents: Vec<i32>, reference: Vec<Xf>, channels: Vec<(String, String)>) -> Option<Skeleton> {
        let n = bones.len();
        if n == 0 || parents.len() != n || reference.len() != n || parents[0] != -1 { return None; }
        if parents.iter().enumerate().any(|(i, &p)| p < -1 || p >= i as i32) { return None; }
        let ids = bones.iter().map(|b| id_of(b)).collect();
        let model = to_model(&parents, &reference);
        Some(Skeleton { name: name.to_string(), bones, ids, parents, reference, model, low_lod: n, prop: false, masks: Vec::new(), channels })
    }

    pub fn bone(&self, id: u32) -> Option<usize> { if id == 0 { None } else { self.ids.iter().position(|&b| b == id) } }
    pub fn channel(&self, set: u32, channel: u32) -> Option<usize> {
        self.channels.iter().position(|(s, c)| id_of(s) == set && id_of(c) == channel)
    }

    /// `given`: what's named (a bone, or a float channel) and its weight.
    pub fn add_mask(&mut self, name: &str, given: &HashMap<u32, f32>, others: f32) {
        let bones: Vec<Option<f32>> = self.ids.iter().map(|b| given.get(b).copied()).collect();
        self.masks.push(Mask {
            name: name.to_string(), id: id_of(name), bones: feathered(&self.parents, &bones),
            channels: self.channels.iter().map(|(_, c)| given.get(&id_of(c)).copied().unwrap_or(others)).collect(),
        });
    }

    pub fn read(name: &str, v: &Value) -> Option<Skeleton> {
        let reference = v.get("m_parentSpaceReferencePose")?.as_array().iter().map(transform).collect::<Option<Vec<_>>>()?;
        let parents = v.get("m_parentIndices")?.as_array().iter().filter_map(Value::as_i64).map(|p| p as i32).collect();
        let mut channels = Vec::new();
        for set in v.get("m_floatChannelSets").map(Value::as_array).unwrap_or(&[]) {
            let of = set.get("m_ID").and_then(Value::as_str).unwrap_or("");
            channels.extend(texts(set.get("m_channelIDs")).into_iter().map(|c| (of.to_string(), c)));
        }
        let mut s = Skeleton::new(name, texts(v.get("m_boneIDs")), parents, reference, channels)?;
        if let Some(n) = v.get("m_numBonesToSampleAtLowLOD").and_then(Value::as_i64) { if n > 0 { s.low_lod = (n as usize).min(s.bones.len()); } }
        s.prop = v.get("m_bIsPropSkeleton").and_then(Value::as_i64).unwrap_or(0) != 0;
        for m in v.get("m_maskDefinitions").map(Value::as_array).unwrap_or(&[]) {
            let Some(w) = m.get("m_primaryWeightList") else { continue };
            let given = texts(w.get("m_boneIDs")).iter().map(|b| id_of(b)).zip(w.get("m_weights").map(Value::floats).unwrap_or_default()).collect();
            s.add_mask(m.get("m_ID").and_then(Value::as_str).unwrap_or(""), &given, w.get("m_defaultFloatChannelWeight").and_then(Value::as_f64).unwrap_or(1.0) as f32);
        }
        Some(s)
    }
}

/// A pose: each bone in its parent's space, and the float channels.
#[derive(Clone, Default)]
pub struct Pose {
    pub bones: Vec<Xf>,
    pub channels: Vec<f32>,
    /// what's added to another pose, not a pose: nothing is no move, no turn
    /// and a scale of 0
    pub additive: bool,
}

pub const NOTHING: Xf = Xf { pos: Vector::ZERO, rot: Rotation::IDENTITY, scale: Vector::ZERO };

pub fn mix(a: &Xf, b: &Xf, t: f32) -> Xf {
    Xf { pos: a.pos + (b.pos - a.pos) * t, rot: a.rot.slerp(b.rot, t), scale: a.scale + (b.scale - a.scale) * t }
}

/// Something a clip says at a time of it (0 to 1), for as long.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipEvent {
    pub start: f32,
    pub duration: f32,
    pub name: std::ffi::CString,
    pub data: Value,
}

#[derive(Clone, Default)]
pub struct Clip {
    pub name: String,
    pub skeleton_name: String,
    pub skeleton: Option<Arc<Skeleton>>,
    pub frames: usize,
    pub duration: f32,
    pub additive: bool,
    pub hold: bool,
    /// each frame's bones, and its float channels (the skeleton's, in order;
    /// NaN where the clip says nothing of one)
    pub bones: Vec<Vec<Xf>>,
    pub channels: Vec<Vec<f32>>,
    /// where the root has gone by each frame
    pub root: Vec<Xf>,
    pub sync: Vec<(u32, f32)>,
    pub events: Vec<ClipEvent>,
}

/// A turn in 48 bits: three of its parts in 15 bits each, which was left out
/// (the largest, taken as positive) in the first two's spare bits.
pub fn unpack_turn(a: u16, b: u16, c: u16) -> Rotation {
    const LEAST: f32 = -core::f32::consts::FRAC_1_SQRT_2;
    const STEP: f32 = core::f32::consts::SQRT_2 / 0x7FFF as f32;
    let part = |x: u16| (x & 0x7FFF) as f32 * STEP + LEAST;
    let (x, y, z) = (part(a), part(b), part(c));
    let w = (1.0 - (x * x + y * y + z * z)).max(0.0).sqrt();
    let q = match (a >> 14 & 2) | (b >> 15) {
        0 => Rotation::from_xyzw(w, x, y, z),
        1 => Rotation::from_xyzw(x, w, y, z),
        2 => Rotation::from_xyzw(x, y, w, z),
        _ => Rotation::from_xyzw(x, y, z, w),
    };
    unit(q)
}

fn range(v: Option<&Value>) -> (f32, f32) { v.map_or((0.0, 0.0), |r| (r.f32("m_flRangeStart"), r.f32("m_flRangeLength"))) }

impl Clip {
    pub fn fps(&self) -> f32 { if self.duration > 0.0 { (self.frames - 1) as f32 / self.duration } else { 0.0 } }
    /// It was made for its skeleton, and has all its bones.
    pub fn bound(&self) -> bool { self.skeleton.as_ref().is_some_and(|s| self.bones.first().is_some_and(|f| f.len() == s.bones.len())) }

    /// The frames a time (0 to 1) is between, and how far from one to the other.
    fn at(&self, t: f32, of: usize) -> (usize, usize, f32) {
        let f = (t.clamp(0.0, 1.0) * (of.max(1) - 1) as f32).max(0.0);
        let a = (f as usize).min(of.max(1) - 1);
        let b = (a + 1).min(of.max(1) - 1);
        (a, b, if self.hold { 0.0 } else { f - a as f32 })
    }

    pub fn bone(&self, t: f32, i: usize) -> Option<Xf> {
        let (a, b, f) = self.at(t, self.bones.len());
        Some(mix(self.bones.get(a)?.get(i)?, self.bones.get(b)?.get(i)?, f))
    }

    pub fn sample(&self, t: f32) -> Pose {
        let (a, b, f) = self.at(t, self.bones.len());
        let bones = match (self.bones.get(a), self.bones.get(b)) { (Some(x), Some(y)) => x.iter().zip(y).map(|(x, y)| mix(x, y, f)).collect(), _ => Vec::new() };
        let (a, b, f) = self.at(t, self.channels.len());
        let channels = match (self.channels.get(a), self.channels.get(b)) { (Some(x), Some(y)) => x.iter().zip(y).map(|(x, y)| { let v = x + (y - x) * f; if v.is_nan() { 0.0 } else { v } }).collect(), _ => Vec::new() };
        Pose { bones, channels, additive: self.additive }
    }

    pub fn channel(&self, t: f32, i: usize) -> Option<f32> {
        let (a, b, f) = self.at(t, self.channels.len());
        let (x, y) = (*self.channels.get(a)?.get(i)?, *self.channels.get(b)?.get(i)?);
        let v = x + (y - x) * f;
        (!v.is_nan()).then_some(v)
    }

    pub fn root_at(&self, t: f32) -> Xf {
        let (a, b, f) = self.at(t, self.root.len());
        match (self.root.get(a), self.root.get(b)) { (Some(x), Some(y)) => mix(x, y, f), _ => Xf::IDENTITY }
    }
    /// How far the root goes from one time to another, neither past an end.
    pub fn moved(&self, from: f32, to: f32) -> Xf {
        if self.root.len() < 2 { return Xf::IDENTITY; }
        self.root_at(from).to_local(&self.root_at(to))
    }
    /// How fast its root goes, all of it told.
    pub fn speed(&self) -> f32 {
        if self.duration <= 0.0 { return 0.0; }
        self.root.windows(2).map(|w| (w[1].pos - w[0].pos).length()).sum::<f32>() / self.duration
    }

    /// `find`: the skeleton a clip names.
    pub fn read(name: &str, v: &Value, find: impl Fn(&Value) -> Option<Arc<Skeleton>>) -> Option<Clip> {
        let frames = v.get("m_nNumFrames")?.as_i64().filter(|n| (1..=1 << 20).contains(n))? as usize;
        let words = |name: &str| -> Vec<u32> {
            match v.get(name) {
                Some(Value::Blob(b)) => b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as u32).collect(),
                Some(a) => a.as_array().iter().filter_map(Value::as_i64).map(|x| x as u32).collect(),
                None => Vec::new(),
            }
        };
        let (data, offsets) = (words("m_compressedPoseData"), v.get("m_compressedPoseOffsets").map(Value::as_array).unwrap_or(&[]).iter().filter_map(Value::as_i64).collect::<Vec<_>>());
        struct Track { turn: Option<Rotation>, place: [(f32, f32); 3], still: bool, scale: (f32, f32), same: bool, at: i64 }
        let yes = |t: &Value, k: &str| t.get(k).and_then(Value::as_i64).unwrap_or(0) != 0;
        let tracks: Vec<Track> = v.get("m_trackCompressionSettings").map(Value::as_array).unwrap_or(&[]).iter().map(|t| Track {
            turn: yes(t, "m_bIsRotationStatic").then(|| t.get("m_constantRotation").map(Value::floats).filter(|f| f.len() == 4).map_or(Rotation::IDENTITY, |f| unit(Rotation::from_xyzw(f[0], f[1], f[2], f[3])))),
            place: [range(t.get("m_translationRangeX")), range(t.get("m_translationRangeY")), range(t.get("m_translationRangeZ"))],
            still: yes(t, "m_bIsTranslationStatic"), scale: range(t.get("m_scaleRange")), same: yes(t, "m_bIsScaleStatic"), at: t.i64("m_nTrackReadOffset"),
        }).collect();
        let skeleton_ref = v.get("m_skeleton");
        let skeleton = skeleton_ref.and_then(find);
        let part = |x: u32, r: (f32, f32)| r.0 + x as f32 / 65535.0 * r.1;

        let mut bones = Vec::with_capacity(frames);
        for f in 0..frames {
            let start = *offsets.get(f).or(offsets.first())?;
            let mut frame = Vec::with_capacity(tracks.len());
            for t in &tracks {
                let mut at = start + t.at;
                // what's outside its data isn't a clip
                let mut take = || { let x = usize::try_from(at).ok().and_then(|i| data.get(i)).copied(); at += 1; x };
                let rot = match t.turn { Some(q) => q, None => unpack_turn(take()? as u16, take()? as u16, take()? as u16) };
                let pos = if t.still { Vector::new(t.place[0].0, t.place[1].0, t.place[2].0) } else { Vector::new(part(take()?, t.place[0]), part(take()?, t.place[1]), part(take()?, t.place[2])) };
                let scale = if t.same { t.scale.0 } else { part(take()?, t.scale) };
                frame.push(Xf { pos, rot, scale: Vector::splat(scale) });
            }
            bones.push(frame);
        }

        // float channels, a set at a time; a set that isn't as wide as the skeleton's isn't read
        let mut channels = Vec::new();
        if let Some(s) = &skeleton {
            for set in v.get("m_floatChannelData").map(Value::as_array).unwrap_or(&[]) {
                let id = set.get("m_setID").and_then(Value::as_str).map_or(0, id_of);
                let of: Vec<usize> = s.channels.iter().enumerate().filter(|(_, c)| id_of(&c.0) == id).map(|(i, _)| i).collect();
                let settings = set.get("m_channelSettings").map(Value::as_array).unwrap_or(&[]);
                let (data, offsets) = (set.get("m_compressedData").map(Value::as_array).unwrap_or(&[]), set.get("m_compressedOffsets").map(Value::as_array).unwrap_or(&[]));
                if offsets.len() < frames { return None; }
                if channels.is_empty() { channels = vec![vec![f32::NAN; s.channels.len()]; frames]; }
                let wide = settings.len() == of.len();
                for (f, row) in channels.iter_mut().enumerate() {
                    let mut at = offsets[f].as_i64()?;
                    for (k, c) in settings.iter().enumerate() {
                        let r = range(c.get("m_range"));
                        let x = if yes(c, "m_bIsStatic") { r.0 } else { let x = part(usize::try_from(at).ok().and_then(|i| data.get(i))?.as_i64()? as u32, r); at += 1; x };
                        if wide { row[of[k]] = x; }
                    }
                }
            }
        }

        let root = match v.get("m_rootMotion").and_then(|r| r.get("m_transforms")) { Some(t) => t.as_array().iter().map(transform).collect::<Option<Vec<_>>>()?, None => Vec::new() };
        let sync = v.get("m_syncTrack").and_then(|t| t.get("m_syncEvents")).map(Value::as_array).unwrap_or(&[]).iter()
            .map(|e| (e.get("m_ID").and_then(Value::as_str).map_or(0, id_of), e.get("m_startTime").map_or(0.0, |t| t.as_f64().unwrap_or_else(|| t.f32("m_flValue") as f64) as f32))).collect();
        let events = v.get("m_events").map(Value::as_array).unwrap_or(&[]).iter().filter_map(|e| Some(ClipEvent {
            start: e.f32("m_flStartTime"), duration: e.f32("m_flDuration"),
            name: std::ffi::CString::new(e.get("m_name")?.as_str()?.replace('\0', "")).ok()?, data: e.get("m_data").cloned().unwrap_or(Value::Null),
        })).collect();
        let skeleton_name = match skeleton_ref { Some(Value::String(s)) => s.clone(), Some(o) => o.get("Path").or(o.get("path")).and_then(Value::as_str).unwrap_or("").to_string(), None => String::new() };
        Some(Clip {
            name: name.to_string(), skeleton_name, skeleton, frames, duration: v.f32("m_flDuration").max(0.0), additive: yes(v, "m_bIsAdditive"), hold: yes(v, "m_bDisableInterpolation"),
            bones, channels, root, sync, events,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(s: &str) -> Value { crate::anim2::from_json(&serde_json::from_str(s).unwrap()) }

    fn skeleton(parents: &[i32]) -> Option<Skeleton> {
        let names: Vec<String> = (0..parents.len()).map(|i| format!("\"bone{i}\"")).collect();
        let poses = vec!["[0,0,0,1,0,0,0,1]"; parents.len()].join(",");
        Skeleton::read("s", &json(&format!("{{\"m_boneIDs\":[{}],\"m_parentIndices\":{parents:?},\"m_parentSpaceReferencePose\":[{poses}],\"m_floatChannelSets\":[{{\"m_ID\":\"weights\",\"m_channelIDs\":[\"left\"]}}]}}", names.join(","))))
    }

    // s&box's CompiledAnimationBoundsTests, its data and what it expects
    const CLIP: &str = r#"{"m_skeleton":"s","m_nNumFrames":2,"m_flDuration":1,"m_compressedPoseData":[10,20,30,40,50,60],"m_compressedPoseOffsets":[0,3],
        "m_rootMotion":{"m_nNumFrames":2,"m_transforms":[[0,0,0,1,0,0,0,1]]},"m_trackCompressionSettings":[
        {"m_bIsRotationStatic":true,"m_bIsTranslationStatic":true,"m_bIsScaleStatic":true,"m_translationRangeX":{"m_flRangeStart":7,"m_flRangeLength":0.1},"m_scaleRange":{"m_flRangeStart":1,"m_flRangeLength":0.1}},
        {"m_bIsRotationStatic":true,"m_bIsTranslationStatic":false,"m_bIsScaleStatic":true,"m_translationRangeX":{"m_flRangeStart":0,"m_flRangeLength":65535},"m_translationRangeY":{"m_flRangeStart":0,"m_flRangeLength":65535},"m_translationRangeZ":{"m_flRangeStart":0,"m_flRangeLength":65535},"m_scaleRange":{"m_flRangeStart":1,"m_flRangeLength":0.1},"m_nTrackReadOffset":0}],
        "m_floatChannelData":[{"m_setID":"weights","m_channelSettings":[{"m_range":{"m_flRangeStart":5,"m_flRangeLength":0.1},"m_bIsStatic":true}],"m_compressedData":[],"m_compressedOffsets":[0,0]}]}"#;
    fn clip(text: &str) -> Option<Clip> { let s = Arc::new(skeleton(&[-1, 0]).unwrap()); Clip::read("c", &json(text), |_| Some(s.clone())) }

    #[test]
    fn a_bone_follows_its_parent() {
        assert_eq!(skeleton(&[-1, 0, 1, 1]).unwrap().bones.len(), 4);
        for bad in [&[-1, 7][..], &[-1, 2, 1], &[-1, 1], &[-1, -2], &[0, 0]] { assert!(skeleton(bad).is_none(), "{bad:?}"); }
    }

    #[test]
    fn a_compiled_clip_samples() {
        let c = clip(CLIP).unwrap();
        assert!(c.bound());
        assert_eq!(c.bone(0.0, 0).unwrap().pos.x, 7.0);
        assert_eq!(c.bone(0.0, 1).unwrap().pos, Vector::new(10.0, 20.0, 30.0));
        assert_eq!(c.bone(1.0, 1).unwrap().pos, Vector::new(40.0, 50.0, 60.0));
        assert_eq!(c.channel(0.0, 0), Some(5.0));
    }

    #[test]
    fn what_reads_past_its_data_is_no_clip() {
        for (from, to) in [("\"m_nTrackReadOffset\":0", "\"m_nTrackReadOffset\":4096"), ("\"m_nTrackReadOffset\":0", "\"m_nTrackReadOffset\":-4096"), ("[0,3]", "[0,4096]"),
            ("[10,20,30,40,50,60]", "[10,20,30,40]"), ("\"m_compressedOffsets\":[0,0]", "\"m_compressedOffsets\":[0]"), ("\"m_bIsStatic\":true}],\"m_compressedData\":[],\"m_compressedOffsets\":[0,0]", "\"m_bIsStatic\":false}],\"m_compressedData\":[1,2],\"m_compressedOffsets\":[0,4096]")] {
            assert!(CLIP.contains(from));
            assert!(clip(&CLIP.replace(from, to)).is_none(), "{to}");
        }
    }

    #[test]
    fn weights_feather_and_carry_down() {
        // a chain of five, the ends given; a branch off the second, none of its own
        assert_eq!(feathered(&[-1, 0, 1, 2, 3, 1], &[Some(0.0), None, None, None, Some(1.0), None]), [0.0, 0.25, 0.5, 0.75, 1.0, 0.25]);
        assert_eq!(feathered(&[-1, 0, -1], &[Some(1.0), None, None]), [1.0, 1.0, 0.0]);
    }

    #[test]
    fn a_turn_unpacks_as_the_content_tool_packs_it() {
        for q in [[0.1, -0.2, 0.3, 0.9], [0.9, 0.1, -0.2, 0.3], [-0.1, 0.95, 0.2, 0.0], [0.5, 0.5, -0.8, 0.1]] {
            let q = Rotation::from_xyzw(q[0], q[1], q[2], q[3]).normalize();
            let (a, b, c) = crate::anim2::pack_turn(q);
            assert!(unpack_turn(a, b, c).dot(q).abs() > 0.999_99, "{q:?}");
        }
    }
}
