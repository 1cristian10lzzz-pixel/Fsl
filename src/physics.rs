//! Deterministic, graphics-independent voxel collision primitives.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl Aabb {
    pub fn player_at(feet: [f32; 3]) -> Self {
        Self {
            min: [feet[0] - 0.30, feet[1], feet[2] - 0.30],
            max: [feet[0] + 0.30, feet[1] + 1.80, feet[2] + 0.30],
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        (0..3).all(|axis| self.min[axis] < other.max[axis] && self.max[axis] > other.min[axis])
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionResult {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub grounded: bool,
    pub hit_wall: bool,
    pub hit_ceiling: bool,
}

fn overlaps_solid(aabb: Aabb, is_solid: &impl Fn(i32, i32, i32) -> bool) -> bool {
    let min_x = aabb.min[0].floor() as i32;
    let min_y = aabb.min[1].floor() as i32;
    let min_z = aabb.min[2].floor() as i32;
    let max_x = (aabb.max[0] - 0.0001).floor() as i32;
    let max_y = (aabb.max[1] - 0.0001).floor() as i32;
    let max_z = (aabb.max[2] - 0.0001).floor() as i32;
    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                if is_solid(x, y, z) {
                    return true;
                }
            }
        }
    }
    false
}

/// Swept, axis-separated AABB movement. Substeps cap displacement to avoid
/// tunneling through one-block obstacles at high frame times or velocities.
pub fn move_player(
    feet: [f32; 3],
    velocity: [f32; 3],
    delta_seconds: f32,
    is_solid: impl Fn(i32, i32, i32) -> bool,
) -> MotionResult {
    let dt = delta_seconds.clamp(0.0, 0.05);
    let mut result = MotionResult { position: feet, velocity, ..MotionResult::default() };
    for axis in [0_usize, 2, 1] {
        let displacement = result.velocity[axis] * dt;
        let steps = (displacement.abs() / 0.20).ceil().max(1.0) as usize;
        let step = displacement / steps as f32;
        for _ in 0..steps {
            result.position[axis] += step;
            if overlaps_solid(Aabb::player_at(result.position), &is_solid) {
                result.position[axis] -= step;
                result.velocity[axis] = 0.0;
                if axis == 1 {
                    if displacement < 0.0 { result.grounded = true; }
                    if displacement > 0.0 { result.hit_ceiling = true; }
                } else {
                    result.hit_wall = true;
                }
                break;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor(x: i32, y: i32, z: i32) -> bool {
        let _ = (x, z);
        y == 0
    }

    #[test]
    fn player_stops_on_floor_and_is_grounded() {
        let result = move_player([0.0, 1.05, 0.0], [0.0, -10.0, 0.0], 0.05, floor);
        assert!(result.grounded);
        assert_eq!(result.velocity[1], 0.0);
        assert!(result.position[1] >= 1.0);
    }

    #[test]
    fn player_cannot_pass_through_wall() {
        let result = move_player(
            [0.0, 1.0, 0.0],
            [20.0, 0.0, 0.0],
            0.05,
            |x, y, z| floor(x, y, z) || (x == 1 && y >= 1 && z == 0),
        );
        assert!(result.hit_wall);
        assert_eq!(result.velocity[0], 0.0);
        assert!(result.position[0] < 0.71);
    }

    #[test]
    fn player_hits_ceiling_without_tunneling() {
        let result = move_player(
            [0.0, 1.0, 0.0],
            [0.0, 30.0, 0.0],
            0.05,
            |x, y, z| floor(x, y, z) || (x == 0 && y == 3 && z == 0),
        );
        assert!(result.hit_ceiling);
        assert_eq!(result.velocity[1], 0.0);
        assert!(result.position[1] + 1.8 <= 3.001);
    }

    #[test]
    fn frame_delta_is_clamped() {
        let short = move_player([0.0, 10.0, 0.0], [4.0, 0.0, 0.0], 0.05, |_, _, _| false);
        let long = move_player([0.0, 10.0, 0.0], [4.0, 0.0, 0.0], 1.0, |_, _, _| false);
        assert_eq!(short.position, long.position);
    }
}
