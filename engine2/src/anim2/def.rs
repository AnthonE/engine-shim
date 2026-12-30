//! An animation graph's definition, read from s&box's compiled form: nodes
//! by index, each what its `_class` says (Definitions/resources/
//! animgraphbuilder.def, MIT), checked before anything runs it.
use crate::assets::kv3::Value;

use super::res::id_of;

pub type Idx = i32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Unknown = 0, Bool, Id, Float, Vector, Target, Mask, Pose }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op { Lerp, Additive, ModelSpace, ModelRotation }

pub enum Choice { First(Vec<Idx>), Number { by: Idx, weights: Option<Vec<i32>> }, Named { by: Idx, ids: Vec<u32>, fallback: Idx }, Nearest { to: Idx, place: f32, turn: f32, world: bool } }
pub enum Rate { Times(Idx), Lasts(Idx, f32), Moves(Idx, f32) }

pub struct Layer { pub input: Idx, pub weight: Idx, pub mask: Idx, pub root: Idx, pub op: Op, pub synced: bool, pub quiet: bool, pub machine: bool }
pub struct Route { pub to: usize, pub node: usize, pub when: Idx, pub forced: bool }
pub struct StateOf { pub node: usize, pub entry: Idx, pub routes: Vec<Route> }
pub struct Timed { pub id: u32, pub time: f32, pub at_least: bool }

pub enum Node {
    Parameter(Kind),
    Virtual(Idx),
    Bool(bool), Float(f32), Id(u32), Vector([f32; 3]),
    Target { at: [f32; 3], turn: [f32; 4], set: bool, bone: Option<u32> },
    Not(Idx), And(Vec<Idx>), Or(Vec<Idx>),
    Cached { from: Idx, on_init: bool, kind: Kind },
    Compare { a: Idx, b: Idx, with: f32, how: i64, near: f32 },
    Within { a: Idx, min: f32, max: f32, inclusive: bool },
    Math { a: Idx, b: Idx, with: f32, how: i64, abs: bool, negate: bool },
    Random(f32, f32),
    Clamp(Idx, f32, f32),
    Remap(Idx, [f32; 4]),
    Switch { when: Idx, yes: Idx, no: Idx, y: f32, n: f32 },
    Ease { a: Idx, time: f32, how: i64, start: Option<f32> },
    Spring { a: Idx, hertz: f32, damping: f32, start: Option<f32> },
    Curve(Idx, Vec<[f32; 4]>),
    Angle(Idx, i64),
    Cases { when: Vec<Idx>, values: Vec<f32>, other: f32, time: f32, how: i64 },
    Is { a: Idx, ids: Vec<u32>, not: bool },
    IdToFloat { a: Idx, ids: Vec<u32>, values: Vec<f32>, other: f32 },
    IdSwitch { when: Idx, yes: Idx, no: Idx, y: u32, n: u32 },
    IdCases { when: Vec<Idx>, values: Vec<u32>, other: u32 },
    VectorInfo(Idx, i64),
    VectorOf { base: Idx, x: Idx, y: Idx, z: Idx },
    VectorNegate(Idx),
    TargetSet(Idx),
    TargetInfo { a: Idx, from: Idx, how: i64, world: bool },
    TargetPoint(Idx, bool),
    TargetOffset { a: Idx, place: [f32; 3], turn: [f32; 4], by: Idx, bone_space: bool, follow: bool },
    Mask(u32), MaskOf(f32),
    MaskBlend { a: Idx, b: Idx, by: Idx },
    MaskCases { by: Idx, ids: Vec<u32>, masks: Vec<Idx>, other: Idx, time: f32, live: bool },
    MaskSwitch { when: Idx, yes: Idx, no: Idx, time: f32, live: bool },
    // of a state
    Done { state: Idx, within: f32, or: Idx, fully: bool },
    Time { state: Idx, with: f32, or: Idx, what: i64, how: i64 },
    GraphEvents { state: Idx, rules: u32, of: Vec<(u32, i64)> },
    IdEvents { state: Idx, rules: u32, ids: Vec<u32> },
    SyncAt { state: Idx, index: i64, or_later: bool },
    SyncId(Idx), SyncTime(Idx, i64),
    /// what animations' foot, curve, ID and transition events would answer:
    /// clips don't have those here
    NoEvent(Kind, f32, u32, Idx),
    SlotFilled(Idx),
    // poses
    Clip { slot: usize, reverse: Idx, reset: Idx, offset: i64, root: bool, looped: bool, speed: f32, says: Vec<u32> },
    TimedClip { slot: usize, reverse: Idx, time: Idx, root: bool, says: Vec<u32> },
    Pose { slot: usize, time: Idx, range: (f32, f32), frames: bool, fixed: f32 },
    Reference, Zero, External,
    Pass(Idx),
    Blend { by: Idx, of: Vec<Idx>, ranges: Vec<(usize, usize, f32, f32)>, looped: bool },
    Blend2 { x: Idx, y: Idx, of: Vec<Idx>, at: Vec<[f32; 2]>, triangles: Vec<usize>, hull: Vec<usize>, looped: bool },
    SpeedBlend { by: Idx, of: Vec<Idx> },
    Select { of: Vec<Idx>, how: Choice },
    Rate { child: Idx, how: Rate },
    Layers { base: Idx, layers: Vec<Layer>, base_root: bool },
    State { child: Idx, off: bool, weight: Idx, mask: Idx, root: Idx, enter: Vec<u32>, stay: Vec<u32>, leave: Vec<u32>, elapsed: Vec<Timed>, left: Vec<Timed>, actual: bool },
    Machine { states: Vec<StateOf>, first: usize },
    Transition { to: usize, time: f32, or: Idx, offset: f32, or_offset: Idx, how: i64, root: i64, options: u32, sync: Idx, mask: Idx, mask_in: f32 },
    Graph { index: Idx, fallback: Idx },
    TwoBone { child: Idx, target: Idx, enable: Idx, weight: Idx, bone: u32, blend: f32, world: bool, chain: f32, pole: Idx, swivel: f32, as_pose: bool },
    Feet { child: Idx, bones: [u32; 2], targets: [Idx; 2], poles: [Idx; 2], enable: Idx, blend: f32, world: bool, swivel: f32, as_pose: bool },
    LookAt { child: Idx, pitch: Idx, yaw: Idx, target: Idx, place: Idx, world: bool, weight: Idx, bone: u32, turn: [f32; 4], bones: Vec<(u32, f32)>, limits: (f32, f32) },
    Drive { child: Idx, velocity: Idx, facing: Idx, flags: u32, limit: f32, turn_limit: f32, or: Idx, or_turn: Idx },
}

impl Node {
    pub fn kind(&self) -> Kind {
        use Node::*;
        match self {
            Parameter(k) | Cached { kind: k, .. } | NoEvent(k, ..) => *k,
            Virtual(_) => Kind::Unknown,
            Bool(_) | Not(_) | And(_) | Or(_) | Compare { .. } | Within { .. } | Is { .. } | TargetSet(_) | Done { .. } | Time { .. } | GraphEvents { .. } | IdEvents { .. } | SyncAt { .. } | SlotFilled(_) => Kind::Bool,
            Float(_) | Math { .. } | Random(..) | Clamp(..) | Remap(..) | Switch { .. } | Ease { .. } | Spring { .. } | Curve(..) | Angle(..) | Cases { .. } | IdToFloat { .. } | VectorInfo(..) | TargetInfo { .. } | SyncTime(..) => Kind::Float,
            Id(_) | IdSwitch { .. } | IdCases { .. } | SyncId(_) => Kind::Id,
            Vector(_) | VectorOf { .. } | VectorNegate(_) | TargetPoint(..) => Kind::Vector,
            Target { .. } | TargetOffset { .. } => Kind::Target,
            Mask(_) | MaskOf(_) | MaskBlend { .. } | MaskCases { .. } | MaskSwitch { .. } => Kind::Mask,
            _ => Kind::Pose,
        }
    }
    fn is_clip(&self) -> bool { matches!(self, Node::Clip { .. } | Node::Select { .. }) }
}

/// A parameter as managed lists them.
pub struct Described { pub name: std::ffi::CString, pub kind: i32, pub min: f32, pub max: f32, pub options: Vec<std::ffi::CString> }

pub struct Graph {
    pub name: String,
    pub skeleton: Value,
    pub nodes: Vec<Node>,
    /// each control parameter's node's default
    pub root: usize,
    pub parameters: Vec<(u32, Kind, Value)>,
    pub virtuals: Vec<(u32, usize)>,
    pub persistent: Vec<bool>,
    pub clips: Vec<Value>,
    /// graphs it plays within it: which, and their variations
    pub graphs: Vec<(Value, String)>,
    pub slots: Vec<(u32, usize)>,
    pub described: Vec<Described>,
    pub variation: std::ffi::CString,
    pub model: std::ffi::CString,
}

fn cs(s: &str) -> std::ffi::CString { std::ffi::CString::new(s.replace('\0', "")).unwrap_or_default() }

/// A node's fields, read with what they are if it doesn't say.
struct F<'a>(&'a Value);
impl F<'_> {
    fn int(&self, k: &str, or: i64) -> i64 { self.0.get(k).and_then(Value::as_i64).unwrap_or(or) }
    /// another node's index: none if it doesn't say
    fn idx(&self, k: &str) -> Idx { self.int(k, -1) as Idx }
    fn yes(&self, k: &str) -> bool { self.int(k, 0) != 0 }
    fn num(&self, k: &str, or: f32) -> f32 { self.0.get(k).and_then(Value::as_f64).map_or(or, |f| f as f32) }
    fn id(&self, k: &str) -> u32 { self.0.get(k).map_or(0, id) }
    fn ids(&self, k: &str) -> Vec<u32> { self.list(k).iter().map(id).collect() }
    fn list(&self, k: &str) -> &[Value] { self.0.get(k).map(Value::as_array).unwrap_or(&[]) }
    fn indices(&self, k: &str) -> Vec<Idx> { self.list(k).iter().map(|v| v.as_i64().unwrap_or(-1) as Idx).collect() }
    fn floats(&self, k: &str) -> Vec<f32> { self.0.get(k).map(Value::floats).unwrap_or_default() }
    fn vector(&self, k: &str) -> [f32; 3] { let f = self.floats(k); if f.len() >= 3 { [f[0], f[1], f[2]] } else { [0.0; 3] } }
    fn turn(&self, k: &str) -> [f32; 4] { let f = self.floats(k); if f.len() >= 4 { [f[0], f[1], f[2], f[3]] } else { [0.0, 0.0, 0.0, 1.0] } }
}
fn id(v: &Value) -> u32 { match v { Value::String(s) => id_of(s), v => v.as_i64().unwrap_or(0) as u32 } }

fn node(v: &Value) -> Result<Node, String> {
    let f = F(v);
    let class = v.get("_class").and_then(Value::as_str).unwrap_or("");
    let (input, child, state) = (f.idx("m_inputValueNodeIdx"), f.idx("m_childNodeIdx"), f.idx("m_sourceStateNodeIdx"));
    let start = |k: &str| f.yes("m_useStartValue").then(|| f.num(k, 0.0));
    let conditions = || f.indices("m_conditionNodeIndices");
    let of = || f.indices("m_optionNodeIndices");
    let slot = f.int("m_dataSlotIdx", -1).max(0) as usize;
    let name = class.strip_prefix('C').and_then(|c| c.strip_suffix("Node")).unwrap_or("");
    let numbered = || Choice::Number { by: f.idx("m_parameterNodeIdx"), weights: f.yes("m_hasWeightsSet").then(|| f.indices("m_optionWeights")) };
    let named = || Choice::Named { by: f.idx("m_parameterNodeIdx"), ids: f.ids("m_optionIDs"), fallback: f.idx("m_fallbackNodeIdx") };
    let timed = |k: &str| f.list(k).iter().map(|t| { let t = F(t); Timed { id: t.id("m_ID"), time: t.num("m_timeValue", 0.0), at_least: t.int("m_comparisonOperator", 0) == 1 } }).collect();
    Ok(match name {
        "ControlParameterBool" => Node::Parameter(Kind::Bool),
        "ControlParameterFloat" => Node::Parameter(Kind::Float),
        "ControlParameterID" => Node::Parameter(Kind::Id),
        "ControlParameterVector" => Node::Parameter(Kind::Vector),
        "ControlParameterTarget" => Node::Parameter(Kind::Target),
        "VirtualParameterBool" | "VirtualParameterFloat" | "VirtualParameterID" | "VirtualParameterVector" | "VirtualParameterTarget" | "VirtualParameterBoneMask" => Node::Virtual(child),
        "ConstBool" => Node::Bool(f.yes("m_value")),
        "ConstFloat" => Node::Float(f.num("m_value", 0.0)),
        "ConstID" => Node::Id(f.id("m_value")),
        "ConstVector" => Node::Vector(f.vector("m_value")),
        "ConstTarget" => Node::Target { at: f.vector("m_translation"), turn: f.turn("m_rotation"), set: f.yes("m_isSet"), bone: f.yes("m_isBoneTarget").then(|| f.id("m_boneID")) },
        "Not" => Node::Not(input),
        "And" => Node::And(conditions()),
        "Or" => Node::Or(conditions()),
        "CachedBool" | "CachedFloat" | "CachedID" | "CachedVector" | "CachedTarget" => Node::Cached { from: f.idx("m_sourceNodeIdx"), on_init: f.yes("m_cacheOnInit"), kind: match name { "CachedBool" => Kind::Bool, "CachedFloat" => Kind::Float, "CachedID" => Kind::Id, "CachedVector" => Kind::Vector, _ => Kind::Target } },
        "FloatComparison" => Node::Compare { a: input, b: f.idx("m_comparandValueNodeIdx"), with: f.num("m_comparisonValue", 0.0), how: f.int("m_comparison", 0), near: f.num("m_epsilon", 0.0) },
        "FloatRangeComparison" => Node::Within { a: input, min: f.num("m_rangeMin", 0.0), max: f.num("m_rangeMax", 0.0), inclusive: f.yes("m_isInclusiveCheck") },
        "FloatMath" => Node::Math { a: f.idx("m_inputValueNodeIdxA"), b: f.idx("m_inputValueNodeIdxB"), with: f.num("m_valueB", 0.0), how: f.int("m_operator", 0), abs: f.yes("m_returnAbsoluteResult"), negate: f.yes("m_returnNegatedResult") },
        "FloatRandom" => Node::Random(f.num("m_min", 0.0), f.num("m_max", 1.0)),
        "FloatClamp" => Node::Clamp(input, f.num("m_clampMin", 0.0), f.num("m_clampMax", 0.0)),
        "FloatRemap" => Node::Remap(input, [f.num("m_inputRangeMin", 0.0), f.num("m_inputRangeMax", 0.0), f.num("m_outputRangeMin", 0.0), f.num("m_outputRangeMax", 0.0)]),
        "FloatSwitch" => Node::Switch { when: f.idx("m_switchValueNodeIdx"), yes: f.idx("m_trueValueNodeIdx"), no: f.idx("m_falseValueNodeIdx"), y: f.num("m_trueValue", 1.0), n: f.num("m_falseValue", 0.0) },
        "FloatEase" => Node::Ease { a: input, time: f.num("m_easeTime", 0.0), how: f.int("m_easingOp", 0), start: start("m_startValue") },
        "FloatSpring" => Node::Spring { a: input, hertz: f.num("m_hertz", 4.0), damping: f.num("m_dampingRatio", 0.7), start: start("m_startValue") },
        "FloatCurve" => Node::Curve(input, v.get("m_curve").and_then(|c| c.get("m_points")).map(Value::as_array).unwrap_or(&[]).iter().map(|p| { let p = F(p); [p.num("m_parameter", 0.0), p.num("m_value", 0.0), p.num("m_inTangent", 0.0), p.num("m_outTangent", 0.0)] }).collect()),
        "FloatAngleMath" => Node::Angle(input, f.int("m_operation", 0)),
        "FloatSelector" => Node::Cases { when: conditions(), values: f.floats("m_values"), other: f.num("m_defaultValue", 0.0), time: f.num("m_easeTime", 0.0), how: f.int("m_easingOp", 0) },
        "IDComparison" => Node::Is { a: input, ids: f.ids("m_comparisionIDs"), not: f.int("m_comparison", 0) != 0 },
        "IDToFloat" => Node::IdToFloat { a: input, ids: f.ids("m_IDs"), values: f.floats("m_values"), other: f.num("m_defaultValue", 0.0) },
        "IDSwitch" => Node::IdSwitch { when: f.idx("m_switchValueNodeIdx"), yes: f.idx("m_trueValueNodeIdx"), no: f.idx("m_falseValueNodeIdx"), y: f.id("m_trueValue"), n: f.id("m_falseValue") },
        "IDSelector" => Node::IdCases { when: conditions(), values: f.ids("m_values"), other: f.id("m_defaultValue") },
        "VectorInfo" => Node::VectorInfo(input, f.int("m_desiredInfo", 0)),
        "VectorCreate" => Node::VectorOf { base: f.idx("m_inputVectorValueNodeIdx"), x: f.idx("m_inputValueXNodeIdx"), y: f.idx("m_inputValueYNodeIdx"), z: f.idx("m_inputValueZNodeIdx") },
        "VectorNegate" => Node::VectorNegate(input),
        "IsTargetSet" => Node::TargetSet(input),
        "TargetInfo" => Node::TargetInfo { a: input, from: f.idx("m_relativeToNodeIdx"), how: f.int("m_infoType", 0), world: f.yes("m_isWorldSpaceTarget") },
        "TargetPoint" => Node::TargetPoint(input, f.yes("m_isWorldSpaceTarget")),
        "TargetOffset" => Node::TargetOffset { a: input, place: f.vector("m_translationOffset"), turn: f.turn("m_rotationOffset"), by: f.idx("m_translationOffsetNodeIdx"), bone_space: f.yes("m_isBoneSpaceOffset"), follow: f.yes("m_followTargetRotation") },
        "BoneMask" => Node::Mask(f.id("m_boneMaskID")),
        "FixedWeightBoneMask" => Node::MaskOf(f.num("m_boneWeight", 0.0)),
        "BoneMaskBlend" => Node::MaskBlend { a: f.idx("m_sourceMaskNodeIdx"), b: f.idx("m_targetMaskNodeIdx"), by: f.idx("m_blendWeightValueNodeIdx") },
        "BoneMaskSelector" => Node::MaskCases { by: f.idx("m_parameterValueNodeIdx"), ids: f.ids("m_parameterValues"), masks: f.indices("m_maskNodeIndices"), other: f.idx("m_defaultMaskNodeIdx"), time: f.num("m_blendTime", 0.0), live: f.yes("m_switchDynamically") },
        "BoneMaskSwitch" => Node::MaskSwitch { when: f.idx("m_switchValueNodeIdx"), yes: f.idx("m_trueMaskNodeIdx"), no: f.idx("m_falseMaskNodeIdx"), time: f.num("m_blendTime", 0.0), live: f.yes("m_switchDynamically") },
        "StateCompletedCondition" => Node::Done { state, within: f.num("m_transitionDuration", 0.0), or: f.idx("m_transitionDurationOverrideNodeIdx"), fully: f.yes("m_requireFullyInState") },
        "TimeCondition" => Node::Time { state, with: f.num("m_comparand", 0.0), or: input, what: f.int("m_type", 0), how: f.int("m_operator", 0) },
        "GraphEventCondition" => Node::GraphEvents { state, rules: f.int("m_rules", 0) as u32, of: f.list("m_conditions").iter().map(|c| { let c = F(c); (c.id("m_eventID"), c.int("m_eventTypeCondition", 5)) }).collect() },
        "IDEventCondition" => Node::IdEvents { state, rules: f.int("m_rules", 0) as u32, ids: f.ids("m_eventIDs") },
        "SyncEventIndexCondition" => Node::SyncAt { state, index: f.int("m_syncEventIdx", 0), or_later: f.int("m_triggerMode", 0) == 1 },
        "CurrentSyncEventID" => Node::SyncId(state),
        "CurrentSyncEvent" => Node::SyncTime(state, f.int("m_infoType", 0)),
        "FootEventCondition" | "TransitionEventCondition" => Node::NoEvent(Kind::Bool, 0.0, 0, -1),
        "FootstepEventPercentageThrough" | "IDEventPercentageThrough" => Node::NoEvent(Kind::Float, -1.0, 0, -1),
        "FloatCurveEvent" => Node::NoEvent(Kind::Float, f.num("m_defaultValue", 0.0), 0, f.idx("m_defaultValueNodeIdx")),
        "FootstepEventID" | "IDEvent" => Node::NoEvent(Kind::Id, 0.0, f.id("m_defaultValue"), -1),
        "IsExternalGraphSlotFilled" => Node::SlotFilled(f.idx("m_externalGraphNodeIdx")),
        "Clip" => Node::Clip { slot, reverse: f.idx("m_playInReverseValueNodeIdx"), reset: f.idx("m_resetTimeValueNodeIdx"), offset: f.int("m_startSyncEventOffset", 0), root: f.int("m_sampleRootMotion", 1) != 0, looped: f.yes("m_allowLooping"), speed: f.num("m_speedMultiplier", 1.0), says: f.ids("m_graphEvents") },
        "TimeControlledClip" => Node::TimedClip { slot, reverse: f.idx("m_playInReverseValueNodeIdx"), time: f.idx("m_timeValueNodeIdx"), root: f.int("m_sampleRootMotion", 1) != 0, says: f.ids("m_graphEvents") },
        "AnimationPose" => {
            let r = v.get("m_inputTimeRemapRange");
            Node::Pose { slot, time: f.idx("m_poseTimeValueNodeIdx"), range: r.map_or((0.0, 1.0), |r| { let r = F(r); (r.num("m_begin", 0.0), r.num("m_end", 1.0)) }), frames: f.yes("m_useFramesAsInput"), fixed: f.num("m_userSpecifiedTime", 0.0) }
        }
        "ReferencePose" => Node::Reference,
        "ZeroPose" => Node::Zero,
        "ExternalPose" => Node::External,
        "Passthrough" => Node::Pass(child),
        "Scale" => Node::Pass(child),
        "Blend1D" => Node::Blend { by: f.idx("m_parameterValueNodeIdx"), of: f.indices("m_sourceNodeIndices"), looped: f.int("m_allowLooping", 1) != 0,
            ranges: f.list("m_blendRanges").iter().map(|r| { let r = F(r); (r.int("m_inputIdx0", 0).max(0) as usize, r.int("m_inputIdx1", 0).max(0) as usize, r.num("m_paramRangeStart", 0.0), r.num("m_paramRangeEnd", 0.0)) }).collect() },
        "Blend2D" => {
            let whole = |k: &str| f.list(k).iter().map(|v| v.as_i64().map_or(usize::MAX, |i| i as usize)).collect();
            Node::Blend2 { x: f.idx("m_inputParameterNodeIdx0"), y: f.idx("m_inputParameterNodeIdx1"), of: f.indices("m_sourceNodeIndices"), at: f.list("m_values").iter().map(|p| { let p = p.floats(); [p.first().copied().unwrap_or(0.0), p.get(1).copied().unwrap_or(0.0)] }).collect(), triangles: whole("m_indices"), hull: whole("m_hullIndices"), looped: f.int("m_allowLooping", 1) != 0 }
        }
        "VelocityBlend" => Node::SpeedBlend { by: f.idx("m_parameterValueNodeIdx"), of: f.indices("m_sourceNodeIndices") },
        "Selector" | "ClipSelector" => Node::Select { of: of(), how: Choice::First(conditions()) },
        "ParameterizedSelector" | "ParameterizedClipSelector" => Node::Select { of: of(), how: numbered() },
        "IDBasedSelector" | "IDBasedClipSelector" => Node::Select { of: of(), how: named() },
        "TargetSelector" => Node::Select { of: of(), how: Choice::Nearest { to: f.idx("m_parameterNodeIdx"), place: f.num("m_positionScoreWeight", 1.0), turn: f.num("m_orientationScoreWeight", 1.0), world: f.yes("m_isWorldSpaceTarget") } },
        "SpeedScale" => Node::Rate { child, how: Rate::Times(input) },
        "DurationScale" => Node::Rate { child, how: Rate::Lasts(input, f.num("m_defaultInputValue", 0.0)) },
        "VelocityBasedSpeedScale" => Node::Rate { child, how: Rate::Moves(input, f.num("m_defaultInputValue", 0.0)) },
        "LayerBlend" => Node::Layers { base: f.idx("m_baseNodeIdx"), base_root: f.yes("m_onlySampleBaseRootMotion"), layers: f.list("m_layerDefinitions").iter().map(|l| { let l = F(l); Layer {
            input: l.idx("m_inputNodeIdx"), weight: l.idx("m_weightValueNodeIdx"), mask: l.idx("m_boneMaskValueNodeIdx"), root: l.idx("m_rootMotionWeightValueNodeIdx"),
            op: match l.int("m_blendMode", 0) { 1 | 4 => Op::Additive, 2 | 5 => Op::ModelSpace, 3 => Op::ModelRotation, _ => Op::Lerp },
            synced: l.yes("m_isSynchronized"), quiet: l.yes("m_ignoreEvents"), machine: l.yes("m_isStateMachineLayer") } }).collect() },
        "State" => Node::State { child, off: f.yes("m_isOffState"), weight: f.idx("m_layerWeightNodeIdx"), mask: f.idx("m_layerBoneMaskNodeIdx"), root: f.idx("m_layerRootMotionWeightNodeIdx"), enter: f.ids("m_entryEvents"), stay: f.ids("m_fullyInStateEvents"), leave: f.ids("m_exitEvents"),
            elapsed: timed("m_timedElapsedEvents"), left: timed("m_timedRemainingEvents"), actual: f.yes("m_useActualElapsedTimeInStateForTimedEvents") },
        "StateMachine" => Node::Machine { first: f.int("m_defaultStateIndex", 0).max(0) as usize, states: f.list("m_stateDefinition").iter().map(|s| { let s = F(s); StateOf {
            node: s.int("m_stateNodeIdx", -1) as usize, entry: s.idx("m_entryConditionNodeIdx"),
            routes: s.list("m_transitionDefinition").iter().map(|t| { let t = F(t); Route { to: t.int("m_targetStateIdx", -1) as usize, node: t.int("m_transitionNodeIdx", -1) as usize, when: t.idx("m_conditionNodeIdx"), forced: t.yes("m_canBeForced") } }).collect() } }).collect() },
        "Transition" => Node::Transition { to: f.int("m_targetStateNodeIdx", -1) as usize, time: f.num("m_duration", 0.0), or: f.idx("m_durationOverrideNodeIdx"), offset: f.num("m_timeOffset", 0.0), or_offset: f.idx("m_timeOffsetOverrideNodeIdx"), how: f.int("m_blendWeightEasingOp", 0), root: f.int("m_rootMotionBlend", 0),
            options: f.int("m_transitionOptions", 0) as u32, sync: f.idx("m_targetSyncIDNodeIdx"), mask: f.idx("m_startBoneMaskNodeIdx"), mask_in: f.num("m_boneMaskBlendInTimePercentage", 0.0) },
        "ReferencedGraph" => Node::Graph { index: f.idx("m_referencedGraphIdx"), fallback: f.idx("m_fallbackNodeIdx") },
        "TwoBoneIK" => Node::TwoBone { child, target: f.idx("m_effectorTargetNodeIdx"), enable: f.idx("m_enableNodeIdx"), weight: f.idx("m_weightNodeIdx"), bone: f.id("m_effectorBoneID"), blend: f.num("m_blendTime", 0.0), world: f.yes("m_isTargetInWorldSpace"), chain: f.num("m_chainRotationWeight", 0.0), pole: f.idx("m_poleTargetNodeIdx"), swivel: f.num("m_swivelOffset", 0.0), as_pose: f.int("m_blendMode", 0) == 1 },
        "FootIK" => Node::Feet { child, bones: [f.id("m_leftFootBoneID"), f.id("m_rightFootBoneID")], targets: [f.idx("m_leftTargetNodeIdx"), f.idx("m_rightTargetNodeIdx")], poles: [f.idx("m_leftPoleNodeIdx"), f.idx("m_rightPoleNodeIdx")], enable: f.idx("m_enableNodeIdx"), blend: f.num("m_blendTime", 0.0), world: f.yes("m_isTargetInWorldSpace"), swivel: f.num("m_swivelOffset", 0.0), as_pose: f.int("m_blendMode", 0) == 1 },
        "LookAtChain" => Node::LookAt { child, pitch: f.idx("m_pitchNodeIdx"), yaw: f.idx("m_yawNodeIdx"), target: f.idx("m_targetNodeIdx"), place: f.idx("m_positionNodeIdx"), world: f.yes("m_isWorldSpaceTarget"), weight: f.idx("m_weightNodeIdx"), bone: f.id("m_referenceBoneID"), turn: f.turn("m_referenceRotation"), bones: f.ids("m_boneIDs").into_iter().zip(f.floats("m_weights")).collect(), limits: (f.num("m_pitchLimit", 180.0), f.num("m_yawLimit", 180.0)) },
        // a weapon aimed, and a clip's root motion bent to a target: played as they are
        "AimIK" => { crate::trace::note("animation: an Aim IK node leaves its pose as it is"); Node::Pass(child) }
        "OrientationWarp" | "TargetWarp" => { crate::trace::note("animation: a warp node leaves its clip's root motion as it is"); Node::Pass(f.idx("m_clipReferenceNodeIdx")) }
        "RootMotionOverride" => Node::Drive { child, velocity: f.idx("m_desiredMovingVelocityNodeIdx"), facing: f.idx("m_desiredFacingDirectionNodeIdx"), flags: f.int("m_overrideFlags", 0) as u32, limit: f.num("m_maxLinearVelocity", -1.0), turn_limit: f.num("m_maxAngularVelocity", -1.0), or: f.idx("m_linearVelocityLimitNodeIdx"), or_turn: f.idx("m_angularVelocityLimitNodeIdx") },
        _ => return Err(format!("a {class}, which isn't known")),
    })
}

impl Graph {
    pub fn read(name: &str, v: &Value) -> Result<Graph, String> {
        let d = v.get("m_graphDefinition").ok_or("no definition")?;
        let f = F(d);
        let nodes = f.list("m_nodeDefinitions").iter().map(node).collect::<Result<Vec<_>, _>>()?;
        let raw = f.list("m_nodeDefinitions");
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let parameters = f.ids("m_controlParameterIDs").into_iter().enumerate().map(|(i, id)| (id, nodes.get(i).map_or(Kind::Unknown, Node::kind), raw.get(i).and_then(|n| n.get("m_defaultValue")).cloned().unwrap_or(Value::Null))).collect();
        let mut persistent = vec![false; nodes.len()];
        for i in f.indices("m_persistentNodeIndices") { if let Some(p) = persistent.get_mut(i as usize) { *p = true; } }
        let root = F(v);
        let g = Graph {
            name: name.to_string(), skeleton: v.get("m_skeleton").cloned().unwrap_or(Value::Null), root: f.int("m_rootNodeIdx", 0) as usize, parameters, persistent,
            virtuals: f.ids("m_virtualParameterIDs").into_iter().zip(f.indices("m_virtualParameterNodeIndices").into_iter().map(|i| i as usize)).collect(),
            clips: root.list("m_animationSlots").to_vec(),
            graphs: root.list("m_referencedGraphs").iter().map(|r| (r.get("m_graph").cloned().unwrap_or(Value::Null), text(r, "m_variation"))).collect(),
            slots: f.list("m_externalGraphSlots").iter().map(|s| { let s = F(s); (s.id("m_slotID"), s.int("m_nodeIdx", -1) as usize) }).collect(),
            described: root.list("m_parameters").iter().map(|p| { let q = F(p); Described { name: cs(&text(p, "m_name")), kind: q.int("m_type", 0) as i32, min: q.num("m_min", 0.0), max: q.num("m_max", 0.0), options: q.list("m_options").iter().filter_map(Value::as_str).map(cs).collect() } }).collect(),
            variation: cs(&text(v, "m_variationID")), model: cs(&text(v, "m_modelName")), nodes,
        };
        g.check()?;
        for s in f.list("m_externalPoseSlots") { if !matches!(g.nodes.get(F(s).int("m_nodeIdx", -1) as usize), Some(Node::External)) { return Err("an external pose slot on another node".into()); } }
        Ok(g)
    }

    /// What a node gives, through the virtual parameters in between.
    pub fn kind(&self, i: usize) -> Kind {
        let mut at = i;
        for _ in 0..64 { match self.nodes.get(at) { Some(Node::Virtual(c)) => at = *c as usize, Some(n) => return n.kind(), None => return Kind::Unknown } }
        Kind::Unknown
    }

    /// Every node names nodes that are there and give what it takes.
    fn check(&self) -> Result<(), String> {
        let must = |i: Idx, k: Kind| -> Result<(), String> {
            if i < 0 || self.kind(i as usize) != k { Err(format!("a node takes a {k:?} from node {i}")) } else { Ok(()) }
        };
        let may = |i: Idx, k: Kind| if i == -1 { Ok(()) } else { must(i, k) };
        let all = |of: &[Idx], k: Kind| of.iter().try_for_each(|&i| must(i, k));
        let clip = |i: Idx| if self.nodes.get(i as usize).is_some_and(Node::is_clip) { Ok(()) } else { Err(format!("node {i} isn't a clip")) };
        let state = |i: Idx| if i == -1 || matches!(self.nodes.get(i as usize), Some(Node::State { .. })) { Ok(()) } else { Err(format!("node {i} isn't a state")) };
        use Kind::{Bool as B, Float as Fl, Id as I, Mask as M, Pose as P, Target as T, Vector as V};
        must(self.root as Idx, P)?;
        for (i, n) in self.nodes.iter().enumerate() {
            use Node::*;
            let r = match n {
                Not(a) => must(*a, B),
                And(a) | Or(a) => all(a, B),
                Cached { from, kind, .. } => must(*from, *kind),
                Compare { a, b, .. } => must(*a, Fl).and(may(*b, Fl)),
                Within { a, .. } | Clamp(a, ..) | Remap(a, _) | Ease { a, .. } | Spring { a, .. } | Curve(a, _) | Angle(a, _) => must(*a, Fl),
                Math { a, b, .. } => must(*a, Fl).and(may(*b, Fl)),
                Switch { when, yes, no, .. } => must(*when, B).and(may(*yes, Fl)).and(may(*no, Fl)),
                Cases { when, values, .. } => all(when, B).and(if when.len() == values.len() { Ok(()) } else { Err("as many values as conditions".into()) }),
                Is { a, .. } | IdToFloat { a, .. } => must(*a, I),
                IdSwitch { when, yes, no, .. } => may(*when, B).and(may(*yes, I)).and(may(*no, I)),
                IdCases { when, values, .. } => all(when, B).and(if when.len() == values.len() { Ok(()) } else { Err("as many IDs as conditions".into()) }),
                VectorInfo(a, _) | VectorNegate(a) => must(*a, V),
                VectorOf { base, x, y, z } => may(*base, V).and(may(*x, Fl)).and(may(*y, Fl)).and(may(*z, Fl)),
                TargetSet(a) | TargetPoint(a, _) => must(*a, T),
                TargetInfo { a, from, .. } => must(*a, T).and(may(*from, T)),
                TargetOffset { a, by, .. } => must(*a, T).and(may(*by, V)),
                MaskBlend { a, b, by } => must(*a, M).and(must(*b, M)).and(must(*by, Fl)),
                MaskCases { by, masks, other, .. } => must(*by, I).and(all(masks, M)).and(may(*other, M)),
                MaskSwitch { when, yes, no, .. } => must(*when, B).and(may(*yes, M)).and(may(*no, M)),
                Done { state: s, or, .. } | Time { state: s, or, .. } => state(*s).and(may(*or, Fl)),
                GraphEvents { state: s, .. } | IdEvents { state: s, .. } | SyncAt { state: s, .. } | SyncId(s) | SyncTime(s, _) => state(*s),
                Clip { slot, reverse, reset, .. } => may(*reverse, B).and(may(*reset, B)).and(self.has_clip(*slot)),
                TimedClip { slot, reverse, time, .. } => may(*reverse, B).and(must(*time, Fl)).and(self.has_clip(*slot)),
                Pose { slot, time, .. } => may(*time, Fl).and(self.has_clip(*slot)),
                Pass(c) => must(*c, P),
                Blend { by, of, ranges, .. } => must(*by, Fl).and(all(of, P)).and(if !of.is_empty() && ranges.iter().all(|r| r.0 < of.len() && r.1 < of.len()) { Ok(()) } else { Err("a blend range past its sources".into()) }),
                Blend2 { x, y, of, at, triangles, hull, .. } => must(*x, Fl).and(must(*y, Fl)).and(all(of, P)).and(if !of.is_empty() && at.len() == of.len() && triangles.len() % 3 == 0 && triangles.iter().chain(hull).all(|&i| i < of.len()) { Ok(()) } else { Err("a blend space past its sources".into()) }),
                SpeedBlend { by, of } => must(*by, Fl).and(of.iter().try_for_each(|&c| clip(c))).and(if of.is_empty() { Err("nothing to blend".into()) } else { Ok(()) }),
                Select { of, how } => all(of, P).and(match how {
                    Choice::First(w) => all(w, B).and(if w.len() == of.len() { Ok(()) } else { Err("as many conditions as options".into()) }),
                    Choice::Number { by, weights } => must(*by, Fl).and(if weights.as_ref().is_none_or(|w| w.len() == of.len()) { Ok(()) } else { Err("as many weights as options".into()) }),
                    Choice::Named { by, ids, fallback } => must(*by, I).and(may(*fallback, P)).and(if ids.len() == of.len() { Ok(()) } else { Err("as many IDs as options".into()) }),
                    Choice::Nearest { to, .. } => must(*to, T),
                }),
                Rate { child, how } => must(*child, P).and(match how { self::Rate::Times(a) => must(*a, Fl), self::Rate::Lasts(a, _) => may(*a, Fl), self::Rate::Moves(a, _) => may(*a, Fl).and(clip(*child)) }),
                Layers { base, layers, .. } => must(*base, P).and(layers.iter().try_for_each(|l| must(l.input, P).and(may(l.weight, Fl)).and(may(l.mask, M)).and(may(l.root, Fl)))),
                State { child, off, weight, mask, root, .. } => (if *off { may(*child, P) } else { must(*child, P) }).and(may(*weight, Fl)).and(may(*mask, M)).and(may(*root, Fl)),
                Machine { states, first } => if *first >= states.len() { Err("a default state past its states".into()) } else {
                    states.iter().try_for_each(|s| if !matches!(self.nodes.get(s.node), Some(State { .. })) { Err("a state that isn't one".into()) } else {
                        may(s.entry, B).and(s.routes.iter().try_for_each(|r| if r.to >= states.len() || !matches!(self.nodes.get(r.node), Some(Transition { .. })) { Err("a route to nowhere".into()) } else { must(r.when, B) }))
                    })
                },
                Transition { or, or_offset, sync, mask, .. } => may(*or, Fl).and(may(*or_offset, Fl)).and(may(*sync, I)).and(may(*mask, M)),
                Graph { fallback, .. } => may(*fallback, P),
                TwoBone { child, target, enable, weight, pole, .. } => must(*child, P).and(must(*target, T)).and(may(*enable, B)).and(may(*weight, Fl)).and(may(*pole, T)),
                Feet { child, targets, poles, enable, .. } => must(*child, P).and(may(targets[0], T)).and(may(targets[1], T)).and(may(poles[0], T)).and(may(poles[1], T)).and(may(*enable, B)),
                LookAt { child, pitch, yaw, target, place, weight, .. } => must(*child, P).and(may(*pitch, Fl)).and(may(*yaw, Fl)).and(may(*target, T)).and(may(*place, V)).and(may(*weight, Fl)),
                Drive { child, velocity, facing, or, or_turn, .. } => must(*child, P).and(may(*velocity, V)).and(may(*facing, V)).and(may(*or, Fl)).and(may(*or_turn, Fl)),
                NoEvent(_, _, _, or) => may(*or, Fl),
                SlotFilled(g) => if matches!(self.nodes.get(*g as usize), Some(Graph { .. })) { Ok(()) } else { Err("a slot that isn't a graph's".into()) },
                Virtual(_) if self.kind(i) == Kind::Unknown => Err("a virtual parameter of nothing".into()),
                _ => Ok(()),
            };
            r.map_err(|e| format!("node {i}: {e}"))?;
        }
        if self.slots.iter().any(|(_, n)| !matches!(self.nodes.get(*n), Some(Node::Graph { .. }))) { return Err("an external graph slot on another node".into()); }
        if self.virtuals.iter().any(|(_, n)| *n >= self.nodes.len()) { return Err("a virtual parameter past the nodes".into()); }
        self.no_circles()
    }

    fn has_clip(&self, slot: usize) -> Result<(), String> { if slot < self.clips.len() { Ok(()) } else { Err(format!("no clip in slot {slot}")) } }

    /// No node is under itself: a pose or a value that waits for itself never comes.
    fn no_circles(&self) -> Result<(), String> {
        // 0 not seen, 1 being walked, 2 done
        let mut seen = vec![0u8; self.nodes.len()];
        for start in 0..self.nodes.len() {
            let mut stack = vec![(start, 0usize)];
            while let Some((i, k)) = stack.pop() {
                if k == 0 { if seen[i] == 2 { continue; } seen[i] = 1; }
                let under = self.under(i);
                match under.get(k) {
                    Some(&c) => { stack.push((i, k + 1)); match seen[c] { 1 => return Err(format!("node {c} is under itself")), 0 => stack.push((c, 0)), _ => {} } }
                    None => seen[i] = 2,
                }
            }
        }
        Ok(())
    }

    /// The nodes one reads or plays. (A state a condition asks about is only looked at.)
    pub fn under(&self, i: usize) -> Vec<usize> {
        use Node::*;
        let v: Vec<Idx> = match &self.nodes[i] {
            Virtual(a) | Not(a) | Within { a, .. } | Clamp(a, ..) | Remap(a, _) | Ease { a, .. } | Spring { a, .. } | Curve(a, _) | Angle(a, _) | Is { a, .. } | IdToFloat { a, .. } | VectorInfo(a, _) | VectorNegate(a) | TargetSet(a) | TargetPoint(a, _) | Pass(a) | Cached { from: a, .. } => vec![*a],
            And(a) | Or(a) => a.clone(),
            Compare { a, b, .. } | Math { a, b, .. } => vec![*a, *b],
            Switch { when, yes, no, .. } | IdSwitch { when, yes, no, .. } | MaskSwitch { when, yes, no, .. } => vec![*when, *yes, *no],
            Cases { when, .. } | IdCases { when, .. } => when.clone(),
            VectorOf { base, x, y, z } => vec![*base, *x, *y, *z],
            TargetInfo { a, from, .. } => vec![*a, *from],
            TargetOffset { a, by, .. } => vec![*a, *by],
            MaskBlend { a, b, by } => vec![*a, *b, *by],
            MaskCases { by, masks, other, .. } => masks.iter().copied().chain([*by, *other]).collect(),
            Done { or, .. } | Time { or, .. } | NoEvent(_, _, _, or) => vec![*or],
            Clip { reverse, reset, .. } => vec![*reverse, *reset],
            TimedClip { reverse, time, .. } => vec![*reverse, *time],
            Pose { time, .. } => vec![*time],
            Blend { by, of, .. } | SpeedBlend { by, of } => of.iter().copied().chain([*by]).collect(),
            Blend2 { x, y, of, .. } => of.iter().copied().chain([*x, *y]).collect(),
            Select { of, how } => of.iter().copied().chain(match how { Choice::First(w) => w.clone(), Choice::Number { by, .. } => vec![*by], Choice::Named { by, fallback, .. } => vec![*by, *fallback], Choice::Nearest { to, .. } => vec![*to] }).collect(),
            Rate { child, how } => vec![*child, match how { self::Rate::Times(a) | self::Rate::Lasts(a, _) | self::Rate::Moves(a, _) => *a }],
            Layers { base, layers, .. } => layers.iter().flat_map(|l| [l.input, l.weight, l.mask, l.root]).chain([*base]).collect(),
            State { child, weight, mask, root, .. } => vec![*child, *weight, *mask, *root],
            Machine { states, .. } => states.iter().flat_map(|s| s.routes.iter().flat_map(|r| [r.when, r.node as Idx]).chain([s.node as Idx, s.entry])).collect(),
            Transition { or, or_offset, sync, mask, .. } => vec![*or, *or_offset, *sync, *mask],
            Graph { fallback, .. } => vec![*fallback],
            TwoBone { child, target, enable, weight, pole, .. } => vec![*child, *target, *enable, *weight, *pole],
            Feet { child, targets, poles, enable, .. } => vec![*child, targets[0], targets[1], poles[0], poles[1], *enable],
            LookAt { child, pitch, yaw, target, place, weight, .. } => vec![*child, *pitch, *yaw, *target, *place, *weight],
            Drive { child, velocity, facing, or, or_turn, .. } => vec![*child, *velocity, *facing, *or, *or_turn],
            _ => Vec::new(),
        };
        v.into_iter().filter(|&i| i >= 0 && (i as usize) < self.nodes.len()).map(|i| i as usize).collect()
    }
}
