//! GPU mesh batching for greedy chunk geometry using Macroquad's 16-bit indices.

use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::{vec2, vec3, Color, Vec3};
use crate::mesh::{build_greedy_mesh, GreedyMesh};
use crate::world::BlockId;

const MAX_BATCH_VERTICES: usize = (u16::MAX as usize + 1) / 4 * 4;

fn block_color(block: BlockId, axis: u8, sign: i8) -> Color {
    let base = match block {
        BlockId::Grass => [92.0, 164.0, 78.0],
        BlockId::Dirt => [132.0, 94.0, 63.0],
        BlockId::Stone => [120.0, 126.0, 136.0],
        BlockId::Sand => [204.0, 190.0, 128.0],
        BlockId::Water => [50.0, 112.0, 190.0],
        BlockId::Air => [0.0, 0.0, 0.0],
    };
    let light = match (axis, sign) {
        (1, 1) => 1.0,
        (1, -1) => 0.52,
        (0, _) => 0.78,
        _ => 0.68,
    };
    Color::new(base[0] / 255.0 * light, base[1] / 255.0 * light, base[2] / 255.0 * light, 1.0)
}

fn point(origin: [i32; 3], axis: usize, u: usize, v: usize, du: f32, dv: f32) -> Vec3 {
    let mut p = [origin[0] as f32, origin[1] as f32, origin[2] as f32];
    p[u] += du;
    p[v] += dv;
    let _ = axis;
    vec3(p[0], p[1], p[2])
}

pub fn build_render_batches(mesh: &GreedyMesh) -> Vec<Mesh> {
    let mut output = Vec::new();
    let mut vertices = Vec::<Vertex>::new();
    let mut indices = Vec::<u16>::new();

    for quad in &mesh.quads {
        if vertices.len() + 4 > MAX_BATCH_VERTICES {
            output.push(Mesh {
                vertices: std::mem::take(&mut vertices),
                indices: std::mem::take(&mut indices),
                texture: None,
            });
        }
        let axis = quad.axis as usize;
        let u = (axis + 1) % 3;
        let v = (axis + 2) % 3;
        let width = quad.width as f32;
        let height = quad.height as f32;
        let p0 = point(quad.origin, axis, u, v, 0.0, 0.0);
        let p1 = point(quad.origin, axis, u, v, width, 0.0);
        let p2 = point(quad.origin, axis, u, v, width, height);
        let p3 = point(quad.origin, axis, u, v, 0.0, height);
        let points = if quad.sign > 0 { [p0, p1, p2, p3] } else { [p0, p3, p2, p1] };
        let color = block_color(quad.block, quad.axis, quad.sign);
        let uvs = if quad.sign > 0 {
            [vec2(0.0, 0.0), vec2(width, 0.0), vec2(width, height), vec2(0.0, height)]
        } else {
            [vec2(0.0, 0.0), vec2(0.0, height), vec2(width, height), vec2(width, 0.0)]
        };
        let base = vertices.len() as u16;
        for i in 0..4 {
            vertices.push(Vertex::new2(points[i], uvs[i], color));
        }
        indices.extend_from_slice(&[
            base, base + 1, base + 2,
            base, base + 2, base + 3,
        ]);
    }

    if !vertices.is_empty() {
        output.push(Mesh { vertices, indices, texture: None });
    }
    output
}

/// Builds one independently batchable mesh set for a chunk. The callback is
/// queried beyond chunk bounds, so neighboring chunks do not leave false seams.
pub fn build_chunk_render_batches(
    chunk_x: i32,
    chunk_z: i32,
    mut world_block_at: impl FnMut(i32, i32, i32) -> BlockId,
) -> Vec<Mesh> {
    let mesh = build_greedy_mesh(|x, y, z| {
        world_block_at(chunk_x * 16 + x, y, chunk_z * 16 + z)
    });
    let mut batches = build_render_batches(&mesh);
    for batch in &mut batches {
        for vertex in &mut batch.vertices {
            vertex.position.x += (chunk_x * 16) as f32;
            vertex.position.z += (chunk_z * 16) as f32;
        }
    }
    batches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_voxel_generates_one_indexed_gpu_batch() {
        let greedy = build_greedy_mesh(|x, y, z| {
            if [x, y, z] == [0, 0, 0] { BlockId::Stone } else { BlockId::Air }
        });
        let batches = build_render_batches(&greedy);
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].vertices.len(), 24);
        assert_eq!(batches[0].indices.len(), 36);
        assert!(batches[0].indices.iter().all(|index| (*index as usize) < batches[0].vertices.len()));
    }

    #[test]
    fn chunk_renderer_uses_neighbor_lookup_at_edges() {
        let batches = build_chunk_render_batches(0, 0, |x, y, z| {
            if (x == 15 || x == 16) && y == 0 && z == 0 { BlockId::Stone } else { BlockId::Air }
        });
        let vertex_count: usize = batches.iter().map(|batch| batch.vertices.len()).sum();
        assert_eq!(vertex_count, 20);
    }

    #[test]
    fn chunk_vertices_are_offset_to_world_space() {
        let batches = build_chunk_render_batches(-1, 1, |x, y, z| {
            if [x, y, z] == [-16, 0, 16] { BlockId::Stone } else { BlockId::Air }
        });
        let min_x = batches.iter().flat_map(|batch| batch.vertices.iter())
            .map(|vertex| vertex.position.x).fold(f32::INFINITY, f32::min);
        let max_z = batches.iter().flat_map(|batch| batch.vertices.iter())
            .map(|vertex| vertex.position.z).fold(f32::NEG_INFINITY, f32::max);
        assert_eq!(min_x, -16.0);
        assert_eq!(max_z, 17.0);
    }
}
