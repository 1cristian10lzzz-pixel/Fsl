//! CPU greedy meshing for fixed-size voxel chunks.
//! The lookup callback must return neighboring chunk blocks for out-of-range
//! coordinates; returning Air is a valid fallback while a neighbor is absent.

use crate::world::{BlockId, CHUNK_SIZE, WORLD_HEIGHT};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MeshQuad {
    pub origin: [i32; 3],
    pub axis: u8,
    pub sign: i8,
    pub width: u8,
    pub height: u8,
    pub block: BlockId,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GreedyMesh {
    pub quads: Vec<MeshQuad>,
}

impl GreedyMesh {
    pub fn visible_face_area(&self) -> usize {
        self.quads.iter().map(|quad| quad.width as usize * quad.height as usize).sum()
    }
}

#[inline]
fn renderable(block: BlockId) -> bool {
    block != BlockId::Air
}

#[inline]
fn occludes(block: BlockId) -> bool {
    block != BlockId::Air && block != BlockId::Water
}

/// Builds merged face rectangles. Adjacent opaque blocks do not emit internal
/// faces; water remains non-occluding so shore and underwater interfaces show.
pub fn build_greedy_mesh(
    mut block_at: impl FnMut(i32, i32, i32) -> BlockId,
) -> GreedyMesh {
    let dims = [CHUNK_SIZE as i32, WORLD_HEIGHT as i32, CHUNK_SIZE as i32];
    let mut output = GreedyMesh::default();

    for axis in 0..3 {
        let u = (axis + 1) % 3;
        let v = (axis + 2) % 3;
        for slice in -1..dims[axis] {
            let mut mask = vec![None::<(BlockId, i8)>; (dims[u] * dims[v]) as usize];
            for j in 0..dims[v] {
                for i in 0..dims[u] {
                    let mut a = [0_i32; 3];
                    a[axis] = slice;
                    a[u] = i;
                    a[v] = j;
                    let mut b = a;
                    b[axis] += 1;
                    let block_a = block_at(a[0], a[1], a[2]);
                    let block_b = block_at(b[0], b[1], b[2]);
                    let water_pair = block_a == BlockId::Water && block_b == BlockId::Water;
                    let face = if !water_pair && renderable(block_a) && !occludes(block_b) {
                        Some((block_a, 1))
                    } else if !water_pair && renderable(block_b) && !occludes(block_a) {
                        Some((block_b, -1))
                    } else {
                        None
                    };
                    mask[(i + j * dims[u]) as usize] = face;
                }
            }

            for j in 0..dims[v] {
                let mut i = 0;
                while i < dims[u] {
                    let index = (i + j * dims[u]) as usize;
                    let Some((block, sign)) = mask[index] else {
                        i += 1;
                        continue;
                    };
                    let mut width = 1;
                    while i + width < dims[u]
                        && mask[(i + width + j * dims[u]) as usize] == Some((block, sign))
                    {
                        width += 1;
                    }
                    let mut height = 1;
                    'grow: while j + height < dims[v] {
                        for k in 0..width {
                            if mask[(i + k + (j + height) * dims[u]) as usize] != Some((block, sign)) {
                                break 'grow;
                            }
                        }
                        height += 1;
                    }
                    let mut origin = [0_i32; 3];
                    origin[axis] = slice + 1;
                    origin[u] = i;
                    origin[v] = j;
                    output.quads.push(MeshQuad {
                        origin,
                        axis: axis as u8,
                        sign,
                        width: width as u8,
                        height: height as u8,
                        block,
                    });
                    for row in 0..height {
                        for column in 0..width {
                            mask[(i + column + (j + row) * dims[u]) as usize] = None;
                        }
                    }
                    i += width;
                }
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_chunk_emits_no_faces() {
        let mesh = build_greedy_mesh(|_, _, _| BlockId::Air);
        assert!(mesh.quads.is_empty());
        assert_eq!(mesh.visible_face_area(), 0);
    }

    #[test]
    fn one_block_emits_six_faces() {
        let mesh = build_greedy_mesh(|x, y, z| {
            if [x, y, z] == [0, 0, 0] { BlockId::Stone } else { BlockId::Air }
        });
        assert_eq!(mesh.quads.len(), 6);
        assert_eq!(mesh.visible_face_area(), 6);
    }

    #[test]
    fn adjacent_blocks_merge_and_hide_internal_face() {
        let mesh = build_greedy_mesh(|x, y, z| {
            if (x == 0 || x == 1) && y == 0 && z == 0 { BlockId::Stone } else { BlockId::Air }
        });
        assert_eq!(mesh.quads.len(), 6);
        assert_eq!(mesh.visible_face_area(), 10);
        assert!(mesh.quads.iter().any(|quad| quad.width == 2 || quad.height == 2));
    }

    #[test]
    fn solid_two_cube_volume_becomes_six_rectangles() {
        let mesh = build_greedy_mesh(|x, y, z| {
            if (0..2).contains(&x) && (0..2).contains(&y) && (0..2).contains(&z) {
                BlockId::Dirt
            } else {
                BlockId::Air
            }
        });
        assert_eq!(mesh.quads.len(), 6);
        assert_eq!(mesh.visible_face_area(), 24);
    }

    #[test]
    fn neighboring_chunk_suppresses_boundary_seam() {
        let mesh = build_greedy_mesh(|x, y, z| {
            if x == 15 && y == 0 && z == 0 { BlockId::Stone }
            else if x == 16 && y == 0 && z == 0 { BlockId::Stone }
            else { BlockId::Air }
        });
        assert_eq!(mesh.quads.len(), 5);
        assert_eq!(mesh.visible_face_area(), 5);
    }

    #[test]
    fn water_does_not_occlude_solid_faces() {
        let mesh = build_greedy_mesh(|x, y, z| {
            if [x, y, z] == [0, 0, 0] { BlockId::Stone }
            else if [x, y, z] == [1, 0, 0] { BlockId::Water }
            else { BlockId::Air }
        });
        assert_eq!(mesh.visible_face_area(), 11);
    }

    #[test]
    fn adjacent_water_blocks_hide_their_internal_face() {
        let mesh = build_greedy_mesh(|x, y, z| {
            if (x == 0 || x == 1) && y == 0 && z == 0 { BlockId::Water } else { BlockId::Air }
        });
        assert_eq!(mesh.visible_face_area(), 10);
    }
}
