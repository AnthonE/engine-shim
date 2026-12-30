//! Limbs bent to reach, heads turned to look: poses changed in the model's space.
use rapier3d::math::{Rotation, Vector};

use super::res::{mix, to_model, Skeleton};
use crate::animation::Xf;

/// The shortest turn from one direction to another.
fn between(a: Vector, b: Vector) -> Rotation {
    let (a, b) = (a.normalize_or_zero(), b.normalize_or_zero());
    if a == Vector::ZERO || b == Vector::ZERO { return Rotation::IDENTITY; }
    let d = a.dot(b);
    if d < -0.999_999 { return Rotation::from_axis_angle(across(a), std::f32::consts::PI); }
    let c = a.cross(b);
    Rotation::from_xyzw(c.x, c.y, c.z, 1.0 + d).normalize()
}
/// Some direction square to one.
fn across(a: Vector) -> Vector { a.cross(if a.x.abs() < 0.8 { Vector::X } else { Vector::Y }).normalize() }

/// The two bones above `bone` bent so that it is at `target` (the model's
/// space; as near as they reach), turned as it is, by `amount` (0 to 1).
/// `pole`: where the middle one points; none: where it did.
pub fn two_bone(s: &Skeleton, pose: &mut [Xf], bone: usize, target: &Xf, pole: Option<Vector>, swivel: f32, amount: f32) {
    let b = s.parents[bone];
    if b < 0 || amount <= 0.0 { return; }
    let a = s.parents[b as usize];
    if a < 0 { return; }
    let (a, b) = (a as usize, b as usize);
    let model = to_model(&s.parents, pose);
    let (pa, pb, pc) = (model[a].pos, model[b].pos, model[bone].pos);
    let goal = Xf { scale: model[bone].scale, ..mix(&model[bone], target, amount) };
    let (la, lb) = ((pb - pa).length(), (pc - pb).length());
    if la < 1e-5 || lb < 1e-5 { return; }
    let to = goal.pos - pa;
    let dir = if to.length() > 1e-5 { to.normalize() } else { (pc - pa).normalize_or(Vector::X) };
    let d = to.length().clamp((la - lb).abs() + 1e-4, la + lb - 1e-4);
    // which way the middle goes, square to the way there
    let square = |v: Vector| { let v = v - dir * v.dot(dir); (v.length() > 1e-4).then(|| v.normalize()) };
    let side = pole.and_then(|p| square(p - pa)).or_else(|| square(between(pc - pa, dir) * (pb - pa))).unwrap_or_else(|| across(dir));
    let side = Rotation::from_axis_angle(dir, swivel.to_radians()) * side;
    let along = (la * la + d * d - lb * lb) / (2.0 * d);
    let mid = pa + dir * along + side * (la * la - along * along).max(0.0).sqrt();
    let ra = between(pb - pa, mid - pa) * model[a].rot;
    let rb = {
        // where the elbow's turn takes the hand, once the shoulder has turned
        let q = between(pb - pa, mid - pa);
        between(q * (pc - pb), pa + dir * d - mid) * (q * model[b].rot)
    };
    let above = if s.parents[a] >= 0 { model[s.parents[a] as usize].rot } else { Rotation::IDENTITY };
    pose[a].rot = (above.inverse() * ra).normalize();
    pose[b].rot = (ra.inverse() * rb).normalize();
    pose[bone].rot = (rb.inverse() * goal.rot).normalize();
}

/// Which way a pitch and a yaw (degrees; down is more pitch) look.
pub fn way(pitch: f32, yaw: f32) -> Vector {
    let ((sp, cp), (sy, cy)) = (pitch.to_radians().sin_cos(), yaw.to_radians().sin_cos());
    Vector::new(cp * cy, cp * sy, -sp)
}
pub fn angles(v: Vector) -> (f32, f32) { (-v.z.atan2(v.x.hypot(v.y)).to_degrees(), v.y.atan2(v.x).to_degrees()) }
/// An angle, from -180 to 180.
pub fn near(a: f32) -> f32 { let a = (a + 180.0).rem_euclid(360.0) - 180.0; if a == -180.0 { 180.0 } else { a } }

/// The bones turned so that `gaze` (a direction, the model's space) goes
/// towards `want`, no further than `limits` (pitch, yaw), each by its weight.
pub fn look(s: &Skeleton, pose: &mut [Xf], bones: &[(usize, f32)], gaze: Vector, want: Vector, limits: (f32, f32), amount: f32) {
    let ((p0, y0), (p1, y1)) = (angles(gaze), angles(want));
    let (dp, dy) = (near(p1 - p0), near(y1 - y0));
    let want = if dp.abs() > limits.0 || dy.abs() > limits.1 { way(p0 + dp.clamp(-limits.0, limits.0), y0 + dy.clamp(-limits.1, limits.1)) } else { want };
    let turn = between(gaze, want);
    let old = to_model(&s.parents, pose);
    let mut new = old.clone();
    for i in 0..pose.len() {
        let p = s.parents[i];
        if p >= 0 { new[i] = new[p as usize].to_world(&pose[i]); }
        if let Some((_, w)) = bones.iter().find(|b| b.0 == i) {
            // its whole turn, whatever those above it have done of it
            new[i].rot = (Rotation::IDENTITY.slerp(turn, w * amount) * old[i].rot).normalize();
            pose[i].rot = if p >= 0 { (new[p as usize].rot.inverse() * new[i].rot).normalize() } else { new[i].rot };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm() -> Skeleton {
        let at = |x: f32, z: f32| Xf { pos: Vector::new(x, 0.0, z), ..Xf::IDENTITY };
        Skeleton::new("arm", ["root", "shoulder", "elbow", "hand", "finger"].map(String::from).to_vec(), vec![-1, 0, 1, 2, 3], vec![at(0.0, 0.0), at(0.0, 50.0), at(10.0, 0.5), at(10.0, 0.0), at(2.0, 0.0)], vec![]).unwrap()
    }

    #[test]
    fn a_hand_reaches_and_turns() {
        let s = arm();
        for (at, pole) in [(Vector::new(12.0, 0.0, 50.0), None), (Vector::new(0.0, 9.0, 58.0), None), (Vector::new(3.0, -8.0, 45.0), Some(Vector::new(0.0, 0.0, 200.0))), (Vector::new(-12.0, 0.0, 50.0), None)] {
            let mut pose = s.reference.clone();
            let goal = Xf { pos: at, rot: Rotation::from_rotation_z(1.2), scale: Vector::ONE };
            two_bone(&s, &mut pose, 3, &goal, pole, 0.0, 1.0);
            let m = to_model(&s.parents, &pose);
            assert!((m[3].pos - at).length() < 0.01 && m[3].rot.dot(goal.rot).abs() > 0.9999, "{:?}", m[3]);
            // the bones are as long as they were
            assert!(pose.iter().zip(&s.reference).all(|(a, b)| a.pos == b.pos));
            if pole.is_some() { assert!(m[2].pos.z > 50.0, "the elbow is up: {:?}", m[2].pos); }
        }
        // past its reach: straight, that way
        let mut pose = s.reference.clone();
        two_bone(&s, &mut pose, 3, &Xf { pos: Vector::new(0.0, 100.0, 50.0), ..Xf::IDENTITY }, None, 0.0, 1.0);
        assert!((to_model(&s.parents, &pose)[3].pos - Vector::new(0.0, 20.0125, 50.0)).length() < 0.05);
    }

    #[test]
    fn a_gaze_turns_no_further_than_it_may() {
        let s = arm();
        let gaze = |limit: f32| {
            let mut pose = s.reference.clone();
            look(&s, &mut pose, &[(3, 1.0), (2, 0.5)], Vector::X, way(-20.0, 90.0), (limit, limit), 1.0);
            let m = to_model(&s.parents, &pose);
            (angles(m[3].rot * Vector::X), angles(m[2].rot * Vector::X))
        };
        let (hand, _) = gaze(180.0);
        assert!((hand.0 + 20.0).abs() < 0.01 && (hand.1 - 90.0).abs() < 0.01, "{hand:?}");
        let (hand, elbow) = gaze(30.0);
        assert!((hand.0 + 20.0).abs() < 0.01 && (hand.1 - 30.0).abs() < 0.01, "{hand:?}");
        assert!(elbow.1 > 10.0 && elbow.1 < 20.0, "half of it: {elbow:?}");
    }
}
