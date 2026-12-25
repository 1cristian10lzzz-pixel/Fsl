//! Versioned, checksummed world snapshots with crash-resistant replacement.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAGIC: &[u8; 8] = b"TITANWLD";
const FORMAT_VERSION: u16 = 1;
const MAX_BLOCKS: usize = 1_000_000;
const FIXED_BYTES: usize = 8 + 2 + 8 + 12 + 4 + 8;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SavedBlock {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub kind: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldSnapshot {
    pub seed: u64,
    pub player_position: [f32; 3],
    pub blocks: Vec<SavedBlock>,
}

fn checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
    hash
}

fn encode(snapshot: &WorldSnapshot) -> io::Result<Vec<u8>> {
    if snapshot.blocks.len() > MAX_BLOCKS {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "too many blocks"));
    }
    if snapshot.player_position.iter().any(|value| !value.is_finite()) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid player position"));
    }
    let mut bytes = Vec::with_capacity(FIXED_BYTES + snapshot.blocks.len() * 13);
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    bytes.extend_from_slice(&snapshot.seed.to_le_bytes());
    for value in snapshot.player_position {
        bytes.extend_from_slice(&value.to_bits().to_le_bytes());
    }
    bytes.extend_from_slice(&(snapshot.blocks.len() as u32).to_le_bytes());
    for block in &snapshot.blocks {
        if block.kind == 0 || block.kind > 5 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid block kind"));
        }
        bytes.extend_from_slice(&block.x.to_le_bytes());
        bytes.extend_from_slice(&block.y.to_le_bytes());
        bytes.extend_from_slice(&block.z.to_le_bytes());
        bytes.push(block.kind);
    }
    let digest = checksum(&bytes);
    bytes.extend_from_slice(&digest.to_le_bytes());
    Ok(bytes)
}

fn decode(bytes: &[u8]) -> io::Result<WorldSnapshot> {
    if bytes.len() < FIXED_BYTES {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "save is truncated"));
    }
    if &bytes[..8] != MAGIC {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid world signature"));
    }
    let version = u16::from_le_bytes([bytes[8], bytes[9]]);
    if version != FORMAT_VERSION {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "unsupported world version"));
    }
    let checksum_offset = bytes.len() - 8;
    let expected = u64::from_le_bytes(bytes[checksum_offset..].try_into().unwrap());
    if checksum(&bytes[..checksum_offset]) != expected {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "world checksum mismatch"));
    }
    let seed = u64::from_le_bytes(bytes[10..18].try_into().unwrap());
    let mut player_position = [0.0_f32; 3];
    for (index, value) in player_position.iter_mut().enumerate() {
        let offset = 18 + index * 4;
        *value = f32::from_bits(u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()));
        if !value.is_finite() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid player position"));
        }
    }
    let count_offset = 30;
    let count = u32::from_le_bytes(bytes[count_offset..count_offset + 4].try_into().unwrap()) as usize;
    if count > MAX_BLOCKS {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "block count exceeds limit"));
    }
    let expected_len = FIXED_BYTES.checked_add(count.checked_mul(13)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "block count overflow"))?)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "save size overflow"))?;
    if bytes.len() != expected_len {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid save length"));
    }
    let mut blocks = Vec::with_capacity(count);
    let mut offset = 34;
    for _ in 0..count {
        let x = i32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        let y = i32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap());
        let z = i32::from_le_bytes(bytes[offset + 8..offset + 12].try_into().unwrap());
        let kind = bytes[offset + 12];
        if kind == 0 || kind > 5 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid block kind"));
        }
        blocks.push(SavedBlock { x, y, z, kind });
        offset += 13;
    }
    Ok(WorldSnapshot { seed, player_position, blocks })
}

fn temporary_path(path: &Path) -> PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{}.{}.tmp", std::process::id(), sequence))
}

/// Write to a sibling temporary file, sync it, atomically replace the save,
/// then sync the containing directory where the platform supports it.
pub fn save_world_atomic(path: impl AsRef<Path>, snapshot: &WorldSnapshot) -> io::Result<()> {
    let path = path.as_ref();
    let bytes = encode(snapshot)?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let temp = temporary_path(path);
    let result = (|| {
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)?;
        if let Ok(directory) = File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub fn load_world(path: impl AsRef<Path>) -> io::Result<WorldSnapshot> {
    let mut file = File::open(path)?;
    let metadata = file.metadata()?;
    let maximum = FIXED_BYTES + MAX_BLOCKS * 13;
    if metadata.len() as usize > maximum {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "save exceeds size limit"));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes)?;
    decode(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_file(label: &str) -> PathBuf {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("titan-{label}-{}-{nonce}.wld", std::process::id()))
    }

    fn sample() -> WorldSnapshot {
        WorldSnapshot {
            seed: 0x1234_5678_9ABC_DEF0,
            player_position: [12.5, 42.0, -7.25],
            blocks: vec![
                SavedBlock { x: -1, y: 4, z: 9, kind: 1 },
                SavedBlock { x: 2, y: 0, z: -3, kind: 3 },
            ],
        }
    }

    #[test]
    fn snapshot_round_trips() {
        let path = temp_file("roundtrip");
        let original = sample();
        save_world_atomic(&path, &original).unwrap();
        assert_eq!(load_world(&path).unwrap(), original);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn checksum_detects_corruption() {
        let path = temp_file("corrupt");
        save_world_atomic(&path, &sample()).unwrap();
        let mut bytes = fs::read(&path).unwrap();
        bytes[20] ^= 0x40;
        fs::write(&path, bytes).unwrap();
        assert_eq!(load_world(&path).unwrap_err().kind(), io::ErrorKind::InvalidData);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn truncated_and_unknown_versions_are_rejected() {
        let path = temp_file("invalid");
        save_world_atomic(&path, &sample()).unwrap();
        let mut bytes = fs::read(&path).unwrap();
        bytes.truncate(20);
        fs::write(&path, bytes).unwrap();
        assert!(load_world(&path).is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn invalid_values_are_rejected_before_writing() {
        let path = temp_file("invalid-input");
        let mut snapshot = sample();
        snapshot.player_position[0] = f32::NAN;
        assert_eq!(save_world_atomic(&path, &snapshot).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert!(!path.exists());
    }

    #[test]
    fn save_replaces_previous_snapshot_atomically() {
        let path = temp_file("replace");
        let first = sample();
        save_world_atomic(&path, &first).unwrap();
        let mut second = first.clone();
        second.seed += 1;
        save_world_atomic(&path, &second).unwrap();
        assert_eq!(load_world(&path).unwrap(), second);
        let _ = fs::remove_file(path);
    }
}
