//! What s&box's own tests expect of a graph running
//! (Tests/Sandbox.Test.Integration/Scene/SceneModelAnimationInstanceTests.cs
//! and Scene/Components/SkinnedModelRendererTests.cs, MIT), on a skeleton
//! made here in place of their citizen.
use std::sync::Arc;

use rapier3d::math::{Rotation, Vector};
use serde_json::{json, Value as Json};

use super::res::*;
use super::run::*;
use crate::animation::Xf;
use crate::string_token as id;

fn at(x: f32, y: f32, z: f32) -> Xf { Xf { pos: Vector::new(x, y, z), ..Xf::IDENTITY } }

fn body() -> Arc<Skeleton> {
    let bones = [("pelvis", -1, at(0.0, 0.0, 40.0)), ("spine", 0, at(0.0, 0.0, 15.0)), ("head", 1, at(2.0, 0.0, 12.0)), ("shoulder", 1, at(0.0, -6.0, 8.0)), ("elbow", 3, at(0.5, -11.0, 0.0)), ("hand", 4, at(0.0, -10.0, 0.0))];
    let mut s = Skeleton::new("body", bones.iter().map(|b| b.0.to_string()).collect(), bones.iter().map(|b| b.1).collect(), bones.iter().map(|b| b.2).collect(), vec![("curve".into(), "frame".into())]).unwrap();
    s.add_mask("arm", &[(id("spine"), 0.0), (id("shoulder"), 1.0)].into(), 0.0);
    Arc::new(s)
}
fn clip(s: &Arc<Skeleton>, frames: Vec<Vec<Xf>>, fps: f32) -> Arc<Clip> {
    let n = frames.len();
    Arc::new(super::builder::Frames { rig: Some(s.clone()), bones: frames, root: vec![Xf::IDENTITY; n], ..Default::default() }.finish("clip", "body", fps, false, false).unwrap())
}
/// The hand moved along x from where it is at rest.
fn hand(s: &Skeleton, x: f32) -> Vec<Xf> { let mut f = s.reference.clone(); f[5].pos.x += x; f }

/// A graph of these nodes, the last its root, its first `params` its parameters.
fn run(s: &Arc<Skeleton>, params: &[&str], nodes: Vec<Json>, clips: &[Arc<Clip>]) -> Instance {
    let v = super::from_json(&json!({ "m_skeleton": "", "m_animationSlots": vec![""; clips.len()], "m_graphDefinition": { "m_controlParameterIDs": params, "m_rootNodeIdx": nodes.len() - 1, "m_nodeDefinitions": nodes } }));
    let clips: Vec<_> = clips.iter().cloned().map(Some).collect();
    Instance::new(Arc::new(super::linked("test", &v, Some(s.clone()), &clips, &[]).unwrap()))
}
fn bone(i: &Instance, b: usize) -> Xf { to_model(&i.g.skeleton.as_ref().unwrap().parents, &i.pose.bones)[b] }
fn bool_parameter() -> Json { json!({"_class": "CControlParameterBoolNode", "m_defaultValue": false}) }
fn play(slot: usize) -> Json { json!({"_class": "CClipNode", "m_dataSlotIdx": slot, "m_allowLooping": true, "m_speedMultiplier": 1.0}) }
fn state(child: usize) -> Json { json!({"_class": "CStateNode", "m_childNodeIdx": child}) }

/// Two clips, each a state; from the first to the second when `go`.
fn two_states(time: f32, options: u32) -> Vec<Json> {
    vec![bool_parameter(), play(0), play(1), state(1), state(2), json!({"_class": "CTransitionNode", "m_targetStateNodeIdx": 4, "m_duration": time, "m_transitionOptions": options}),
        json!({"_class": "CStateMachineNode", "m_defaultStateIndex": 0, "m_stateDefinition": [
            {"m_stateNodeIdx": 3, "m_transitionDefinition": [{"m_targetStateIdx": 1, "m_conditionNodeIdx": 0, "m_transitionNodeIdx": 5}]}, {"m_stateNodeIdx": 4}]})]
}

#[test]
fn a_transition_includes_the_frame_it_starts_on() {
    let s = body();
    // two seconds each, so a sync event's part isn't its seconds
    let clips = [clip(&s, vec![hand(&s, 0.0); 2], 0.5), clip(&s, vec![hand(&s, 12.0); 2], 0.5)];
    for (time, options) in [(0.0, 0), (0.2, 0), (0.2, 1 << 2), (0.2, 1 << 1 | 1)] {
        let mut g = run(&s, &["go"], two_states(time, options), &clips);
        g.run(1.0 / 60.0, Xf::IDENTITY);
        let start = bone(&g, 5).pos;
        assert!(g.set(id("go"), Val::Bool(true)));
        for tick in 1..=13 {
            g.run(1.0 / 60.0, Xf::IDENTITY);
            let moved = (bone(&g, 5).pos - start).length();
            let want = if time == 0.0 { 12.0 } else { tick.min(12) as f32 };
            assert!((moved - want).abs() < 0.01, "tick {tick} of {time} ({options}): {moved}");
        }
    }
}

#[test]
fn a_clamped_blend_in_step_is_over_before_its_source() {
    let s = body();
    for lasts in [0.5, 2.0, 4.0] {
        let clips = [clip(&s, vec![hand(&s, 60.0), hand(&s, 0.0)], 0.5), clip(&s, vec![hand(&s, 0.0); 2], 1.0 / lasts)];
        let mut g = run(&s, &["go"], two_states(0.5, 1 << 1 | 1), &clips);
        for _ in 0..96 { g.run(1.0 / 60.0, Xf::IDENTITY); }
        let left = |g: &Instance| (bone(g, 5).pos - s.model[5].pos).length();
        let mut last = left(&g);
        assert!((last - 12.0).abs() < 0.01, "{last}");
        g.set(id("go"), Val::Bool(true));
        for i in 0..30 {
            g.run(1.0 / 60.0, Xf::IDENTITY);
            let now = left(&g);
            if i == 0 { assert!(now > 0.0 && now < last, "{now} after {last}"); }
            assert!(now <= last + 0.01, "{lasts}s, tick {i}: from {last} to {now}");
            last = now;
        }
        assert!(last < 0.01, "{last}");
    }
}

#[test]
fn played_backwards_a_clip_goes_back_past_its_start() {
    let s = body();
    let mut f = super::builder::Frames { rig: Some(s.clone()), ..Default::default() };
    for i in 0..11 { f.bones.push(s.reference.clone()); f.root.push(at(i as f32 * 10.0, 0.0, 0.0)); }
    f.channels.push((0, (0..11).map(|i| i as f32).collect()));
    f.events.push(ClipEvent { start: 0.5, duration: 0.0, name: c"AE".into(), data: crate::assets::kv3::Value::Null });
    let clips = [Arc::new(f.finish("c", "body", 30.0, false, false).unwrap())];
    let back = json!({"_class": "CConstBoolNode", "m_value": true});
    let reversed = json!({"_class": "CClipNode", "m_dataSlotIdx": 0, "m_allowLooping": true, "m_playInReverseValueNodeIdx": 0, "m_speedMultiplier": 1.0});
    let half = json!({"_class": "CConstFloatNode", "m_value": 0.5});
    let blend = json!({"_class": "CBlend1DNode", "m_parameterValueNodeIdx": 0, "m_sourceNodeIndices": [1, 2], "m_allowLooping": true, "m_blendRanges": [{"m_inputIdx0": 0, "m_inputIdx1": 1, "m_paramRangeStart": 0, "m_paramRangeEnd": 1}]});
    for (kind, nodes) in [("clip", vec![play(0)]), ("blend", vec![half, play(0), play(0), blend]), ("reversed", vec![back, reversed])] {
        let (root, sign) = (nodes.len() - 1, if kind == "reversed" { -1.0 } else { 1.0 });
        let mut g = run(&s, &[], nodes, &clips);
        for (dt, time, moved, events) in [(0.1, 0.3, 30.0, 0), (-0.04, 0.18, -12.0, 0), (-0.04, 0.06, -12.0, 0), (-0.04, 0.94, -12.0, 0), (-0.04, 0.82, -12.0, 0), (-0.04, 0.70, -12.0, 0), (-0.04, 0.58, -12.0, 0), (-0.04, 0.46, -12.0, 1), (0.04, 0.58, 12.0, 1)] {
            g.run(dt, Xf::IDENTITY);
            let now = g.st[root].time;
            assert!((now - time).abs() < 0.001, "{kind}: at {now}, not {time}");
            let want = clips[0].channel(if sign < 0.0 { 1.0 - time } else { time }, 0).unwrap();
            assert!((g.pose.channels[0] - want).abs() < 0.02, "{kind} at {time}: {} not {want}", g.pose.channels[0]);
            assert!((g.root.pos.x - moved * sign).abs() < 0.1, "{kind} at {time}: moved {}", g.root.pos.x);
            assert_eq!(g.loud().count(), events, "{kind} at {time}");
        }
    }
}

#[test]
fn a_hand_reaches_its_target_and_what_is_put_on_it() {
    let s = body();
    let target = Xf { pos: s.model[3].pos + Vector::new(12.0, 0.0, 0.0), rot: Rotation::from_rotation_z(std::f32::consts::FRAC_PI_2), scale: Vector::ONE };
    let (q, turn, offset) = (target.rot, Rotation::from_rotation_y(30f32.to_radians()), Vector::new(3.0, 0.0, 0.0));
    for (follow, by_input) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut g = run(&s, &["offset"], vec![
            json!({"_class": "CControlParameterVectorNode", "m_defaultValue": [0, 0, 0]}),
            json!({"_class": "CConstTargetNode", "m_translation": target.pos.to_array(), "m_rotation": [q.x, q.y, q.z, q.w], "m_isSet": true}),
            json!({"_class": "CTargetOffsetNode", "m_inputValueNodeIdx": 1, "m_isBoneSpaceOffset": true, "m_followTargetRotation": follow, "m_rotationOffset": [turn.x, turn.y, turn.z, turn.w],
                "m_translationOffset": if by_input { [0.0, 0.0, 1.0] } else { offset.to_array() }, "m_translationOffsetNodeIdx": if by_input { 0 } else { -1 }}),
            json!({"_class": "CReferencePoseNode"}),
            json!({"_class": "CTwoBoneIKNode", "m_childNodeIdx": 3, "m_effectorTargetNodeIdx": 2, "m_effectorBoneID": "hand", "m_isTargetInWorldSpace": true, "m_blendTime": 0})], &[]);
        if by_input { assert!(g.set(id("offset"), Val::Vector(offset))); }
        g.run(1.0 / 30.0, Xf::IDENTITY);
        let (got, want) = (bone(&g, 5), target.pos + if follow { target.rot * offset } else { offset });
        assert!((got.pos - want).length() < 0.01, "{:?} not {want:?}", got.pos);
        assert!(got.rot.angle_between(target.rot * turn).to_degrees() < 0.1);
    }
}

#[test]
fn a_head_looks_where_it_is_told() {
    let s = body();
    let head = s.model[2].pos;
    let place = Xf { pos: Vector::new(100.0, -50.0, 20.0), rot: Rotation::from_rotation_z(1.1), scale: Vector::ONE };
    let point = head + Vector::new(10.0, 10.0, 4.0);
    let there = place.to_world(&Xf { pos: point, ..Xf::IDENTITY }).pos;
    let yaw45 = Rotation::from_rotation_z(45f32.to_radians());
    let vector = |v: Vector| json!({"_class": "CConstVectorNode", "m_value": v.to_array()});
    let target = |v: Vector| json!({"_class": "CConstTargetNode", "m_translation": v.to_array(), "m_rotation": [0, 0, 0, 1], "m_isSet": true});
    let of_bone = |b: &str| json!({"_class": "CConstTargetNode", "m_isSet": true, "m_isBoneTarget": true, "m_boneID": b});
    let point_of = json!({"_class": "CTargetPointNode", "m_inputValueNodeIdx": 1, "m_isWorldSpaceTarget": true});
    let to = (point - head).normalize();
    for (what, inputs, field, world, turn, want) in [
        ("position", vec![vector(point)], "m_positionNodeIdx", false, Rotation::IDENTITY, to),
        ("target point", vec![target(there), point_of], "m_positionNodeIdx", false, Rotation::IDENTITY, to),
        ("world", vec![target(there)], "m_targetNodeIdx", true, Rotation::IDENTITY, to),
        ("world position", vec![vector(there)], "m_positionNodeIdx", true, Rotation::IDENTITY, to),
        ("model target", vec![target(point)], "m_targetNodeIdx", false, Rotation::IDENTITY, to),
        ("bone", vec![of_bone("hand")], "m_targetNodeIdx", true, Rotation::IDENTITY, (s.model[5].pos - head).normalize()),
        ("missing bone", vec![of_bone("missing_bone")], "m_targetNodeIdx", true, yaw45, yaw45 * Vector::X),
        ("coincident", vec![of_bone("head")], "m_targetNodeIdx", true, Rotation::IDENTITY, Vector::X),
    ] {
        let last = inputs.len();
        let mut nodes = vec![json!({"_class": "CReferencePoseNode"})];
        nodes.extend(inputs);
        let mut look = json!({"_class": "CLookAtChainNode", "m_childNodeIdx": 0, "m_isWorldSpaceTarget": world, "m_referenceBoneID": "head", "m_referenceRotation": [turn.x, turn.y, turn.z, turn.w], "m_boneIDs": ["head"], "m_weights": [1.0], "m_yawLimit": 180, "m_pitchLimit": 180});
        look[field] = json!(last);
        nodes.push(look);
        let mut g = run(&s, &[], nodes, &[]);
        g.run(1.0 / 60.0, place);
        let gaze = bone(&g, 2).rot * turn * Vector::X;
        assert!((gaze - want).length() < 0.001, "{what}: {gaze:?}, not {want:?}");
    }
    // a pitch and a yaw, one of them how far apart two targets are (45)
    let from = place.pos;
    let far = place.to_world(&at(27.0, 36.0, 0.0)).pos;
    let mut g = run(&s, &[], vec![json!({"_class": "CReferencePoseNode"}), target(from), target(far), json!({"_class": "CTargetInfoNode", "m_inputValueNodeIdx": 2, "m_relativeToNodeIdx": 1, "m_infoType": 2, "m_isWorldSpaceTarget": true}), json!({"_class": "CConstFloatNode", "m_value": 0}),
        json!({"_class": "CLookAtChainNode", "m_childNodeIdx": 0, "m_pitchNodeIdx": 4, "m_yawNodeIdx": 3, "m_referenceBoneID": "head", "m_referenceRotation": [0, 0, 0, 1], "m_boneIDs": ["head"], "m_weights": [1.0], "m_yawLimit": 180, "m_pitchLimit": 180})], &[]);
    g.run(1.0 / 60.0, place);
    assert!((bone(&g, 2).rot * Vector::X - yaw45 * Vector::X).length() < 0.001);
}

#[test]
fn a_trigger_is_true_for_one_update() {
    let s = body();
    let mut g = run(&s, &["jump"], vec![bool_parameter(), json!({"_class": "CFloatSwitchNode", "m_switchValueNodeIdx": 0, "m_trueValue": 1.0, "m_falseValue": 0.0}), play(0), play(1),
        json!({"_class": "CBlend1DNode", "m_parameterValueNodeIdx": 1, "m_sourceNodeIndices": [2, 3], "m_allowLooping": true, "m_blendRanges": [{"m_inputIdx0": 0, "m_inputIdx1": 1, "m_paramRangeStart": 0, "m_paramRangeEnd": 1}]})],
        &[clip(&s, vec![hand(&s, 0.0); 2], 1.0), clip(&s, vec![hand(&s, 12.0); 2], 1.0)]);
    let mut moved = |g: &mut Instance| { g.run(0.1, Xf::IDENTITY); (bone(g, 5).pos.x - s.model[5].pos.x).round() };
    assert_eq!(moved(&mut g), 0.0);
    assert!(g.pulse(id("jump")) && !g.pulse(id("nothing")));
    assert_eq!(g.params[0], Val::Bool(false), "the parameter is as it was");
    assert_eq!((moved(&mut g), moved(&mut g)), (12.0, 0.0));
    // set, or reset, before it's seen: it isn't
    g.pulse(id("jump"));
    g.reset_parameter(0);
    assert_eq!(moved(&mut g), 0.0);
    g.pulse(id("jump"));
    g.set(id("jump"), Val::Bool(false));
    assert_eq!(moved(&mut g), 0.0);
}

#[test]
fn a_layer_covers_its_mask_and_an_off_state_nothing() {
    let s = body();
    let mut up = s.reference.clone();
    for b in &mut up { b.pos.x += 10.0; }
    let clips = [clip(&s, vec![s.reference.clone(); 2], 1.0), clip(&s, vec![up; 2], 1.0)];
    let machine = json!({"_class": "CStateMachineNode", "m_defaultStateIndex": 0, "m_stateDefinition": [
        {"m_stateNodeIdx": 3, "m_transitionDefinition": [{"m_targetStateIdx": 1, "m_conditionNodeIdx": 0, "m_transitionNodeIdx": 6}]}, {"m_stateNodeIdx": 4, "m_transitionDefinition": [{"m_targetStateIdx": 0, "m_conditionNodeIdx": 9, "m_transitionNodeIdx": 10}]}]});
    let mut g = run(&s, &["aim"], vec![bool_parameter(), play(0), play(1), json!({"_class": "CStateNode", "m_childNodeIdx": -1, "m_isOffState": true}), json!({"_class": "CStateNode", "m_childNodeIdx": 2, "m_layerBoneMaskNodeIdx": 5, "m_entryEvents": ["raise"], "m_fullyInStateEvents": ["aiming"], "m_exitEvents": ["lower"]}),
        json!({"_class": "CBoneMaskNode", "m_boneMaskID": "arm"}), json!({"_class": "CTransitionNode", "m_targetStateNodeIdx": 4, "m_duration": 0.2}), machine,
        json!({"_class": "CPassthroughNode", "m_childNodeIdx": 1}), json!({"_class": "CNotNode", "m_inputValueNodeIdx": 0}), json!({"_class": "CTransitionNode", "m_targetStateNodeIdx": 3, "m_duration": 0.2}),
        json!({"_class": "CLayerBlendNode", "m_baseNodeIdx": 8, "m_onlySampleBaseRootMotion": true, "m_layerDefinitions": [{"m_inputNodeIdx": 7, "m_blendMode": 0, "m_isStateMachineLayer": true}]})], &clips);
    let mut on = |g: &mut Instance| { g.run(0.1, Xf::IDENTITY); (0..6).map(|b| (g.pose.bones[b].pos.x - s.reference[b].pos.x).round()).collect::<Vec<_>>() };
    assert_eq!(on(&mut g), [0.0; 6]);
    assert_eq!(on(&mut g), [0.0; 6]);
    g.set(id("aim"), Val::Bool(true));
    // the arm alone: the spine is given none, so the head has none
    assert_eq!(on(&mut g), [0.0, 0.0, 0.0, 5.0, 5.0, 5.0], "halfway in");
    assert!(g.tagged(id("raise")) && !g.tagged(id("aiming")));
    assert_eq!(on(&mut g), [0.0, 0.0, 0.0, 10.0, 10.0, 10.0]);
    on(&mut g);
    assert!(g.tagged(id("aiming")) && !g.tagged(id("raise")));
    g.set(id("aim"), Val::Bool(false));
    assert_eq!(on(&mut g), [0.0, 0.0, 0.0, 5.0, 5.0, 5.0], "halfway out");
    assert!(g.tagged(id("lower")));
    assert_eq!(on(&mut g), [0.0; 6]);
}

#[test]
fn a_state_done_goes_on_by_itself() {
    let s = body();
    let clips = [clip(&s, vec![hand(&s, 0.0); 2], 1.0), clip(&s, vec![hand(&s, 12.0); 2], 1.0)];
    let mut nodes = two_states(0.2, 0);
    // not a parameter: the first is done, but for the time to leave it in
    nodes[0] = json!({"_class": "CStateCompletedConditionNode", "m_sourceStateNodeIdx": 3, "m_transitionDuration": 0.2});
    let mut g = run(&s, &[], nodes, &clips);
    let left = (1..=20).find(|_| { g.run(0.1, Xf::IDENTITY); g.machine(6).unwrap().active == 1 });
    assert_eq!(left, Some(9), "eight tenths of it seen");
}

#[test]
fn what_makes_no_sense_is_refused() {
    let read = |nodes: Json, root: i32| super::def::Graph::read("bad", &super::from_json(&json!({"m_graphDefinition": {"m_rootNodeIdx": root, "m_nodeDefinitions": nodes}})));
    assert!(read(json!([{"_class": "CReferencePoseNode"}]), 0).is_ok());
    for (nodes, root) in [
        (json!([{"_class": "CReferencePoseNode"}]), 1), (json!([]), 0), (json!([{"_class": "CConstBoolNode"}]), 0), (json!([{"_class": "CSomethingNode"}]), 0),
        (json!([{"_class": "CPassthroughNode", "m_childNodeIdx": 0}]), 0), (json!([{"_class": "CPassthroughNode", "m_childNodeIdx": 1}, {"_class": "CPassthroughNode", "m_childNodeIdx": 0}]), 0),
        (json!([{"_class": "CPassthroughNode", "m_childNodeIdx": 40}]), 0), (json!([{"_class": "CConstFloatNode"}, {"_class": "CPassthroughNode", "m_childNodeIdx": 0}]), 1),
        (json!([{"_class": "CClipNode", "m_dataSlotIdx": 0}]), 0), (json!([{"_class": "CVirtualParameterBoolNode", "m_childNodeIdx": 0}, {"_class": "CReferencePoseNode"}]), 1),
        (json!([{"_class": "CStateMachineNode", "m_stateDefinition": []}]), 0),
    ] { assert!(read(nodes.clone(), root).is_err(), "{nodes} from {root}"); }
}

/// Through the slots, as managed builds one; compiled, and read back.
#[test]
fn a_graph_built_is_a_graph_compiled() {
    use crate::anim2::builder as b;
    let g = b::create();
    b::with(g, |g| { g.intern("speed"); g.parameters.push("speed".into()); g.described.push(("speed".into(), 3, 0.0, 300.0, vec![])); g.set_skeleton("models/a.skel", ""); });
    let p = b::node(g, "CControlParameterFloatNode");
    b::set(p, "m_defaultValue", 2.5f32);
    let (r, z) = (b::node(g, "CReferencePoseNode"), b::node(g, "CZeroPoseNode"));
    assert!(r != 0 && z != 0 && b::node(123, "CZeroPoseNode") == 0);
    let n = b::node(g, "CBlend1DNode");
    b::set(n, "m_parameterValueNodeIdx", 0i16);
    let of = b::part(n, "m_sourceNodeIndices");
    assert_eq!(of, b::part(n, "m_sourceNodeIndices"));
    b::push(of, 1i32);
    b::push(of, 2i32);
    let range = b::add_part(b::part(n, "m_blendRanges"));
    b::set(range, "m_inputIdx1", 1i16);
    b::set(range, "m_paramRangeEnd", 300f32);
    let bytes = crate::assets::kv3::write(&b::compile(g, 3, "models/a.vmdl", "Default").unwrap()).unwrap();
    b::delete(g);
    assert!(!b::is_part(p));
    let read = super::def::Graph::read("a", &crate::assets::kv3::read(&bytes).unwrap()).unwrap();
    assert_eq!((read.nodes.len(), read.root, read.parameters[0].0, read.described[0].max), (4, 3, id("speed"), 300.0));
    assert!(matches!(&read.nodes[3], super::def::Node::Blend { ranges, .. } if ranges[..] == [(0, 1, 0.0, 300.0)]));
    let l = super::linked("a", &crate::assets::kv3::read(&bytes).unwrap(), Some(body()), &[], &[]).unwrap();
    assert_eq!(Instance::new(Arc::new(l)).params, [Val::Float(2.5)]);
}

/// Clips compiled here from their files (tools/content), beside the same ones
/// as s&box compiled them into a model, where a machine has both:
/// ENGINE2_ANIMATIONS=<model.vmdl_c>,<folder of .anim_c>,<skeleton .skel_c>
#[test]
#[ignore]
fn clips_are_as_the_engine_compiled_them() {
    let v = std::env::var("ENGINE2_ANIMATIONS").unwrap();
    let v: Vec<&str> = v.split(',').collect();
    let data = |p: &std::path::Path| crate::assets::resource::Resource::parse(std::fs::read(p).unwrap()).unwrap().kv3("DATA").unwrap().unwrap();
    let rig = Arc::new(Skeleton::read("rig", &data(v[2].as_ref())).unwrap());
    crate::fs::add_link("models/compared.vmdl_c", v[0]);
    let model = crate::models::file(crate::models::load("models/compared.vmdl")).unwrap();
    let bind: Vec<crate::assets::anim::BonePose> = model.bones.iter().map(|b| crate::assets::anim::BonePose { pos: b.pos, rot: b.rot, scale: 1.0 }).collect();
    let parents: Vec<i32> = model.bones.iter().map(|b| b.parent).collect();
    let of: Vec<Option<usize>> = model.bones.iter().map(|b| rig.bone(id(&b.name.to_string_lossy()))).collect();
    eprintln!("{} bones of the model's {} are the skeleton's {}", of.iter().flatten().count(), of.len(), rig.bones.len());
    let (mut same, mut all) = (0, 0);
    for s in &model.anim.sequences {
        let path = std::path::Path::new(v[1]).join(format!("{}.anim_c", s.name.to_ascii_lowercase()));
        if !path.exists() { eprintln!("{}: no such clip", s.name); continue; }
        let (old, new) = (&model.anim.clips[s.clip], Clip::read(&s.name, &data(&path), |_| Some(rig.clone())).unwrap());
        all += 1;
        if old.delta || new.additive { eprintln!("{}: added ({} and {}), {} frames and {}", s.name, old.delta, new.additive, old.frames, new.frames); continue; }
        let (mut far, mut turned, mut which) = (0f32, 0f32, String::new());
        for f in 0..old.frames.min(new.frames) {
            let at = |n: usize| if n > 1 { f as f32 / (n - 1) as f32 } else { 0.0 };
            let was: Vec<Xf> = model.anim.sample(s.clip, at(old.frames), &bind).iter().map(|p| Xf { pos: p.pos, rot: p.rot, scale: Vector::splat(p.scale) }).collect();
            let (was, now) = (to_model(&parents, &was), to_model(&rig.parents, &new.sample(at(new.frames)).bones));
            for (i, j) in of.iter().enumerate() {
                let Some(j) = j else { continue };
                let d = (was[i].pos - now[*j].pos).length();
                if d > far { far = d; which = format!("{} in frame {f}", rig.bones[*j]); }
                turned = turned.max(was[i].rot.angle_between(now[*j].rot).to_degrees());
            }
        }
        let good = old.frames == new.frames && (old.duration() - new.duration).abs() < 0.01 && far < 0.05 && turned < 0.5;
        same += good as i32;
        if !good { eprintln!("{}: {} frames and {}, {:.3}s and {:.3}s, {far:.3} units ({which}) and {turned:.2} degrees apart", s.name, old.frames, new.frames, old.duration(), new.duration); }
    }
    eprintln!("{same} of {all} the same");
}

/// A game's own graphs, as compiled here, run: every parameter put through
/// what it may be, for some seconds, and the pose stays a pose.
/// ENGINE2_GRAPHS=<an Assets folder>
#[test]
#[ignore]
fn a_games_graphs_run() {
    let root = std::path::PathBuf::from(std::env::var("ENGINE2_GRAPHS").unwrap());
    fn all(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) { for e in std::fs::read_dir(d).unwrap().flatten() { let p = e.path(); if p.is_dir() { all(&p, out) } else if ["ag_c", "anim_c", "skel_c"].iter().any(|x| p.extension().is_some_and(|e| e == *x)) { out.push(p) } } }
    let mut files = Vec::new();
    all(&root, &mut files);
    for f in &files { crate::fs::add_link(&f.strip_prefix(&root).unwrap().to_string_lossy().to_ascii_lowercase(), f.to_str().unwrap()); }
    for f in files.iter().filter(|f| f.extension().unwrap() == "ag_c") {
        let name = f.strip_prefix(&root).unwrap().to_string_lossy().trim_end_matches("_c").to_ascii_lowercase();
        let g = super::graph(super::load(&name, super::What::Graph)).unwrap_or_else(|| panic!("{name} doesn't load"));
        let missing = g.clips.iter().filter(|c| c.is_none()).count();
        let mut it = Instance::new(g.clone());
        let started = std::time::Instant::now();
        let (mut seed, mut most, mut moved) = (7u32, 0f32, 0f32);
        let mut last = it.pose.clone();
        for tick in 0..1200 {
            if tick % 20 == 0 {
                for (i, d) in g.graph.described.iter().enumerate() {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let r = (seed >> 8) as f32 / (1 << 24) as f32;
                    let v = match &it.params[i] { Val::Bool(_) => Val::Bool(r > 0.5), Val::Float(_) => Val::Float(d.min + (d.max - d.min) * r), Val::Id(_) => match d.options.get((r * d.options.len() as f32) as usize) { Some(o) => Val::Id(id(&o.to_string_lossy())), None => Val::Id(id(&((r * 12.0) as i32).to_string())) }, Val::Vector(_) => Val::Vector(Vector::new(r * 100.0 - 50.0, 20.0, 60.0)), v => v.clone() };
                    let p = it.g.graph.parameters[i].0;
                    assert!(it.set(p, v));
                }
            }
            it.run(1.0 / 60.0, Xf::IDENTITY);
            for (b, x) in it.pose.bones.iter().enumerate() {
                assert!(x.pos.is_finite() && x.rot.is_finite() && (x.rot.length() - 1.0).abs() < 1e-3 && (0.1..10.0).contains(&x.scale.x), "{name}, tick {tick}, bone {b}: {x:?}");
                let step = last.bones[b].rot.angle_between(x.rot).to_degrees();
                most = most.max(step);
                moved += step;
            }
            last = it.pose.clone();
        }
        eprintln!("{name}: {} nodes, {} clips ({missing} missing), {} parameters; {:.0} us an update; most a bone turned in one: {most:.0} degrees, {:.1} in all a second", g.graph.nodes.len(), g.clips.len(), it.params.len(), started.elapsed().as_micros() as f32 / 1200.0, moved / 20.0);
    }
}
