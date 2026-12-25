//! Amanatides-Woo voxel traversal for accurate block targeting.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub block: [i32; 3],
    /// Last empty voxel before the hit; useful for placing an adjacent block.
    pub previous: [i32; 3],
    /// Face normal pointing from the hit voxel toward the previous voxel.
    pub normal: [i32; 3],
    pub distance: f32,
}

pub fn cast_voxels(
    origin: [f32; 3],
    direction: [f32; 3],
    max_distance: f32,
    is_solid: impl Fn(i32, i32, i32) -> bool,
) -> Option<RayHit> {
    let length = (direction[0] * direction[0]
        + direction[1] * direction[1]
        + direction[2] * direction[2]).sqrt();
    if !length.is_finite() || length <= f32::EPSILON || max_distance <= 0.0 {
        return None;
    }
    let dir = [direction[0] / length, direction[1] / length, direction[2] / length];
    let mut cell = [origin[0].floor() as i32, origin[1].floor() as i32, origin[2].floor() as i32];
    if is_solid(cell[0], cell[1], cell[2]) {
        return Some(RayHit { block: cell, previous: cell, normal: [0; 3], distance: 0.0 });
    }

    let mut step = [0_i32; 3];
    let mut delta = [f32::INFINITY; 3];
    let mut next = [f32::INFINITY; 3];
    for axis in 0..3 {
        if dir[axis] > 0.0 {
            step[axis] = 1;
            delta[axis] = 1.0 / dir[axis];
            next[axis] = ((cell[axis] as f32 + 1.0) - origin[axis]) / dir[axis];
        } else if dir[axis] < 0.0 {
            step[axis] = -1;
            delta[axis] = -1.0 / dir[axis];
            next[axis] = (origin[axis] - cell[axis] as f32) / -dir[axis];
        }
    }

    let mut previous = cell;
    let mut normal = [0_i32; 3];
    loop {
        let axis = if next[0] <= next[1] && next[0] <= next[2] {
            0
        } else if next[1] <= next[2] {
            1
        } else {
            2
        };
        let distance = next[axis];
        if !distance.is_finite() || distance > max_distance {
            return None;
        }
        previous = cell;
        cell[axis] += step[axis];
        normal = [0; 3];
        normal[axis] = -step[axis];
        next[axis] += delta[axis];
        if is_solid(cell[0], cell[1], cell[2]) {
            return Some(RayHit { block: cell, previous, normal, distance });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_first_block_on_positive_axis() {
        let hit = cast_voxels([0.5, 1.5, 0.5], [1.0, 0.0, 0.0], 8.0,
            |x, y, z| x == 3 && y == 1 && z == 0).unwrap();
        assert_eq!(hit.block, [3, 1, 0]);
        assert_eq!(hit.previous, [2, 1, 0]);
        assert_eq!(hit.normal, [-1, 0, 0]);
        assert!((hit.distance - 2.5).abs() < 0.0001);
    }

    #[test]
    fn handles_negative_direction_and_fractional_origin() {
        let hit = cast_voxels([3.75, 0.5, 0.5], [-1.0, 0.0, 0.0], 5.0,
            |x, y, z| x == 1 && y == 0 && z == 0).unwrap();
        assert_eq!(hit.block, [1, 0, 0]);
        assert_eq!(hit.previous, [2, 0, 0]);
        assert_eq!(hit.normal, [1, 0, 0]);
    }

    #[test]
    fn rejects_zero_direction_and_out_of_range_hits() {
        assert!(cast_voxels([0.0; 3], [0.0; 3], 5.0, |_, _, _| true).is_none());
        assert!(cast_voxels([0.5; 3], [1.0, 0.0, 0.0], 1.0,
            |x, _, _| x == 3).is_none());
    }

    #[test]
    fn reports_block_containing_ray_origin() {
        let hit = cast_voxels([1.2, 2.3, 3.4], [0.0, 0.0, 1.0], 5.0,
            |x, y, z| x == 1 && y == 2 && z == 3).unwrap();
        assert_eq!(hit.block, [1, 2, 3]);
        assert_eq!(hit.distance, 0.0);
    }
}
