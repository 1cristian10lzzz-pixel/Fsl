//! Deterministic voxel-world foundations for TITÁN.
//! Chunk storage and terrain generation are kept independent from rendering so
//! they can be tested without an Android device or graphics context.

pub const CHUNK_SIZE: usize = 16;
pub const WORLD_HEIGHT: usize = 64;
pub const SEA_LEVEL: i32 = 8;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum BlockId {
    #[default]
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    Sand = 4,
    Water = 5,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

#[derive(Clone, Debug)]
pub struct Chunk {
    pub position: ChunkPos,
    blocks: Vec<BlockId>,
    revision: u64,
}

impl Chunk {
    pub fn new(position: ChunkPos) -> Self {
        Self {
            position,
            blocks: vec![BlockId::Air; CHUNK_SIZE * WORLD_HEIGHT * CHUNK_SIZE],
            revision: 0,
        }
    }

    #[inline]
    fn index(x: usize, y: usize, z: usize) -> usize {
        (y * CHUNK_SIZE + z) * CHUNK_SIZE + x
    }

    pub fn get(&self, x: usize, y: usize, z: usize) -> BlockId {
        if x >= CHUNK_SIZE || z >= CHUNK_SIZE || y >= WORLD_HEIGHT {
            return BlockId::Air;
        }
        self.blocks[Self::index(x, y, z)]
    }

    /// Returns true only when the stored block actually changed.
    pub fn set(&mut self, x: usize, y: usize, z: usize, block: BlockId) -> bool {
        if x >= CHUNK_SIZE || z >= CHUNK_SIZE || y >= WORLD_HEIGHT {
            return false;
        }
        let index = Self::index(x, y, z);
        if self.blocks[index] == block {
            return false;
        }
        self.blocks[index] = block;
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn blocks(&self) -> &[BlockId] {
        &self.blocks
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.iter().all(|block| *block == BlockId::Air)
    }
}

/// Stable integer hash: terrain does not depend on platform RNG state.
fn lattice_hash(seed: u64, x: i32, z: i32) -> f64 {
    let mut value = seed
        ^ (x as u32 as u64).wrapping_mul(0x9E37_79B1_85EB_CA87)
        ^ (z as u32 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    value ^= value >> 30;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^= value >> 31;
    (value >> 11) as f64 / ((1_u64 << 53) as f64) * 2.0 - 1.0
}

#[inline]
fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(seed: u64, x: f64, z: f64, scale: f64) -> f64 {
    let sx = x * scale;
    let sz = z * scale;
    let x0 = sx.floor() as i32;
    let z0 = sz.floor() as i32;
    let tx = smooth(sx - sx.floor());
    let tz = smooth(sz - sz.floor());
    let a = lattice_hash(seed, x0, z0);
    let b = lattice_hash(seed, x0 + 1, z0);
    let c = lattice_hash(seed, x0, z0 + 1);
    let d = lattice_hash(seed, x0 + 1, z0 + 1);
    let north = a + (b - a) * tx;
    let south = c + (d - c) * tx;
    north + (south - north) * tz
}

/// Smooth multi-scale height field shared by every chunk generator.
pub fn terrain_height(seed: u64, x: i32, z: i32) -> i32 {
    let broad = value_noise(seed, x as f64, z as f64, 0.012) * 10.0;
    let detail = value_noise(seed ^ 0xA076_1D64_78BD_642F, x as f64, z as f64, 0.047) * 3.0;
    (6.0 + broad + detail).round() as i32
}

pub fn surface_block(y: i32, height: i32) -> BlockId {
    if y > height {
        BlockId::Air
    } else if y == height {
        BlockId::Grass
    } else if y >= height - 3 {
        BlockId::Dirt
    } else {
        BlockId::Stone
    }
}

pub fn generate_chunk(seed: u64, position: ChunkPos) -> Chunk {
    let mut chunk = Chunk::new(position);
    for z in 0..CHUNK_SIZE {
        for x in 0..CHUNK_SIZE {
            let world_x = position.x * CHUNK_SIZE as i32 + x as i32;
            let world_z = position.z * CHUNK_SIZE as i32 + z as i32;
            let height = terrain_height(seed, world_x, world_z).clamp(1, WORLD_HEIGHT as i32 - 2);
            for y in 0..=height as usize {
                let block = surface_block(y as i32, height);
                chunk.set(x, y, z, block);
            }
        }
    }
    chunk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_indexing_and_bounds_are_safe() {
        let mut chunk = Chunk::new(ChunkPos { x: -1, z: 2 });
        assert_eq!(chunk.get(0, 0, 0), BlockId::Air);
        assert!(chunk.set(15, 63, 15, BlockId::Stone));
        assert_eq!(chunk.get(15, 63, 15), BlockId::Stone);
        assert!(!chunk.set(16, 0, 0, BlockId::Stone));
        assert_eq!(chunk.revision(), 1);
    }

    #[test]
    fn unchanged_edits_do_not_invalidate_chunk() {
        let mut chunk = Chunk::new(ChunkPos::default());
        assert!(chunk.set(1, 1, 1, BlockId::Dirt));
        assert!(!chunk.set(1, 1, 1, BlockId::Dirt));
        assert_eq!(chunk.revision(), 1);
    }

    #[test]
    fn terrain_is_deterministic_and_seeded() {
        for z in -64..64 {
            for x in -64..64 {
                assert_eq!(terrain_height(42, x, z), terrain_height(42, x, z));
            }
        }
        assert_ne!(terrain_height(42, 20, 20), terrain_height(43, 20, 20));
    }

    #[test]
    fn neighboring_heights_are_continuous() {
        for z in -100..100 {
            for x in -100..100 {
                let h = terrain_height(7, x, z);
                assert!((h - terrain_height(7, x + 1, z)).abs() <= 2);
                assert!((h - terrain_height(7, x, z + 1)).abs() <= 2);
            }
        }
    }

    #[test]
    fn generated_chunk_has_surface_and_no_blocks_above_it() {
        let chunk = generate_chunk(1234, ChunkPos { x: -3, z: 5 });
        assert!(!chunk.is_empty());
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let mut saw_surface = false;
                for y in (0..WORLD_HEIGHT).rev() {
                    let block = chunk.get(x, y, z);
                    if !saw_surface && block != BlockId::Air {
                        assert_eq!(block, BlockId::Grass);
                        saw_surface = true;
                    }
                }
                assert!(saw_surface);
            }
        }
    }
}
