use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

mod persistence;

mod renderer3d;

const MAP_SIZE: usize = 64;
const TILE: f32 = 40.0;
const SAVE_FILE: &str = "refugio-save.json";
const SAVE_VERSION: u32 = 3;
const TOOL_MAX_DURABILITY: u16 = 100;

fn default_camera_sensitivity() -> f32 {
    1.0
}
const PLAYER_RADIUS: f32 = TILE * 0.18;

fn default_surface_player() -> [f32; 2] {
    [32.5 * TILE, 32.5 * TILE]
}

/// Construye una red subterránea determinista: corredor principal, ramales y cámaras.
fn generate_cave_cells() -> Vec<Cell> {
    let mut cells = Vec::with_capacity(MAP_SIZE * MAP_SIZE);
    for y in 0..MAP_SIZE {
        for x in 0..MAP_SIZE {
            let horizontal = (30..=33).contains(&y) && (8..=55).contains(&x);
            let vertical = (30..=33).contains(&x) && (8..=55).contains(&y);
            let west_room = (x as i32 - 16).pow(2) + (y as i32 - 32).pow(2) <= 7 * 7;
            let east_room = (x as i32 - 48).pow(2) + (y as i32 - 32).pow(2) <= 8 * 8;
            let north_room = (x as i32 - 32).pow(2) + (y as i32 - 16).pow(2) <= 7 * 7;
            let south_room = (x as i32 - 32).pow(2) + (y as i32 - 48).pow(2) <= 8 * 8;
            let floor =
                horizontal || vertical || west_room || east_room || north_room || south_room;
            let n = hash(x as u32 + 131, y as u32 + 977);
            let resource = if floor && !(x == 32 && y == 32) {
                match n % 41 {
                    0..=2 => Some(Resource::Crystal),
                    3..=5 => Some(Resource::IronOre),
                    6..=9 => Some(Resource::CopperOre),
                    10..=12 => Some(Resource::Rock),
                    _ => None,
                }
            } else {
                None
            };
            cells.push(Cell {
                ground: if floor {
                    Ground::CaveFloor
                } else {
                    Ground::CaveWall
                },
                resource,
                depleted: false,
            });
        }
    }
    cells
}

/// Coloca entradas de cueva y ruinas en coordenadas fijas, lejos del refugio inicial.
fn generate_surface_landmarks(cells: &mut [Cell]) -> (Vec<[i16; 3]>, Vec<[i16; 3]>) {
    let caves = [(13_i16, 13_i16), (50, 45), (13, 49)];
    let ruins = [(49_i16, 13_i16), (18, 47), (48, 49)];
    let mut cave_entrances = Vec::new();
    let mut ruin_sites = Vec::new();
    for (x, y) in caves {
        if let Some(index) = Game::index(x as i32, y as i32) {
            cells[index] = Cell {
                ground: Ground::Rocky,
                resource: None,
                depleted: false,
            };
            cave_entrances.push([x, y, 0]);
        }
    }
    for (x, y) in ruins {
        if let Some(index) = Game::index(x as i32, y as i32) {
            cells[index] = Cell {
                ground: Ground::Dirt,
                resource: None,
                depleted: false,
            };
            ruin_sites.push([x, y, 0]);
        }
    }
    (cave_entrances, ruin_sites)
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Resource {
    Tree,
    Rock,
    BerryBush,
    CopperOre,
    IronOre,
    Crystal,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Ground {
    Grass,
    Dirt,
    Water,
    Sand,
    Snow,
    Rocky,
    Moss,
    CaveFloor,
    CaveWall,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Cell {
    ground: Ground,
    resource: Option<Resource>,
    depleted: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum CreatureKind {
    Shade,
    Wolf,
    Golem,
}

impl Default for CreatureKind {
    fn default() -> Self {
        Self::Shade
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Creature {
    x: f32,
    y: f32,
    health: u8,
    #[serde(default)]
    kind: CreatureKind,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Save {
    #[serde(default)]
    format_version: u32,
    player: [f32; 2],
    #[serde(default)]
    controls: ControlLayout,
    #[serde(default)]
    axe: bool,
    #[serde(default)]
    sword: bool,
    #[serde(default)]
    pickaxe: bool,
    #[serde(default)]
    armor: bool,
    #[serde(default)]
    axe_durability: u16,
    #[serde(default)]
    pickaxe_durability: u16,
    #[serde(default)]
    sword_durability: u16,
    #[serde(default)]
    armor_durability: u16,
    #[serde(default = "default_camera_sensitivity")]
    camera_sensitivity: f32,
    cells: Vec<Cell>,
    #[serde(default)]
    cave_cells: Vec<Cell>,
    #[serde(default)]
    cave_entrances: Vec<[i16; 3]>,
    #[serde(default)]
    ruins: Vec<[i16; 3]>,
    #[serde(default)]
    in_cave: bool,
    #[serde(default = "default_surface_player")]
    surface_player: [f32; 2],
    #[serde(default)]
    crystals: u32,
    #[serde(default)]
    cave_torches: Vec<[i16; 2]>,
    wood: u32,
    stone: u32,
    berries: u32,
    #[serde(default)]
    copper_ore: u32,
    #[serde(default)]
    iron_ore: u32,
    #[serde(default)]
    copper_ingots: u32,
    #[serde(default)]
    iron_ingots: u32,
    health: f32,
    hunger: f32,
    walls: Vec<[i16; 3]>,
    creatures: Vec<Creature>,
    #[serde(default)]
    campfires: Vec<[i16; 2]>,
    #[serde(default)]
    workbenches: Vec<[i16; 2]>,
    #[serde(default)]
    furnaces: Vec<[i16; 2]>,
    #[serde(default)]
    torches: Vec<[i16; 2]>,
    elapsed: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
struct ControlLayout {
    buttons_offset: [f32; 2],
    joystick_offset: [f32; 2],
}

impl Default for ControlLayout {
    fn default() -> Self {
        Self {
            buttons_offset: [0.0, 0.0],
            joystick_offset: [0.0, 0.0],
        }
    }
}

struct Game {
    save: Save,
    build_mode: bool,
    selected_wall: u8,
    inventory_open: bool,
    message: String,
    message_timer: f32,
    save_error: String,
    player_attack_cooldown: f32,
    damage_cooldown: f32,
    player_facing: Vec2,
    save_timer: f32,
    layout_mode: bool,
    dragging_layout: u8,
    last_pointer: Vec2,
    camera_yaw: f32,
    camera_pitch: f32,
    camera_zoom: f32,
    camera_dragging: bool,
    last_pinch_distance: f32,
}

impl Game {
    fn new() -> Self {
        let mut cells = Vec::with_capacity(MAP_SIZE * MAP_SIZE);
        for y in 0..MAP_SIZE {
            for x in 0..MAP_SIZE {
                let n = hash(x as u32, y as u32);
                let center_dist = ((x as f32 - 32.0).powi(2) + (y as f32 - 32.0).powi(2)).sqrt();
                let ground = if (n.is_multiple_of(97) && center_dist > 5.0)
                    || (x > 12 && x < 17 && y > 42 && y < 49)
                {
                    Ground::Water
                } else if x < 10 {
                    Ground::Sand
                } else if x > 53 {
                    Ground::Snow
                } else if x > 40 && x <= 53 {
                    Ground::Rocky
                } else if x > 18 && x < 37 && y > 8 && y < 24 && n.is_multiple_of(3) {
                    Ground::Moss
                } else if n.is_multiple_of(11) {
                    Ground::Dirt
                } else {
                    Ground::Grass
                };
                let resource = if center_dist < 3.0 || ground == Ground::Water {
                    None
                } else if ground == Ground::Rocky {
                    match n % 9 {
                        0..=3 => Some(Resource::Rock),
                        4..=5 => Some(Resource::CopperOre),
                        6 => Some(Resource::IronOre),
                        _ => None,
                    }
                } else {
                    match n % 15 {
                        0..=2 => Some(Resource::Tree),
                        3 => Some(Resource::Rock),
                        4 => Some(Resource::BerryBush),
                        _ => None,
                    }
                };
                cells.push(Cell {
                    ground,
                    resource,
                    depleted: false,
                });
            }
        }
        let cave_cells = generate_cave_cells();
        let (cave_entrances, ruins) = generate_surface_landmarks(&mut cells);
        Self {
            save: Save {
                format_version: SAVE_VERSION,
                player: [32.5 * TILE, 32.5 * TILE],
                controls: ControlLayout::default(),
                axe: false,
                sword: false,
                pickaxe: false,
                armor: false,
                axe_durability: 0,
                pickaxe_durability: 0,
                sword_durability: 0,
                armor_durability: 0,
                camera_sensitivity: default_camera_sensitivity(),
                cells,
                cave_cells,
                cave_entrances,
                ruins,
                in_cave: false,
                surface_player: [32.5 * TILE, 32.5 * TILE],
                crystals: 0,
                cave_torches: Vec::new(),
                wood: 0,
                stone: 0,
                berries: 3,
                copper_ore: 0,
                iron_ore: 0,
                copper_ingots: 0,
                iron_ingots: 0,
                health: 100.0,
                hunger: 100.0,
                walls: Vec::new(),
                creatures: Vec::new(),
                campfires: Vec::new(),
                workbenches: Vec::new(),
                furnaces: Vec::new(),
                torches: Vec::new(),
                elapsed: 0.0,
            },
            build_mode: false,
            selected_wall: 0,
            inventory_open: false,
            message: "Explora el bosque. Busca recursos y construye tu refugio.".into(),
            message_timer: 5.0,
            save_error: String::new(),
            player_attack_cooldown: 0.0,
            damage_cooldown: 0.0,
            player_facing: vec2(0.0, 1.0),
            save_timer: 0.0,
            layout_mode: false,
            dragging_layout: 0,
            last_pointer: Vec2::ZERO,
            camera_yaw: 0.0,
            camera_pitch: 0.48,
            camera_zoom: 9.0,
            camera_dragging: false,
            last_pinch_distance: 0.0,
        }
    }

    fn load(bytes: &[u8]) -> Option<Self> {
        let mut save: Save = serde_json::from_slice(bytes).ok()?;
        let old_version = save.format_version;
        let world_limit = MAP_SIZE as f32 * TILE;
        if save.format_version > SAVE_VERSION
            || save.cells.len() != MAP_SIZE * MAP_SIZE
            || (!save.cave_cells.is_empty() && save.cave_cells.len() != MAP_SIZE * MAP_SIZE)
            || save.cave_entrances.len() > 8
            || save.ruins.len() > 8
            || save.cave_torches.len() > MAP_SIZE * MAP_SIZE
            || save.crystals > 999_999
            || save.walls.len() > MAP_SIZE * MAP_SIZE
            || save.campfires.len() > 64
            || save.workbenches.len() > 64
            || save.furnaces.len() > 64
            || save.torches.len() > MAP_SIZE * MAP_SIZE
            || save.axe_durability > TOOL_MAX_DURABILITY
            || save.pickaxe_durability > TOOL_MAX_DURABILITY
            || save.sword_durability > TOOL_MAX_DURABILITY
            || save.armor_durability > TOOL_MAX_DURABILITY
            || !save.camera_sensitivity.is_finite()
            || !(0.25..=2.0).contains(&save.camera_sensitivity)
            || save.copper_ore > 999_999
            || save.iron_ore > 999_999
            || save.copper_ingots > 999_999
            || save.iron_ingots > 999_999
            || save
                .player
                .iter()
                .any(|v| !v.is_finite() || *v < 0.0 || *v >= world_limit)
            || save
                .surface_player
                .iter()
                .any(|v| !v.is_finite() || *v < 0.0 || *v >= world_limit)
            || save
                .cave_entrances
                .iter()
                .chain(save.ruins.iter())
                .any(|p| {
                    Self::index(p[0] as i32, p[1] as i32).is_none() || !(0..=1).contains(&p[2])
                })
            || !save.health.is_finite()
            || !(0.0..=100.0).contains(&save.health)
            || !save.hunger.is_finite()
            || !(0.0..=100.0).contains(&save.hunger)
            || !save.elapsed.is_finite()
            || save.elapsed < 0.0
            || save
                .controls
                .buttons_offset
                .iter()
                .any(|v| !v.is_finite() || v.abs() > 4096.0)
            || save
                .controls
                .joystick_offset
                .iter()
                .any(|v| !v.is_finite() || v.abs() > 4096.0)
            || save.walls.iter().any(|w| {
                Self::index(w[0] as i32, w[1] as i32).is_none() || !(0..=2).contains(&w[2])
            })
            || save
                .campfires
                .iter()
                .chain(save.workbenches.iter())
                .chain(save.furnaces.iter())
                .chain(save.torches.iter())
                .chain(save.cave_torches.iter())
                .any(|p| Self::index(p[0] as i32, p[1] as i32).is_none())
        {
            return None;
        }
        if save.cave_cells.is_empty() {
            save.cave_cells = generate_cave_cells();
        }
        if save.cave_entrances.is_empty() || save.ruins.is_empty() {
            let (caves, ruins) = generate_surface_landmarks(&mut save.cells);
            if save.cave_entrances.is_empty() {
                save.cave_entrances = caves;
            }
            if save.ruins.is_empty() {
                save.ruins = ruins;
            }
        }
        if old_version < 3 && !save.in_cave {
            save.surface_player = save.player;
        }
        // Upgrade tool flags from older saves without resetting player progress.
        if save.axe && save.axe_durability == 0 {
            save.axe_durability = TOOL_MAX_DURABILITY;
        }
        if save.pickaxe && save.pickaxe_durability == 0 {
            save.pickaxe_durability = TOOL_MAX_DURABILITY;
        }
        if save.sword && save.sword_durability == 0 {
            save.sword_durability = TOOL_MAX_DURABILITY;
        }
        if save.armor && save.armor_durability == 0 {
            save.armor_durability = TOOL_MAX_DURABILITY;
        }
        save.creatures.retain(|c| {
            if !c.x.is_finite() || !c.y.is_finite() || c.health == 0 {
                return false;
            }
            let (x, y) = Self::tile_at(vec2(c.x, c.y));
            Self::index(x, y).is_some()
        });
        save.creatures.truncate(64);
        save.format_version = SAVE_VERSION;

        Some(Self {
            save,
            build_mode: false,
            selected_wall: 0,
            inventory_open: false,
            message: "Partida cargada.".into(),
            message_timer: 2.5,
            save_error: String::new(),
            player_attack_cooldown: 0.0,
            damage_cooldown: 0.0,
            player_facing: vec2(0.0, 1.0),
            save_timer: 0.0,
            layout_mode: false,
            dragging_layout: 0,
            last_pointer: Vec2::ZERO,
            camera_yaw: 0.0,
            camera_pitch: 0.48,
            camera_zoom: 9.0,
            camera_dragging: false,
            last_pinch_distance: 0.0,
        })
    }

    fn index(x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= MAP_SIZE as i32 || y >= MAP_SIZE as i32 {
            None
        } else {
            Some(y as usize * MAP_SIZE + x as usize)
        }
    }

    fn tile_at(pos: Vec2) -> (i32, i32) {
        ((pos.x / TILE).floor() as i32, (pos.y / TILE).floor() as i32)
    }

    fn active_cells(&self) -> &[Cell] {
        if self.save.in_cave {
            &self.save.cave_cells
        } else {
            &self.save.cells
        }
    }

    fn active_cells_mut(&mut self) -> &mut [Cell] {
        if self.save.in_cave {
            &mut self.save.cave_cells
        } else {
            &mut self.save.cells
        }
    }

    fn wall_at(&self, x: i32, y: i32) -> bool {
        self.save
            .walls
            .iter()
            .any(|w| w[0] as i32 == x && w[1] as i32 == y)
    }

    fn tile_blocked(&self, x: i32, y: i32) -> bool {
        Self::index(x, y)
            .map(|i| {
                matches!(
                    self.active_cells()[i].ground,
                    Ground::Water | Ground::CaveWall
                )
            })
            .unwrap_or(true)
            || self.wall_at(x, y)
    }

    fn blocked(&self, pos: Vec2) -> bool {
        if !pos.x.is_finite() || !pos.y.is_finite() {
            return true;
        }
        let diagonal = PLAYER_RADIUS * 0.70710677;
        [
            vec2(0.0, 0.0),
            vec2(PLAYER_RADIUS, 0.0),
            vec2(-PLAYER_RADIUS, 0.0),
            vec2(0.0, PLAYER_RADIUS),
            vec2(0.0, -PLAYER_RADIUS),
            vec2(diagonal, diagonal),
            vec2(diagonal, -diagonal),
            vec2(-diagonal, diagonal),
            vec2(-diagonal, -diagonal),
        ]
        .iter()
        .any(|offset| {
            let (x, y) = Self::tile_at(pos + *offset);
            self.tile_blocked(x, y)
        })
    }

    fn can_place_at(&self, x: i32, y: i32) -> bool {
        let Some(index) = Self::index(x, y) else {
            return false;
        };
        let cell = self.active_cells()[index];
        if matches!(cell.ground, Ground::Water | Ground::CaveWall)
            || self.wall_at(x, y)
            || (cell.resource.is_some() && !cell.depleted)
            || self
                .save
                .campfires
                .iter()
                .chain(self.save.workbenches.iter())
                .chain(self.save.furnaces.iter())
                .any(|p| p[0] as i32 == x && p[1] as i32 == y)
            || (if self.save.in_cave {
                self.save.cave_torches.iter()
            } else {
                self.save.torches.iter()
            })
            .any(|p| p[0] as i32 == x && p[1] as i32 == y)
            || (!self.save.in_cave
                && (self
                    .save
                    .cave_entrances
                    .iter()
                    .any(|p| p[0] as i32 == x && p[1] as i32 == y)
                    || self
                        .save
                        .ruins
                        .iter()
                        .any(|p| p[0] as i32 == x && p[1] as i32 == y)))
        {
            return false;
        }
        let center = vec2((x as f32 + 0.5) * TILE, (y as f32 + 0.5) * TILE);
        let player = vec2(self.save.player[0], self.save.player[1]);
        if center.distance(player) < TILE * 0.65 {
            return false;
        }
        !self
            .save
            .creatures
            .iter()
            .any(|c| center.distance(vec2(c.x, c.y)) < TILE * 0.45)
    }

    fn notify(&mut self, text: &str) {
        self.message = text.into();
        self.message_timer = 2.4;
    }

    fn wear_axe(&mut self) {
        if self.save.axe_durability > 0 {
            self.save.axe_durability -= 1;
            if self.save.axe_durability == 0 {
                self.notify("El hacha se ha roto. Puedes repararla en la mochila.");
            }
        }
    }

    fn wear_pickaxe(&mut self) {
        if self.save.pickaxe_durability > 0 {
            self.save.pickaxe_durability -= 1;
            if self.save.pickaxe_durability == 0 {
                self.notify("El pico se ha roto. Puedes repararlo en la mochila.");
            }
        }
    }

    fn wear_sword(&mut self) {
        if self.save.sword_durability > 0 {
            self.save.sword_durability -= 1;
            if self.save.sword_durability == 0 {
                self.notify("La espada se ha roto. Puedes repararla en la mochila.");
            }
        }
    }

    fn place_position(&self) -> (i32, i32) {
        let player = vec2(self.save.player[0], self.save.player[1]);
        let (px, py) = Self::tile_at(player);
        (
            px + self.player_facing.x.round() as i32,
            py + self.player_facing.y.round() as i32,
        )
    }

    fn near_station(&self, stations: &[[i16; 2]], pos: Vec2, radius: f32) -> bool {
        stations.iter().any(|p| {
            let center = vec2((p[0] as f32 + 0.5) * TILE, (p[1] as f32 + 0.5) * TILE);
            pos.distance(center) <= radius
        })
    }

    fn near_workbench(&self) -> bool {
        let player = vec2(self.save.player[0], self.save.player[1]);
        self.near_station(&self.save.workbenches, player, 120.0)
    }

    fn near_furnace(&self) -> bool {
        let player = vec2(self.save.player[0], self.save.player[1]);
        self.near_station(&self.save.furnaces, player, 120.0)
    }

    fn near_campfire(&self, pos: Vec2, radius: f32) -> bool {
        self.near_station(&self.save.campfires, pos, radius)
    }

    fn use_cave_entrance(&mut self) -> bool {
        let player = vec2(self.save.player[0], self.save.player[1]);
        if self.save.in_cave {
            let exit = vec2(32.5 * TILE, 32.5 * TILE);
            if player.distance(exit) <= TILE * 1.35 {
                self.save.in_cave = false;
                self.save.player = self.save.surface_player;
                self.notify("Has salido de las cuevas y regresado a la superficie.");
                return true;
            }
        } else {
            let near_entrance = self.save.cave_entrances.iter().any(|site| {
                let center = vec2((site[0] as f32 + 0.5) * TILE, (site[1] as f32 + 0.5) * TILE);
                player.distance(center) <= TILE * 2.0
            });
            if near_entrance {
                self.save.surface_player = self.save.player;
                self.save.in_cave = true;
                // Aparece dentro de un corredor despejado, a unos pasos de la salida.
                self.save.player = [32.5 * TILE, 36.5 * TILE];
                self.notify("Has entrado en las cuevas. Explora los túneles y vuelve a la salida.");
                return true;
            }
        }
        false
    }

    fn loot_ruin(&mut self) -> bool {
        if self.save.in_cave {
            return false;
        }
        let player = vec2(self.save.player[0], self.save.player[1]);
        let site_index = self.save.ruins.iter().position(|site| {
            site[2] == 0
                && player.distance(vec2(
                    (site[0] as f32 + 0.5) * TILE,
                    (site[1] as f32 + 0.5) * TILE,
                )) <= TILE * 1.8
        });
        let Some(index) = site_index else {
            return false;
        };
        self.save.ruins[index][2] = 1;
        self.save.wood = self.save.wood.saturating_add(10);
        self.save.stone = self.save.stone.saturating_add(12);
        self.save.copper_ore = self.save.copper_ore.saturating_add(2);
        self.save.iron_ore = self.save.iron_ore.saturating_add(1);
        self.save.crystals = self.save.crystals.saturating_add(1);
        self.notify("Ruina explorada: +10 madera, +12 piedra, minerales y 1 cristal.");
        true
    }

    fn gather(&mut self) -> bool {
        if self.use_cave_entrance() {
            return true;
        }
        if self.loot_ruin() {
            return true;
        }
        let player = vec2(self.save.player[0], self.save.player[1]);
        let (px, py) = Self::tile_at(player);
        let mut nearest: Option<(usize, f32)> = None;
        for y in py - 1..=py + 1 {
            for x in px - 1..=px + 1 {
                let Some(i) = Self::index(x, y) else { continue };
                let cell = self.active_cells()[i];
                if cell.resource.is_none() || cell.depleted {
                    continue;
                }
                let center = vec2((x as f32 + 0.5) * TILE, (y as f32 + 0.5) * TILE);
                let distance = player.distance(center);
                if distance <= 76.0 && nearest.is_none_or(|(_, d)| distance < d) {
                    nearest = Some((i, distance));
                }
            }
        }
        let Some((i, _)) = nearest else {
            self.notify("No hay recursos cerca.");
            return false;
        };
        let resource = self.active_cells()[i].resource;
        if matches!(
            resource,
            Some(Resource::CopperOre | Resource::IronOre | Resource::Crystal)
        ) && self.save.pickaxe_durability == 0
        {
            self.notify("Necesitas un pico en buen estado para extraer este mineral.");
            return false;
        }

        self.active_cells_mut()[i].depleted = true;
        match resource {
            Some(Resource::Tree) => {
                let has_axe = self.save.axe_durability > 0;
                let amount = if has_axe { 7 } else { 4 };
                self.save.wood = self.save.wood.saturating_add(amount);
                if has_axe {
                    self.wear_axe();
                }
                if self.save.axe_durability > 0 {
                    self.notify(
                        format!(
                            "Madera +{amount} · hacha {}/{}",
                            self.save.axe_durability, TOOL_MAX_DURABILITY
                        )
                        .as_str(),
                    );
                } else {
                    self.notify(format!("Madera +{amount}").as_str());
                }
            }
            Some(Resource::Rock) => {
                let has_pickaxe = self.save.pickaxe_durability > 0;
                let has_axe = self.save.axe_durability > 0;
                let amount = if has_pickaxe {
                    7
                } else if has_axe {
                    4
                } else {
                    3
                };
                self.save.stone = self.save.stone.saturating_add(amount);
                if has_pickaxe {
                    self.wear_pickaxe();
                } else if has_axe {
                    self.wear_axe();
                }
                self.notify(format!("Piedra +{amount}").as_str());
            }
            Some(Resource::BerryBush) => {
                self.save.berries = self.save.berries.saturating_add(3);
                self.notify("Bayas +3");
            }
            Some(Resource::CopperOre) => {
                self.save.copper_ore = self.save.copper_ore.saturating_add(2);
                self.save.stone = self.save.stone.saturating_add(1);
                self.wear_pickaxe();
                self.notify("Mineral de cobre +2 · piedra +1");
            }
            Some(Resource::IronOre) => {
                self.save.iron_ore = self.save.iron_ore.saturating_add(1);
                self.save.stone = self.save.stone.saturating_add(2);
                self.wear_pickaxe();
                self.notify("Mineral de hierro +1 · piedra +2");
            }
            Some(Resource::Crystal) => {
                self.save.crystals = self.save.crystals.saturating_add(1);
                self.wear_pickaxe();
                self.notify("Cristal subterráneo +1");
            }
            None => return false,
        }
        true
    }

    fn build(&mut self) -> bool {
        let (x, y) = self.place_position();
        if !self.can_place_at(x, y) {
            self.notify("No puedes colocar el bloque en ese lugar.");
            return false;
        }
        match self.selected_wall {
            0 => {
                if self.save.wood < 3 {
                    self.notify("Muro de madera: necesitas 3 de madera.");
                    return false;
                }
                self.save.wood -= 3;
            }
            1 => {
                if self.save.stone < 2 {
                    self.notify("Muro de piedra: necesitas 2 de piedra.");
                    return false;
                }
                self.save.stone -= 2;
            }
            _ => {
                if self.save.iron_ingots < 2 || self.save.wood < 1 {
                    self.notify("Muro reforzado: necesitas 2 lingotes de hierro y 1 madera.");
                    return false;
                }
                self.save.iron_ingots -= 2;
                self.save.wood -= 1;
            }
        }
        self.save
            .walls
            .push([x as i16, y as i16, self.selected_wall as i16]);
        self.notify(match self.selected_wall {
            0 => "Muro de madera construido.",
            1 => "Muro de piedra construido.",
            _ => "Muro reforzado construido.",
        });
        true
    }

    fn craft_axe(&mut self) -> bool {
        if self.save.axe && self.save.axe_durability > 0 {
            self.notify("El hacha ya está fabricada y en buen estado.");
            return false;
        }
        if self.save.axe {
            if self.save.wood < 2 || self.save.stone < 1 {
                self.notify("Reparar hacha: necesitas 2 madera y 1 piedra.");
                return false;
            }
            self.save.wood -= 2;
            self.save.stone -= 1;
            self.save.axe_durability = TOOL_MAX_DURABILITY;
            self.notify("Hacha reparada al 100%.");
            return true;
        }
        if self.save.wood < 5 || self.save.stone < 3 {
            self.notify("Hacha: necesitas 5 madera y 3 piedra.");
            return false;
        }
        self.save.wood -= 5;
        self.save.stone -= 3;
        self.save.axe = true;
        self.save.axe_durability = TOOL_MAX_DURABILITY;
        self.notify("Hacha fabricada: aumenta la madera que recoges.");
        true
    }

    fn craft_pickaxe(&mut self) -> bool {
        if self.save.pickaxe && self.save.pickaxe_durability > 0 {
            self.notify("El pico ya está fabricado y en buen estado.");
            return false;
        }
        if self.save.pickaxe {
            if self.save.wood < 1 || self.save.stone < 2 {
                self.notify("Reparar pico: necesitas 1 madera y 2 piedra.");
                return false;
            }
            self.save.wood -= 1;
            self.save.stone -= 2;
            self.save.pickaxe_durability = TOOL_MAX_DURABILITY;
            self.notify("Pico reparado al 100%.");
            return true;
        }
        if self.save.wood < 4 || self.save.stone < 4 {
            self.notify("Pico: necesitas 4 madera y 4 piedra.");
            return false;
        }
        self.save.wood -= 4;
        self.save.stone -= 4;
        self.save.pickaxe = true;
        self.save.pickaxe_durability = TOOL_MAX_DURABILITY;
        self.notify("Pico fabricado: extrae roca y minerales.");
        true
    }

    fn craft_sword(&mut self) -> bool {
        if !self.near_workbench() {
            self.notify("Necesitas estar junto a un banco de trabajo.");
            return false;
        }
        if self.save.sword && self.save.sword_durability > 0 {
            self.notify("La espada ya está fabricada y en buen estado.");
            return false;
        }
        if self.save.sword {
            if self.save.wood < 2 || self.save.stone < 3 {
                self.notify("Reparar espada: necesitas 2 madera y 3 piedra.");
                return false;
            }
            self.save.wood -= 2;
            self.save.stone -= 3;
            self.save.sword_durability = TOOL_MAX_DURABILITY;
            self.notify("Espada reparada al 100%.");
            return true;
        }
        if self.save.wood < 3 || self.save.stone < 5 {
            self.notify("Espada: necesitas 3 madera y 5 piedra.");
            return false;
        }
        self.save.wood -= 3;
        self.save.stone -= 5;
        self.save.sword = true;
        self.save.sword_durability = TOOL_MAX_DURABILITY;
        self.notify("Espada fabricada: inflige más daño.");
        true
    }

    fn craft_campfire(&mut self) -> bool {
        if self.save.wood < 5 || self.save.stone < 2 {
            self.notify("Fogata: necesitas 5 madera y 2 piedra.");
            return false;
        }
        let (x, y) = self.place_position();
        if !self.can_place_at(x, y) {
            self.notify("No puedes colocar la fogata delante de ti.");
            return false;
        }
        self.save.wood -= 5;
        self.save.stone -= 2;
        self.save.campfires.push([x as i16, y as i16]);
        self.notify("Fogata colocada: mantiene alejadas a las criaturas.");
        true
    }

    fn craft_armor(&mut self) -> bool {
        if !self.near_workbench() {
            self.notify("Necesitas estar junto a un banco de trabajo.");
            return false;
        }
        if self.save.armor && self.save.armor_durability > 0 {
            self.notify("La armadura está en buen estado.");
            return false;
        }
        if self.save.armor {
            if self.save.wood < 4 || self.save.stone < 2 {
                self.notify("Reparar armadura: necesitas 4 madera y 2 piedra.");
                return false;
            }
            self.save.wood -= 4;
            self.save.stone -= 2;
            self.save.armor_durability = TOOL_MAX_DURABILITY;
            self.notify("Armadura reparada al 100%.");
            return true;
        }
        if self.save.wood < 8 || self.save.stone < 6 {
            self.notify("Armadura: necesitas 8 madera y 6 piedra.");
            return false;
        }
        self.save.wood -= 8;
        self.save.stone -= 6;
        self.save.armor = true;
        self.save.armor_durability = TOOL_MAX_DURABILITY;
        self.notify("Armadura fabricada: reduce el daño recibido.");
        true
    }

    fn craft_workbench(&mut self) -> bool {
        if !self.save.workbenches.is_empty() {
            self.notify("Ya tienes un banco de trabajo.");
            return false;
        }
        if self.save.wood < 8 || self.save.stone < 4 {
            self.notify("Banco: necesitas 8 madera y 4 piedra.");
            return false;
        }
        let (x, y) = self.place_position();
        if !self.can_place_at(x, y) {
            self.notify("No hay espacio para el banco delante de ti.");
            return false;
        }
        self.save.wood -= 8;
        self.save.stone -= 4;
        self.save.workbenches.push([x as i16, y as i16]);
        self.notify("Banco de trabajo colocado. Acércate para fabricar equipo.");
        true
    }

    fn craft_furnace(&mut self) -> bool {
        if !self.near_workbench() {
            self.notify("Primero necesitas un banco de trabajo cerca.");
            return false;
        }
        if !self.save.furnaces.is_empty() {
            self.notify("Ya tienes un horno.");
            return false;
        }
        if self.save.wood < 4 || self.save.stone < 12 {
            self.notify("Horno: necesitas 4 madera y 12 piedra.");
            return false;
        }
        let (x, y) = self.place_position();
        if !self.can_place_at(x, y) {
            self.notify("No hay espacio para el horno delante de ti.");
            return false;
        }
        self.save.wood -= 4;
        self.save.stone -= 12;
        self.save.furnaces.push([x as i16, y as i16]);
        self.notify("Horno colocado. Puedes fundir minerales desde la mochila.");
        true
    }

    fn craft_torch(&mut self) -> bool {
        if self.save.wood < 2 {
            self.notify("Antorcha: necesitas 2 de madera.");
            return false;
        }
        let (x, y) = self.place_position();
        if !self.can_place_at(x, y) {
            self.notify("No puedes colocar la antorcha en ese lugar.");
            return false;
        }
        self.save.wood -= 2;
        if self.save.in_cave {
            self.save.cave_torches.push([x as i16, y as i16]);
        } else {
            self.save.torches.push([x as i16, y as i16]);
        }
        self.notify("Antorcha colocada.");
        true
    }

    fn smelt_copper(&mut self) -> bool {
        if !self.near_furnace() {
            self.notify("Acércate a un horno para fundir minerales.");
            return false;
        }
        if self.save.copper_ore < 3 || self.save.wood < 1 {
            self.notify("Cobre: necesitas 3 minerales y 1 madera como combustible.");
            return false;
        }
        self.save.copper_ore -= 3;
        self.save.wood -= 1;
        self.save.copper_ingots = self.save.copper_ingots.saturating_add(1);
        self.notify("Lingote de cobre fundido +1.");
        true
    }

    fn smelt_iron(&mut self) -> bool {
        if !self.near_furnace() {
            self.notify("Acércate a un horno para fundir minerales.");
            return false;
        }
        if self.save.iron_ore < 3 || self.save.wood < 2 {
            self.notify("Hierro: necesitas 3 minerales y 2 madera como combustible.");
            return false;
        }
        self.save.iron_ore -= 3;
        self.save.wood -= 2;
        self.save.iron_ingots = self.save.iron_ingots.saturating_add(1);
        self.notify("Lingote de hierro fundido +1.");
        true
    }

    fn eat(&mut self) -> bool {
        if self.save.berries == 0 {
            self.notify("No tienes bayas. Busca un arbusto.");
            return false;
        }
        self.save.berries -= 1;
        self.save.hunger = (self.save.hunger + 30.0).min(100.0);
        self.save.health = (self.save.health + 8.0).min(100.0);
        self.notify("Una baya te devuelve fuerzas.");
        true
    }

    fn attack(&mut self) -> bool {
        let player = vec2(self.save.player[0], self.save.player[1]);
        let Some(i) = self
            .save
            .creatures
            .iter()
            .position(|creature| player.distance(vec2(creature.x, creature.y)) < 78.0)
        else {
            self.notify("No hay criaturas cerca.");
            return false;
        };
        let kind = self.save.creatures[i].kind;
        let has_sword = self.save.sword_durability > 0;
        let damage = if has_sword { 3 } else { 1 };
        if self.save.creatures[i].health > damage {
            self.save.creatures[i].health -= damage;
            self.notify(if has_sword {
                "Golpe fuerte con espada."
            } else {
                "Has golpeado a la criatura."
            });
        } else {
            self.save.creatures.remove(i);
            match kind {
                CreatureKind::Shade => {
                    self.save.wood = self.save.wood.saturating_add(1);
                    self.notify("Sombra derrotada: madera +1.");
                }
                CreatureKind::Wolf => {
                    self.save.berries = self.save.berries.saturating_add(2);
                    self.notify("Lobo derrotado: bayas +2.");
                }
                CreatureKind::Golem => {
                    self.save.iron_ore = self.save.iron_ore.saturating_add(1);
                    self.save.stone = self.save.stone.saturating_add(2);
                    self.notify("Gólem derrotado: hierro +1, piedra +2.");
                }
            }
        }
        if has_sword {
            self.wear_sword();
        }
        true
    }

    fn update_creatures(&mut self, dt: f32) {
        if self.save.in_cave {
            return;
        }
        let player = vec2(self.save.player[0], self.save.player[1]);
        let mut incoming_damage: f32 = 0.0;
        let cells = &self.save.cells;
        let walls = &self.save.walls;
        let campfires = &self.save.campfires;
        for creature in &mut self.save.creatures {
            let pos = vec2(creature.x, creature.y);
            let delta = player - pos;
            let (speed, damage, contact_range) = match creature.kind {
                CreatureKind::Shade => (36.0, 7.0, 25.0),
                CreatureKind::Wolf => (54.0, 5.0, 28.0),
                CreatureKind::Golem => (22.0, 12.0, 32.0),
            };
            if delta.length() < 280.0 && delta.length() > contact_range {
                let step = delta.normalize() * speed * dt;
                let next = pos + step;
                let (tx, ty) = Self::tile_at(next);
                let blocked = Self::index(tx, ty)
                    .map(|i| cells[i].ground == Ground::Water)
                    .unwrap_or(true)
                    || walls.iter().any(|w| w[0] as i32 == tx && w[1] as i32 == ty);
                let protected = campfires.iter().any(|p| {
                    let center = vec2((p[0] as f32 + 0.5) * TILE, (p[1] as f32 + 0.5) * TILE);
                    next.distance(center) <= 100.0
                });
                if !blocked && !protected {
                    creature.x = next.x;
                    creature.y = next.y;
                }
            } else if delta.length() <= contact_range {
                incoming_damage = incoming_damage.max(damage);
            }
        }
        if incoming_damage > 0.0 && self.damage_cooldown <= 0.0 {
            if self.save.armor_durability > 0 {
                let reduced = (incoming_damage * 0.42).ceil();
                self.save.health = (self.save.health - reduced).max(0.0);
                self.save.armor_durability = self.save.armor_durability.saturating_sub(1);
                if self.save.armor_durability == 0 {
                    self.notify("La armadura se ha roto. Repara el equipo en el banco.");
                } else {
                    self.notify(
                        format!(
                            "La armadura resistió el golpe · durabilidad {}",
                            self.save.armor_durability
                        )
                        .as_str(),
                    );
                }
            } else {
                self.save.health = (self.save.health - incoming_damage).max(0.0);
                self.notify("Una criatura te ha alcanzado. ¡Huye!");
            }
            self.damage_cooldown = 1.0;
        }
    }

    fn update(&mut self, dt: f32, movement: Vec2) -> bool {
        if self.save.health <= 0.0 {
            return false;
        }
        self.save.elapsed += dt;
        self.save_timer += dt;
        self.message_timer = (self.message_timer - dt).max(0.0);
        self.damage_cooldown = (self.damage_cooldown - dt).max(0.0);
        self.player_attack_cooldown = (self.player_attack_cooldown - dt).max(0.0);
        let mut player = vec2(self.save.player[0], self.save.player[1]);
        if movement.length_squared() > 0.01 {
            self.player_facing = if movement.x.abs() > movement.y.abs() {
                vec2(movement.x.signum(), 0.0)
            } else {
                vec2(0.0, movement.y.signum())
            };
        }
        let delta = movement.clamp_length_max(1.0) * (170.0 * dt);
        for axis in [vec2(delta.x, 0.0), vec2(0.0, delta.y)] {
            let next = player + axis;
            if !self.blocked(next) {
                player = next;
            }
        }
        self.save.player = [player.x, player.y];
        self.save.hunger = (self.save.hunger - dt * 0.22).max(0.0);
        if self.save.hunger <= 0.0 && self.save.elapsed % 2.0 < dt {
            self.save.health = (self.save.health - 1.0).max(0.0);
        }

        let is_night = self.is_night();
        if is_night
            && !self.save.in_cave
            && self.save.creatures.len() < 6
            && hash(self.save.elapsed as u32, self.save.creatures.len() as u32).is_multiple_of(500)
        {
            let angle =
                hash(self.save.elapsed as u32, 99) as f32 / u32::MAX as f32 * std::f32::consts::TAU;
            let spawn = vec2(self.save.player[0], self.save.player[1])
                + vec2(angle.cos(), angle.sin()) * 320.0;
            let (x, y) = Self::tile_at(spawn);
            if let Some(i) = Self::index(x, y) {
                if !matches!(
                    self.active_cells()[i].ground,
                    Ground::Water | Ground::CaveWall
                ) && !self.wall_at(x, y)
                    && !self.near_campfire(spawn, 150.0)
                {
                    let roll = hash(self.save.elapsed as u32, 42) % 10;
                    let kind = if roll == 0 {
                        CreatureKind::Golem
                    } else if roll <= 3 {
                        CreatureKind::Wolf
                    } else {
                        CreatureKind::Shade
                    };
                    let health = match kind {
                        CreatureKind::Shade => 2,
                        CreatureKind::Wolf => 3,
                        CreatureKind::Golem => 6,
                    };
                    self.save.creatures.push(Creature {
                        x: spawn.x,
                        y: spawn.y,
                        health,
                        kind,
                    });
                }
            }
        }
        self.update_creatures(dt);
        if self.save.health <= 0.0 {
            self.inventory_open = false;
            self.layout_mode = false;
            self.camera_dragging = false;
            self.save_timer = 0.0;
            return true;
        }
        if self.save_timer >= 8.0 {
            self.save_timer = 0.0;
            true
        } else {
            false
        }
    }

    fn try_attack(&mut self) -> bool {
        if self.player_attack_cooldown > 0.0 {
            return false;
        }
        self.player_attack_cooldown = 0.35;
        self.attack()
    }

    fn respawn(&mut self) {
        let center_x = (MAP_SIZE / 2) as i32;
        let center_y = (MAP_SIZE / 2) as i32;
        let mut spawn = vec2(
            (center_x as f32 + 0.5) * TILE,
            (center_y as f32 + 0.5) * TILE,
        );
        if self.blocked(spawn) {
            'search: for radius in 1..MAP_SIZE as i32 {
                for y in (center_y - radius).max(0)..=(center_y + radius).min(MAP_SIZE as i32 - 1) {
                    for x in
                        (center_x - radius).max(0)..=(center_x + radius).min(MAP_SIZE as i32 - 1)
                    {
                        if (x - center_x).abs() + (y - center_y).abs() != radius {
                            continue;
                        }
                        let candidate = vec2((x as f32 + 0.5) * TILE, (y as f32 + 0.5) * TILE);
                        if !self.blocked(candidate) {
                            spawn = candidate;
                            break 'search;
                        }
                    }
                }
            }
        }
        self.save.in_cave = false;
        self.save.player = [spawn.x, spawn.y];
        self.save.surface_player = [spawn.x, spawn.y];
        self.save.health = 100.0;
        self.save.hunger = self.save.hunger.max(60.0).min(100.0);
        self.save
            .creatures
            .retain(|c| vec2(c.x, c.y).distance(spawn) > TILE * 6.0);
        self.player_facing = vec2(0.0, 1.0);
        self.player_attack_cooldown = 0.0;
        self.damage_cooldown = 0.0;
        self.inventory_open = false;
        self.layout_mode = false;
        self.camera_yaw = 0.0;
        self.camera_pitch = 0.48;
        self.camera_zoom = 9.0;
        self.save_timer = 8.0;
        self.notify("Has regresado al refugio. Conservas tu inventario.");
    }

    fn is_night(&self) -> bool {
        self.save.elapsed.is_finite() && (self.save.elapsed % 240.0) > 160.0
    }
}

fn hash(x: u32, y: u32) -> u32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

#[cfg(not(target_os = "android"))]
fn persistence_path() -> Result<PathBuf, String> {
    Ok(PathBuf::from(SAVE_FILE))
}

#[cfg(target_os = "android")]
fn persistence_path() -> Result<PathBuf, String> {
    use jni::objects::{JObject, JString};
    use jni::JavaVM;

    let context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let activity = unsafe { JObject::from_raw(context.context().cast()) };
    let directory = env
        .call_method(&activity, "getFilesDir", "()Ljava/io/File;", &[])
        .and_then(|value| value.l())
        .map_err(|e| e.to_string())?;
    let path: JString = env
        .call_method(&directory, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .and_then(|value| value.l())
        .map_err(|e| e.to_string())?
        .into();
    let path = env
        .get_string(&path)
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .into_owned();
    Ok(PathBuf::from(path).join(SAVE_FILE))
}

fn draw_button(label: &str, rect: Rect, active: bool, accent: bool) {
    let color = if active {
        Color::new(0.76, 0.55, 0.27, 0.98)
    } else if accent {
        Color::new(0.19, 0.36, 0.27, 0.94)
    } else {
        Color::new(0.10, 0.16, 0.14, 0.88)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        2.0,
        Color::new(0.82, 0.72, 0.46, 0.9),
    );
    let size = if label.len() > 10 { 15.0 } else { 18.0 };
    let dims = measure_text(label, None, size as u16, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - dims.width) / 2.0,
        rect.y + rect.h / 2.0 + dims.height / 3.0,
        size,
        WHITE,
    );
}

fn inside(rect: Rect, p: Vec2) -> bool {
    p.x >= rect.x && p.x <= rect.x + rect.w && p.y >= rect.y && p.y <= rect.y + rect.h
}

fn inventory_panel_rect(width: f32, height: f32) -> Rect {
    let panel_width = (width - 24.0).min(620.0).max(280.0);
    let panel_height = (height - 24.0).min(296.0).max(220.0);
    Rect::new(
        (width - panel_width) * 0.5,
        (height - panel_height) * 0.5,
        panel_width,
        panel_height,
    )
}

fn inventory_action_rects(width: f32, height: f32) -> [Rect; 11] {
    let panel = inventory_panel_rect(width, height);
    let gap = 6.0;
    let side = 14.0;
    let button_width = (panel.w - side * 2.0 - gap * 3.0) / 4.0;
    let button_height = 30.0;
    let x = panel.x + side;
    let row1 = panel.y + panel.h - 120.0;
    let row2 = row1 + 38.0;
    let row3 = row2 + 38.0;
    [
        Rect::new(x, row1, button_width, button_height),
        Rect::new(x + button_width + gap, row1, button_width, button_height),
        Rect::new(
            x + (button_width + gap) * 2.0,
            row1,
            button_width,
            button_height,
        ),
        Rect::new(
            x + (button_width + gap) * 3.0,
            row1,
            button_width,
            button_height,
        ),
        Rect::new(x, row2, button_width, button_height),
        Rect::new(x + button_width + gap, row2, button_width, button_height),
        Rect::new(
            x + (button_width + gap) * 2.0,
            row2,
            button_width,
            button_height,
        ),
        Rect::new(
            x + (button_width + gap) * 3.0,
            row2,
            button_width,
            button_height,
        ),
        Rect::new(x, row3, (panel.w - side * 2.0 - gap) / 2.0, button_height),
        Rect::new(
            x + (panel.w - side * 2.0 - gap) / 2.0 + gap,
            row3,
            (panel.w - side * 2.0 - gap) / 2.0,
            button_height,
        ),
        Rect::new(panel.x + panel.w - 88.0, panel.y + 9.0, 76.0, 28.0),
    ]
}

fn camera_sensitivity_rects(width: f32) -> (Rect, Rect) {
    (
        Rect::new(width - 250.0, 92.0, 54.0, 42.0),
        Rect::new(width - 190.0, 92.0, 54.0, 42.0),
    )
}

fn draw_scene(game: &Game, camera: Vec2) {
    let width = screen_width();
    let height = screen_height();
    let left = ((camera.x - width / 2.0) / TILE).floor() as i32 - 1;
    let top = ((camera.y - height / 2.0) / TILE).floor() as i32 - 1;
    let right = left + (width / TILE).ceil() as i32 + 3;
    let bottom = top + (height / TILE).ceil() as i32 + 3;
    let active_cells = game.active_cells();
    for y in top.max(0)..bottom.min(MAP_SIZE as i32) {
        for x in left.max(0)..right.min(MAP_SIZE as i32) {
            let i = y as usize * MAP_SIZE + x as usize;
            let cell = active_cells[i];
            let screen = vec2(
                x as f32 * TILE - camera.x + width / 2.0,
                y as f32 * TILE - camera.y + height / 2.0,
            );
            let base = match cell.ground {
                Ground::Grass if hash(x as u32, y as u32).is_multiple_of(4) => {
                    Color::new(0.29, 0.48, 0.26, 1.0)
                }
                Ground::Grass => Color::new(0.34, 0.54, 0.29, 1.0),
                Ground::Dirt => Color::new(0.51, 0.43, 0.28, 1.0),
                Ground::Water => Color::new(0.20, 0.42, 0.53, 1.0),
                Ground::Sand => Color::new(0.72, 0.63, 0.39, 1.0),
                Ground::Snow => Color::new(0.78, 0.84, 0.88, 1.0),
                Ground::Rocky => Color::new(0.39, 0.40, 0.38, 1.0),
                Ground::Moss => Color::new(0.20, 0.39, 0.26, 1.0),
                Ground::CaveFloor => Color::new(0.19, 0.21, 0.23, 1.0),
                Ground::CaveWall => Color::new(0.08, 0.10, 0.12, 1.0),
            };
            draw_rectangle(screen.x, screen.y, TILE + 1.0, TILE + 1.0, base);
            match cell.resource.filter(|_| !cell.depleted) {
                Some(Resource::Tree) => {
                    draw_rectangle(
                        screen.x + 17.0,
                        screen.y + 21.0,
                        7.0,
                        15.0,
                        Color::new(0.37, 0.25, 0.13, 1.0),
                    );
                    draw_circle(
                        screen.x + 20.0,
                        screen.y + 19.0,
                        14.5,
                        Color::new(0.12, 0.32, 0.18, 1.0),
                    );
                    draw_circle(
                        screen.x + 13.0,
                        screen.y + 23.0,
                        8.0,
                        Color::new(0.17, 0.39, 0.20, 1.0),
                    );
                    draw_circle(
                        screen.x + 27.0,
                        screen.y + 21.0,
                        8.0,
                        Color::new(0.20, 0.43, 0.22, 1.0),
                    );
                }
                Some(Resource::Rock) => {
                    draw_circle(
                        screen.x + 20.0,
                        screen.y + 24.0,
                        11.0,
                        Color::new(0.52, 0.54, 0.49, 1.0),
                    );
                    draw_circle(
                        screen.x + 17.0,
                        screen.y + 20.0,
                        5.0,
                        Color::new(0.68, 0.70, 0.65, 1.0),
                    );
                }
                Some(Resource::BerryBush) => {
                    draw_circle(
                        screen.x + 20.0,
                        screen.y + 25.0,
                        10.0,
                        Color::new(0.12, 0.36, 0.19, 1.0),
                    );
                    draw_circle(
                        screen.x + 15.0,
                        screen.y + 23.0,
                        2.2,
                        Color::new(0.83, 0.23, 0.25, 1.0),
                    );
                    draw_circle(
                        screen.x + 24.0,
                        screen.y + 27.0,
                        2.2,
                        Color::new(0.90, 0.33, 0.27, 1.0),
                    );
                    draw_circle(
                        screen.x + 22.0,
                        screen.y + 19.0,
                        2.2,
                        Color::new(0.90, 0.33, 0.27, 1.0),
                    );
                }
                Some(Resource::Crystal) => {
                    draw_circle(
                        screen.x + 20.0,
                        screen.y + 22.0,
                        8.0,
                        Color::new(0.22, 0.75, 0.92, 1.0),
                    );
                    draw_circle(
                        screen.x + 20.0,
                        screen.y + 14.0,
                        4.0,
                        Color::new(0.67, 0.96, 1.0, 1.0),
                    );
                }
                Some(Resource::CopperOre) | Some(Resource::IronOre) => {
                    let ore_color = if cell.resource == Some(Resource::CopperOre) {
                        Color::new(0.78, 0.39, 0.20, 1.0)
                    } else {
                        Color::new(0.72, 0.76, 0.80, 1.0)
                    };
                    draw_circle(
                        screen.x + 20.0,
                        screen.y + 24.0,
                        11.0,
                        Color::new(0.40, 0.42, 0.43, 1.0),
                    );
                    draw_circle(screen.x + 15.0, screen.y + 20.0, 3.4, ore_color);
                    draw_circle(screen.x + 25.0, screen.y + 27.0, 3.4, ore_color);
                }
                None => {
                    if hash(x as u32, y as u32).is_multiple_of(17) && cell.ground == Ground::Grass {
                        draw_circle(
                            screen.x + 11.0,
                            screen.y + 13.0,
                            1.4,
                            Color::new(0.81, 0.75, 0.42, 1.0),
                        );
                    }
                }
            }
            if game.wall_at(x, y) {
                let wood_wall = game
                    .save
                    .walls
                    .iter()
                    .find(|w| w[0] as i32 == x && w[1] as i32 == y)
                    .is_some_and(|w| w[2] == 0);
                let wall_color = if wood_wall {
                    Color::new(0.47, 0.30, 0.17, 1.0)
                } else {
                    Color::new(0.52, 0.56, 0.53, 1.0)
                };
                draw_rectangle(screen.x + 4.0, screen.y + 4.0, 32.0, 32.0, wall_color);
                draw_rectangle_lines(
                    screen.x + 4.0,
                    screen.y + 4.0,
                    32.0,
                    32.0,
                    2.0,
                    Color::new(0.19, 0.20, 0.16, 1.0),
                );
            }
        }
    }

    for creature in &game.save.creatures {
        let p = vec2(
            creature.x - camera.x + width / 2.0,
            creature.y - camera.y + height / 2.0,
        );
        draw_circle(p.x, p.y, 13.0, Color::new(0.18, 0.13, 0.22, 1.0));
        draw_circle(p.x - 4.0, p.y - 2.0, 2.0, Color::new(0.96, 0.24, 0.20, 1.0));
        draw_circle(p.x + 4.0, p.y - 2.0, 2.0, Color::new(0.96, 0.24, 0.20, 1.0));
    }

    let player = vec2(
        game.save.player[0] - camera.x + width / 2.0,
        game.save.player[1] - camera.y + height / 2.0,
    );
    draw_circle(
        player.x,
        player.y + 4.0,
        12.0,
        Color::new(0.10, 0.14, 0.12, 0.35),
    );
    draw_circle(player.x, player.y, 10.5, Color::new(0.83, 0.68, 0.46, 1.0));
    draw_rectangle(
        player.x - 8.0,
        player.y - 4.0,
        16.0,
        8.0,
        Color::new(0.28, 0.43, 0.35, 1.0),
    );
    draw_circle(
        player.x - 3.0,
        player.y - 1.0,
        1.2,
        Color::new(0.12, 0.11, 0.09, 1.0),
    );
    draw_circle(
        player.x + 3.0,
        player.y - 1.0,
        1.2,
        Color::new(0.12, 0.11, 0.09, 1.0),
    );

    if game.is_night() {
        draw_rectangle(0.0, 0.0, width, height, Color::new(0.04, 0.07, 0.19, 0.40));
        draw_circle(
            player.x,
            player.y,
            115.0,
            Color::new(0.96, 0.79, 0.43, 0.06),
        );
    }
}

fn draw_ui(game: &Game, pointer: Vec2, pressed: bool) -> (Vec<Rect>, Rect, Rect) {
    let w = screen_width();
    let h = screen_height();
    draw_rectangle(
        12.0,
        12.0,
        (w - 24.0).min(430.0),
        72.0,
        Color::new(0.06, 0.10, 0.08, 0.84),
    );
    draw_text(
        "FSL: REFUGIO",
        24.0,
        35.0,
        20.0,
        Color::new(0.95, 0.82, 0.53, 1.0),
    );
    draw_text(
        format!(
            "M{} P{} B{} Cu{} Fe{} Cr{}",
            game.save.wood,
            game.save.stone,
            game.save.berries,
            game.save.copper_ore,
            game.save.iron_ore,
            game.save.crystals
        ),
        24.0,
        58.0,
        15.0,
        WHITE,
    );
    draw_text(
        format!(
            "VIDA {:03.0}  HAMBRE {:03.0}  H{} P{} E{}",
            game.save.health,
            game.save.hunger,
            game.save.axe_durability,
            game.save.pickaxe_durability,
            game.save.sword_durability
        ),
        24.0,
        77.0,
        12.0,
        Color::new(0.90, 0.84, 0.70, 1.0),
    );

    let size = if w < 520.0 { 62.0 } else { 76.0 };
    let gap = 8.0;
    let buttons_offset = vec2(
        game.save.controls.buttons_offset[0],
        game.save.controls.buttons_offset[1],
    );
    let x = w - size - 16.0 + buttons_offset.x;
    let y = h - size - 18.0 + buttons_offset.y;
    let buttons = vec![
        Rect::new(x, y, size, size),
        Rect::new(x - size - gap, y, size, size),
        Rect::new(x, y - size - gap, size, size),
        Rect::new(x - size - gap, y - size - gap, size, size),
        Rect::new(x - size - gap, y - 2.0 * (size + gap), size, size),
        Rect::new(x, y - 2.0 * (size + gap), size, size),
    ];
    let labels = [
        if game.build_mode { "COLOCAR" } else { "USAR" },
        "MOCHILA",
        "BAYAS",
        match game.selected_wall {
            0 => "MADERA",
            1 => "PIEDRA",
            _ => "REFORZADO",
        },
        if game.build_mode {
            "MODO: OBRA"
        } else {
            "CONSTRUIR"
        },
        "ATACAR",
    ];
    for (i, rect) in buttons.iter().enumerate() {
        draw_button(labels[i], *rect, pressed && inside(*rect, pointer), i == 0);
    }

    let joystick_offset = vec2(
        game.save.controls.joystick_offset[0],
        game.save.controls.joystick_offset[1],
    );
    let joystick = Rect::new(
        18.0 + joystick_offset.x,
        h - 168.0 + joystick_offset.y,
        142.0,
        142.0,
    );
    draw_circle(
        joystick.x + joystick.w / 2.0,
        joystick.y + joystick.h / 2.0,
        57.0,
        Color::new(0.06, 0.11, 0.09, 0.46),
    );
    draw_circle_lines(
        joystick.x + joystick.w / 2.0,
        joystick.y + joystick.h / 2.0,
        57.0,
        3.0,
        Color::new(0.82, 0.76, 0.59, 0.55),
    );
    draw_circle(
        joystick.x + joystick.w / 2.0,
        joystick.y + joystick.h / 2.0,
        9.0,
        Color::new(0.94, 0.85, 0.61, 0.70),
    );
    let edit_rect = Rect::new(w - 132.0, 92.0, 116.0, 42.0);
    draw_button(
        if game.layout_mode {
            "GUARDAR UI"
        } else {
            "MOVER UI"
        },
        edit_rect,
        false,
        game.layout_mode,
    );
    let (camera_less, camera_more) = camera_sensitivity_rects(w);
    draw_text(
        format!("CAMARA {:.1}x", game.save.camera_sensitivity),
        camera_less.x,
        84.0,
        12.0,
        Color::new(0.94, 0.86, 0.66, 1.0),
    );
    draw_button("CAM -", camera_less, false, false);
    draw_button("CAM +", camera_more, false, false);
    let message_rect = Rect::new(w * 0.5 - 190.0, 140.0, 380.0, 38.0);
    let player_pos = vec2(game.save.player[0], game.save.player[1]);
    let cave_hint =
        if game.save.in_cave && player_pos.distance(vec2(32.5 * TILE, 32.5 * TILE)) < TILE * 5.0 {
            Some("USAR: volver a la superficie")
        } else if game.save.in_cave {
            Some("CUEVA: explora los tuneles y busca el portal central")
        } else if game.save.cave_entrances.iter().any(|site| {
            player_pos.distance(vec2(
                (site[0] as f32 + 0.5) * TILE,
                (site[1] as f32 + 0.5) * TILE,
            )) < TILE * 2.5
        }) {
            Some("USAR: entrar en la cueva")
        } else if game.save.ruins.iter().any(|site| {
            site[2] == 0
                && player_pos.distance(vec2(
                    (site[0] as f32 + 0.5) * TILE,
                    (site[1] as f32 + 0.5) * TILE,
                )) < TILE * 2.5
        }) {
            Some("USAR: explorar las ruinas y recoger su botin")
        } else {
            None
        };
    if let Some(hint) = cave_hint {
        draw_text(hint, 16.0, 118.0, 13.0, Color::new(0.88, 0.94, 0.90, 1.0));
    }
    if game.message_timer > 0.0 {
        draw_rectangle(
            message_rect.x,
            message_rect.y,
            message_rect.w,
            message_rect.h,
            Color::new(0.07, 0.10, 0.08, 0.85),
        );
        let text = &game.message;
        let dims = measure_text(text, None, 17, 1.0);
        draw_text(
            text,
            message_rect.x + (message_rect.w - dims.width) / 2.0,
            message_rect.y + 25.0,
            17.0,
            WHITE,
        );
    }
    if !game.save_error.is_empty() {
        draw_text(
            format!("Error al guardar: {}", game.save_error),
            16.0,
            h - 8.0,
            13.0,
            RED,
        );
    }
    if game.inventory_open {
        let panel = inventory_panel_rect(w, h);
        let buttons = inventory_action_rects(w, h);
        draw_rectangle(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            Color::new(0.045, 0.075, 0.065, 0.98),
        );
        draw_rectangle_lines(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            2.0,
            Color::new(0.82, 0.72, 0.46, 0.95),
        );
        draw_text(
            "MOCHILA · FABRICACION",
            panel.x + 14.0,
            panel.y + 29.0,
            19.0,
            Color::new(0.95, 0.82, 0.53, 1.0),
        );
        draw_button(
            "CERRAR",
            buttons[10],
            pressed && inside(buttons[10], pointer),
            false,
        );
        let ink = Color::new(0.92, 0.93, 0.87, 1.0);
        let muted = Color::new(0.74, 0.79, 0.72, 1.0);
        draw_text(
            format!(
                "Madera {}   Piedra {}   Bayas {}",
                game.save.wood, game.save.stone, game.save.berries
            ),
            panel.x + 14.0,
            panel.y + 57.0,
            14.0,
            ink,
        );
        draw_text(
            format!(
                "Cobre {}   Hierro {}   Cristales {}   Lingotes Cu {} / Fe {}",
                game.save.copper_ore,
                game.save.iron_ore,
                game.save.crystals,
                game.save.copper_ingots,
                game.save.iron_ingots
            ),
            panel.x + 14.0,
            panel.y + 78.0,
            14.0,
            ink,
        );
        draw_text(
            format!(
                "Vida {:03.0}   Hambre {:03.0}",
                game.save.health, game.save.hunger
            ),
            panel.x + 14.0,
            panel.y + 99.0,
            14.0,
            ink,
        );
        draw_text(
            format!(
                "Hacha {}  Pico {}  Espada {}  Armadura {}",
                game.save.axe_durability,
                game.save.pickaxe_durability,
                game.save.sword_durability,
                game.save.armor_durability
            ),
            panel.x + 14.0,
            panel.y + 126.0,
            13.0,
            muted,
        );
        draw_text(
            format!(
                "Banco {}   Horno {}   Fogatas {}   Antorchas {}",
                game.save.workbenches.len(),
                game.save.furnaces.len(),
                game.save.campfires.len(),
                game.save.torches.len()
            ),
            panel.x + 14.0,
            panel.y + 148.0,
            13.0,
            muted,
        );
        let labels = [
            "HACHA",
            "PICO",
            "ESPADA",
            "ARMADURA",
            "FOGATA",
            "BANCO",
            "HORNO",
            "ANTORCHA",
            "FUNDIR COBRE",
            "FUNDIR HIERRO",
        ];
        for (index, label) in labels.iter().enumerate() {
            draw_button(
                *label,
                buttons[index],
                pressed && inside(buttons[index], pointer),
                index >= 4,
            );
        }
        draw_text(
            "Equipo avanzado y fundición requieren estar cerca de su estación.",
            panel.x + 14.0,
            panel.y + 170.0,
            11.0,
            muted,
        );
        let _ = ink;
    }
    if game.save.health <= 0.0 {
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.015, 0.025, 0.035, 0.82));
        let heading = "HAS CAIDO";
        let heading_size = measure_text(heading, None, 36, 1.0);
        draw_text(
            heading,
            (w - heading_size.width) * 0.5,
            h * 0.43,
            36.0,
            Color::new(0.96, 0.79, 0.53, 1.0),
        );
        let detail = "Vuelve al refugio. Conservas tus recursos y construcciones.";
        let detail_size = measure_text(detail, None, 16, 1.0);
        draw_text(detail, (w - detail_size.width) * 0.5, h * 0.51, 16.0, WHITE);
        let respawn = respawn_button_rect(w, h);
        draw_button(
            "REAPARECER",
            respawn,
            pressed && inside(respawn, pointer),
            true,
        );
    }
    (buttons, joystick, message_rect)
}

fn respawn_button_rect(width: f32, height: f32) -> Rect {
    Rect::new(width * 0.5 - 105.0, height * 0.58, 210.0, 52.0)
}

fn persist_game(game: &Game, save_path: &Result<PathBuf, String>) -> Result<(), String> {
    let path = save_path.as_ref().map_err(|error| error.clone())?;
    let mut save = game.save.clone();
    save.format_version = SAVE_VERSION;
    let bytes =
        serde_json::to_vec(&save).map_err(|e| format!("No se pudo serializar la partida: {e}"))?;
    persistence::atomic_write(path, &bytes)
        .map_err(|e| format!("No se pudo guardar la partida: {e}"))
}

fn load_game(path: &PathBuf) -> (Game, Option<String>) {
    let backup = PathBuf::from(format!("{}.bak", path.display()));
    let corrupt = PathBuf::from(format!("{}.corrupt", path.display()));
    match fs::read(path) {
        Ok(bytes) => {
            if let Some(game) = Game::load(&bytes) {
                return (game, None);
            }
            if let Ok(backup_bytes) = fs::read(&backup) {
                if let Some(game) = Game::load(&backup_bytes) {
                    let _ = fs::copy(path, &corrupt);
                    return (
                        game,
                        Some("Partida principal dañada: se recuperó la copia de seguridad.".into()),
                    );
                }
            }
            let _ = fs::copy(path, &corrupt);
            (Game::new(), Some("La partida está dañada y no hay una copia válida. Se creó un mundo nuevo; el archivo original se conservó.".into()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Ok(backup_bytes) = fs::read(&backup) {
                if let Some(game) = Game::load(&backup_bytes) {
                    return (
                        game,
                        Some("Se recuperó la partida desde la copia de seguridad.".into()),
                    );
                }
            }
            (Game::new(), None)
        }
        Err(error) => {
            if let Ok(backup_bytes) = fs::read(&backup) {
                if let Some(game) = Game::load(&backup_bytes) {
                    return (
                        game,
                        Some(format!(
                            "No se pudo leer el archivo principal; se recuperó la copia: {error}"
                        )),
                    );
                }
            }
            (
                Game::new(),
                Some(format!("No se pudo leer la partida: {error}")),
            )
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "FSL: Refugio".into(),
        window_width: 960,
        window_height: 600,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let save_path = persistence_path();
    let (mut game, load_warning) = match &save_path {
        Ok(path) => load_game(path),
        Err(error) => (Game::new(), Some(error.clone())),
    };
    if let Some(warning) = load_warning {
        game.save_error = warning;
    }
    loop {
        let dt = get_frame_time().min(0.05);
        let w = screen_width();
        let h = screen_height();
        let _camera = vec2(game.save.player[0], game.save.player[1]);

        let mut movement = vec2(0.0, 0.0);
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            movement.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            movement.x += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            movement.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            movement.y += 1.0;
        }

        let joystick_offset = vec2(
            game.save.controls.joystick_offset[0],
            game.save.controls.joystick_offset[1],
        );
        let joystick_rect = Rect::new(
            18.0 + joystick_offset.x,
            h - 168.0 + joystick_offset.y,
            142.0,
            142.0,
        );
        let active_touches = touches();
        let mut pointer = vec2(mouse_position().0, mouse_position().1);
        let mut pressed = is_mouse_button_pressed(MouseButton::Left);
        let mut pointer_down = is_mouse_button_down(MouseButton::Left);
        let mut taps = Vec::new();
        if pressed {
            taps.push(pointer);
        }
        let mut joystick_vector = Vec2::ZERO;
        for touch in &active_touches {
            pointer = touch.position;
            let is_start = touch.phase == TouchPhase::Started;
            pointer_down |= touch.phase != TouchPhase::Ended;
            pressed |= is_start;
            if is_start {
                taps.push(touch.position);
            }
            if inside(joystick_rect, touch.position) {
                let center = vec2(
                    joystick_rect.x + joystick_rect.w / 2.0,
                    joystick_rect.y + joystick_rect.h / 2.0,
                );
                joystick_vector = ((touch.position - center) / 57.0).clamp_length_max(1.0);
            }
        }
        if joystick_vector.length_squared() > 0.0 && !game.layout_mode {
            movement = joystick_vector;
        }

        let button_size = if w < 520.0 { 62.0 } else { 76.0 };
        let buttons_offset = vec2(
            game.save.controls.buttons_offset[0],
            game.save.controls.buttons_offset[1],
        );
        let bx = w - button_size - 16.0 + buttons_offset.x;
        let by = h - button_size - 18.0 + buttons_offset.y;
        let gap = 8.0;
        let action = Rect::new(bx, by, button_size, button_size);
        let inventory = Rect::new(bx - button_size - gap, by, button_size, button_size);
        let food = Rect::new(bx, by - button_size - gap, button_size, button_size);
        let material = Rect::new(
            bx - button_size - gap,
            by - button_size - gap,
            button_size,
            button_size,
        );
        let fight = Rect::new(bx, by - 2.0 * (button_size + gap), button_size, button_size);
        let mode = Rect::new(
            bx - button_size - gap,
            by - 2.0 * (button_size + gap),
            button_size,
            button_size,
        );
        let edit_layout = Rect::new(w - 132.0, 92.0, 116.0, 42.0);
        let (camera_less, camera_more) = camera_sensitivity_rects(w);
        let hit_camera_less = taps.iter().any(|point| inside(camera_less, *point));
        let hit_camera_more = taps.iter().any(|point| inside(camera_more, *point));
        let hit_edit_layout = taps.iter().any(|point| inside(edit_layout, *point));
        let was_dead = game.save.health <= 0.0;
        if !was_dead && (hit_camera_less || hit_camera_more) {
            let delta = if hit_camera_more { 0.1 } else { -0.1 };
            game.save.camera_sensitivity = (game.save.camera_sensitivity + delta).clamp(0.25, 2.0);
            match persist_game(&game, &save_path) {
                Ok(()) => game.save_error.clear(),
                Err(error) => game.save_error = error,
            }
            game.notify("Sensibilidad de cámara guardada.");
        }
        if !was_dead && (hit_edit_layout || is_key_pressed(KeyCode::L)) {
            let was_editing = game.layout_mode;
            game.layout_mode = !game.layout_mode;
            game.dragging_layout = 0;
            game.notify(if game.layout_mode {
                "Arrastra el joystick o el grupo de botones. Pulsa GUARDAR UI al terminar."
            } else {
                "Distribucion de controles guardada."
            });
            if was_editing {
                match persist_game(&game, &save_path) {
                    Ok(()) => game.save_error.clear(),
                    Err(error) => game.save_error = error,
                }
            }
        }
        if game.layout_mode {
            if pressed && !hit_edit_layout {
                if taps.iter().any(|point| inside(joystick_rect, *point)) {
                    game.dragging_layout = 1;
                    game.last_pointer = pointer;
                } else if taps.iter().any(|point| {
                    [action, inventory, food, material, fight, mode]
                        .iter()
                        .any(|r| inside(*r, *point))
                }) {
                    game.dragging_layout = 2;
                    game.last_pointer = pointer;
                }
            }
            if pointer_down && game.dragging_layout != 0 {
                let delta = pointer - game.last_pointer;
                if game.dragging_layout == 1 {
                    game.save.controls.joystick_offset[0] = (game.save.controls.joystick_offset[0]
                        + delta.x)
                        .clamp(-w + 150.0, w - 150.0);
                    game.save.controls.joystick_offset[1] = (game.save.controls.joystick_offset[1]
                        + delta.y)
                        .clamp(-h + 180.0, h - 180.0);
                } else {
                    game.save.controls.buttons_offset[0] = (game.save.controls.buttons_offset[0]
                        + delta.x)
                        .clamp(-w + 160.0, w - 160.0);
                    game.save.controls.buttons_offset[1] = (game.save.controls.buttons_offset[1]
                        + delta.y)
                        .clamp(-h + 220.0, h - 220.0);
                }
                game.last_pointer = pointer;
            }
            if !pointer_down {
                game.dragging_layout = 0;
            }
            // La distribucion se guarda al salir del editor, no en cada fotograma.
        } else {
            game.dragging_layout = 0;
        }
        let hit_action = taps.iter().any(|point| inside(action, *point));
        let hit_inventory = taps.iter().any(|point| inside(inventory, *point));
        let hit_food = taps.iter().any(|point| inside(food, *point));
        let hit_material = taps.iter().any(|point| inside(material, *point));
        let hit_mode = taps.iter().any(|point| inside(mode, *point));
        let hit_fight = taps.iter().any(|point| inside(fight, *point));
        if was_dead
            && taps
                .iter()
                .any(|point| inside(respawn_button_rect(w, h), *point))
        {
            game.respawn();
            match persist_game(&game, &save_path) {
                Ok(()) => game.save_error.clear(),
                Err(error) => game.save_error = error,
            }
        }

        // Cámara táctil: arrastra una zona libre para girar y usa dos dedos para zoom.
        if !was_dead && !game.layout_mode && !game.inventory_open && active_touches.len() >= 2 {
            let distance = active_touches[0]
                .position
                .distance(active_touches[1].position);
            if game.last_pinch_distance > 0.0 {
                game.camera_zoom = (game.camera_zoom
                    - (distance - game.last_pinch_distance) * 0.025 * game.save.camera_sensitivity)
                    .clamp(5.0, 16.0);
            }
            game.last_pinch_distance = distance;
            game.camera_dragging = false;
        } else {
            game.last_pinch_distance = 0.0;
            if let Some(touch) = active_touches.first() {
                if touch.phase == TouchPhase::Started {
                    let p = touch.position;
                    let on_ui = inside(joystick_rect, p)
                        || [
                            action,
                            inventory,
                            food,
                            material,
                            fight,
                            mode,
                            edit_layout,
                            camera_less,
                            camera_more,
                        ]
                        .iter()
                        .any(|r| inside(*r, p));
                    game.camera_dragging = !on_ui && !game.layout_mode && !game.inventory_open;
                    game.last_pointer = p;
                } else if game.camera_dragging && touch.phase != TouchPhase::Ended {
                    let delta = touch.position - game.last_pointer;
                    game.camera_yaw -= delta.x * 0.008 * game.save.camera_sensitivity;
                    game.camera_pitch = (game.camera_pitch
                        + delta.y * 0.004 * game.save.camera_sensitivity)
                        .clamp(0.18, 0.95);
                    game.last_pointer = touch.position;
                }
                if touch.phase == TouchPhase::Ended {
                    game.camera_dragging = false;
                }
            } else {
                game.camera_dragging = false;
            }
        }
        if !was_dead && hit_inventory && !game.layout_mode {
            game.inventory_open = !game.inventory_open;
        }
        if !was_dead && game.save.health > 0.0 && !game.inventory_open && !game.layout_mode {
            let mut dirty = false;
            if is_key_pressed(KeyCode::B) {
                game.build_mode = !game.build_mode;
            }
            if is_key_pressed(KeyCode::Key1) {
                game.selected_wall = 0;
            }
            if is_key_pressed(KeyCode::Key2) {
                game.selected_wall = 1;
            }
            if is_key_pressed(KeyCode::Key3) {
                game.selected_wall = 2;
            }
            if is_key_pressed(KeyCode::E) {
                dirty |= game.gather();
            }
            if is_key_pressed(KeyCode::Space) || hit_fight {
                dirty |= game.try_attack();
            }
            if hit_action {
                if game.build_mode {
                    dirty |= game.build();
                } else {
                    dirty |= game.gather();
                }
            }
            if hit_food || is_key_pressed(KeyCode::F) {
                dirty |= game.eat();
            }
            if hit_material {
                game.selected_wall = (game.selected_wall + 1) % 3;
            }
            if hit_mode {
                game.build_mode = !game.build_mode;
            }
            dirty |= game.update(dt, movement);
            if dirty {
                match persist_game(&game, &save_path) {
                    Ok(()) => game.save_error.clear(),
                    Err(error) => game.save_error = error,
                }
            }
        } else if game.inventory_open {
            if is_key_pressed(KeyCode::Escape) {
                game.inventory_open = false;
            } else {
                let buttons = inventory_action_rects(w, h);
                if taps.iter().any(|point| inside(buttons[10], *point)) {
                    game.inventory_open = false;
                } else {
                    let mut crafted = false;
                    if taps.iter().any(|point| inside(buttons[0], *point)) {
                        crafted |= game.craft_axe();
                    }
                    if taps.iter().any(|point| inside(buttons[1], *point)) {
                        crafted |= game.craft_pickaxe();
                    }
                    if taps.iter().any(|point| inside(buttons[2], *point)) {
                        crafted |= game.craft_sword();
                    }
                    if taps.iter().any(|point| inside(buttons[3], *point)) {
                        crafted |= game.craft_armor();
                    }
                    if taps.iter().any(|point| inside(buttons[4], *point)) {
                        crafted |= game.craft_campfire();
                    }
                    if taps.iter().any(|point| inside(buttons[5], *point)) {
                        crafted |= game.craft_workbench();
                    }
                    if taps.iter().any(|point| inside(buttons[6], *point)) {
                        crafted |= game.craft_furnace();
                    }
                    if taps.iter().any(|point| inside(buttons[7], *point)) {
                        crafted |= game.craft_torch();
                    }
                    if taps.iter().any(|point| inside(buttons[8], *point)) {
                        crafted |= game.smelt_copper();
                    }
                    if taps.iter().any(|point| inside(buttons[9], *point)) {
                        crafted |= game.smelt_iron();
                    }
                    if crafted {
                        match persist_game(&game, &save_path) {
                            Ok(()) => game.save_error.clear(),
                            Err(error) => game.save_error = error,
                        }
                    }
                }
            }
        }

        clear_background(Color::new(0.28, 0.43, 0.25, 1.0));
        renderer3d::draw_world(
            &game.save,
            game.is_night(),
            game.camera_yaw,
            game.camera_pitch,
            game.camera_zoom,
        );
        draw_ui(&game, pointer, pressed);
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_map_has_resources_and_safe_spawn() {
        let game = Game::new();
        assert_eq!(game.save.cells.len(), MAP_SIZE * MAP_SIZE);
        assert!(!game.blocked(vec2(game.save.player[0], game.save.player[1])));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.resource == Some(Resource::Tree)));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.resource == Some(Resource::Rock)));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.ground == Ground::Sand));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.ground == Ground::Snow));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.ground == Ground::Rocky));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.ground == Ground::Moss));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.resource == Some(Resource::CopperOre)));
        assert!(game
            .save
            .cells
            .iter()
            .any(|cell| cell.resource == Some(Resource::IronOre)));
    }

    #[test]
    fn gathering_consumes_node_and_grants_materials() {
        let mut game = Game::new();
        let (x, y) = Game::tile_at(vec2(game.save.player[0], game.save.player[1]));
        let i = Game::index(x + 1, y).unwrap();
        game.save.cells[i].resource = Some(Resource::Tree);
        game.save.cells[i].depleted = false;
        assert!(game.gather());
        assert_eq!(game.save.wood, 4);
        assert!(game.save.cells[i].depleted);
        assert!(!game.gather());
    }

    #[test]
    fn walls_require_materials_and_block_movement() {
        let mut game = Game::new();
        game.player_facing = vec2(1.0, 0.0);
        assert!(!game.build());
        game.save.wood = 3;
        assert!(game.build());
        assert_eq!(game.save.wood, 0);
        assert!(game.wall_at(33, 32));
        assert!(game.blocked(vec2(33.5 * TILE, 32.5 * TILE)));
    }

    #[test]
    fn save_round_trip_preserves_world_and_inventory() {
        let mut game = Game::new();
        game.save.wood = 17;
        game.save.player = [240.0, 480.0];
        let bytes = serde_json::to_vec(&game.save).unwrap();
        let loaded = Game::load(&bytes).unwrap();
        assert_eq!(loaded.save.wood, 17);
        assert_eq!(loaded.save.player, [240.0, 480.0]);
    }

    #[test]
    fn axe_and_sword_recipes_consume_materials_and_unlock_bonuses() {
        let mut game = Game::new();
        game.save.wood = 8;
        game.save.stone = 8;
        game.save.workbenches.push([33, 32]);
        assert!(game.craft_axe());
        assert!(game.save.axe);
        assert_eq!(game.save.axe_durability, TOOL_MAX_DURABILITY);
        assert_eq!(game.save.wood, 3);
        assert_eq!(game.save.stone, 5);
        assert!(game.craft_sword());
        assert!(game.save.sword);
        assert_eq!(game.save.wood, 0);
        assert_eq!(game.save.stone, 0);
    }

    #[test]
    fn pickaxe_recipe_unlocks_faster_stone_gathering() {
        let mut game = Game::new();
        game.save.wood = 4;
        game.save.stone = 4;
        assert!(game.craft_pickaxe());
        assert!(game.save.pickaxe);
        assert_eq!(game.save.wood, 0);
        assert_eq!(game.save.stone, 0);
    }

    #[test]
    fn armor_recipe_reduces_incoming_damage() {
        let mut game = Game::new();
        game.save.wood = 8;
        game.save.stone = 6;
        game.save.workbenches.push([33, 32]);
        assert!(game.craft_armor());
        assert!(game.save.armor);
        assert_eq!(game.save.wood, 0);
        assert_eq!(game.save.stone, 0);
    }

    #[test]
    fn campfire_costs_resources_and_creates_a_safe_zone() {
        let mut game = Game::new();
        game.save.wood = 5;
        game.save.stone = 2;
        let player = vec2(game.save.player[0], game.save.player[1]);
        assert!(game.craft_campfire());
        assert_eq!(game.save.wood, 0);
        assert_eq!(game.save.stone, 0);
        assert_eq!(game.save.campfires.len(), 1);
        assert!(game.near_campfire(player, 100.0));
        assert!(!game.craft_campfire());
    }

    #[test]
    fn player_collision_checks_the_full_body_radius() {
        let mut game = Game::new();
        let water_index = Game::index(33, 32).unwrap();
        game.save.cells[water_index].ground = Ground::Water;
        assert!(game.blocked(vec2(32.9 * TILE, 32.5 * TILE)));
    }

    #[test]
    fn wall_placement_uses_facing_and_never_overwrites_a_resource() {
        let mut game = Game::new();
        game.player_facing = vec2(1.0, 0.0);
        game.save.wood = 3;
        let target = Game::index(33, 32).unwrap();
        game.save.cells[target].resource = Some(Resource::Tree);
        game.save.cells[target].depleted = false;
        assert!(!game.build());
        assert_eq!(game.save.wood, 3);
        game.save.cells[target].depleted = true;
        assert!(game.build());
        assert!(game.wall_at(33, 32));
    }

    #[test]
    fn attack_cooldown_is_shared_by_touch_and_keyboard_actions() {
        let mut game = Game::new();
        game.save.creatures.push(Creature {
            x: game.save.player[0] + 20.0,
            y: game.save.player[1],
            health: 2,
            kind: CreatureKind::Shade,
        });
        assert!(game.try_attack());
        let health_after_first_hit = game.save.creatures[0].health;
        assert!(!game.try_attack());
        assert_eq!(game.save.creatures[0].health, health_after_first_hit);
    }

    #[test]
    fn respawn_restores_player_without_resetting_world_progress() {
        let mut game = Game::new();
        game.save.health = 0.0;
        game.save.wood = 23;
        game.save.stone = 11;
        game.respawn();
        assert_eq!(game.save.health, 100.0);
        assert_eq!(game.save.wood, 23);
        assert_eq!(game.save.stone, 11);
        assert_eq!(game.save.player, [32.5 * TILE, 32.5 * TILE]);
    }

    #[test]
    fn invalid_save_state_is_rejected() {
        let mut value = serde_json::to_value(Game::new().save).unwrap();
        value["health"] = serde_json::json!(150.0);
        assert!(Game::load(&serde_json::to_vec(&value).unwrap()).is_none());

        let mut value = serde_json::to_value(Game::new().save).unwrap();
        value["player"][0] = serde_json::json!("not-a-number");
        assert!(Game::load(&serde_json::to_vec(&value).unwrap()).is_none());

        let mut value = serde_json::to_value(Game::new().save).unwrap();
        value["format_version"] = serde_json::json!(SAVE_VERSION + 1);
        assert!(Game::load(&serde_json::to_vec(&value).unwrap()).is_none());
    }

    #[test]
    fn save_load_recovers_backup_after_corruption() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("fsl-game-recovery-{}-{unique}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("save.json");
        let backup = PathBuf::from(format!("{}.bak", path.display()));
        let corrupt = PathBuf::from(format!("{}.corrupt", path.display()));
        let valid_save = serde_json::to_vec(&Game::new().save).unwrap();

        fs::write(&path, b"{ invalid json").unwrap();
        fs::write(&backup, valid_save).unwrap();

        let (recovered, warning) = load_game(&path);
        assert_eq!(recovered.save.format_version, SAVE_VERSION);
        assert_eq!(recovered.save.berries, 3);
        assert!(warning.is_some());
        assert!(corrupt.exists());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn persist_game_versions_saves_and_keeps_previous_copy() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("fsl-game-save-{}-{unique}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("save.json");
        let backup = PathBuf::from(format!("{}.bak", path.display()));
        let save_path = Ok(path.clone());

        let mut game = Game::new();
        game.save.wood = 5;
        persist_game(&game, &save_path).unwrap();
        game.save.wood = 18;
        persist_game(&game, &save_path).unwrap();

        let current = Game::load(&fs::read(&path).unwrap()).unwrap();
        let previous = Game::load(&fs::read(&backup).unwrap()).unwrap();
        assert_eq!(current.save.format_version, SAVE_VERSION);
        assert_eq!(current.save.wood, 18);
        assert_eq!(previous.save.wood, 5);

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn old_save_without_version_or_control_or_tool_fields_still_loads() {
        let mut value = serde_json::to_value(Game::new().save).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("format_version");
        object.remove("controls");
        object.remove("axe_durability");
        object.remove("pickaxe_durability");
        object.remove("sword_durability");
        object.remove("armor_durability");
        object.remove("camera_sensitivity");
        object.remove("copper_ore");
        object.remove("iron_ore");
        object.remove("copper_ingots");
        object.remove("iron_ingots");
        object.remove("workbenches");
        object.remove("furnaces");
        object.remove("torches");
        object.remove("axe");
        object.remove("sword");
        object.remove("pickaxe");
        object.remove("armor");
        object.remove("campfires");
        object.remove("cave_cells");
        object.remove("cave_entrances");
        object.remove("ruins");
        object.remove("in_cave");
        object.remove("surface_player");
        object.remove("crystals");
        object.remove("cave_torches");
        let bytes = serde_json::to_vec(&value).unwrap();
        let loaded = Game::load(&bytes).unwrap();
        assert_eq!(loaded.save.controls.buttons_offset, [0.0, 0.0]);
        assert!(loaded.save.campfires.is_empty());
        assert!(!loaded.save.axe);
        assert!(!loaded.save.sword);
        assert!(!loaded.save.pickaxe);
        assert!(!loaded.save.armor);
        assert_eq!(loaded.save.format_version, SAVE_VERSION);
        assert_eq!(loaded.save.camera_sensitivity, default_camera_sensitivity());
        assert!(loaded.save.workbenches.is_empty());
        assert!(loaded.save.furnaces.is_empty());
        assert!(loaded.save.torches.is_empty());
        assert_eq!(loaded.save.cave_cells.len(), MAP_SIZE * MAP_SIZE);
        assert!(!loaded.save.cave_entrances.is_empty());
        assert!(!loaded.save.ruins.is_empty());
        assert_eq!(loaded.save.crystals, 0);
        assert!(loaded.save.cave_torches.is_empty());
        assert!(!loaded.save.in_cave);
    }

    #[test]
    fn mining_ore_requires_a_working_pickaxe_and_uses_durability() {
        let mut game = Game::new();
        let index = Game::index(33, 32).unwrap();
        game.save.cells[index].resource = Some(Resource::CopperOre);
        game.save.cells[index].depleted = false;

        assert!(!game.gather());
        assert!(!game.save.cells[index].depleted);
        assert_eq!(game.save.copper_ore, 0);

        game.save.pickaxe = true;
        game.save.pickaxe_durability = 2;
        assert!(game.gather());
        assert!(game.save.cells[index].depleted);
        assert_eq!(game.save.copper_ore, 2);
        assert_eq!(game.save.stone, 1);
        assert_eq!(game.save.pickaxe_durability, 1);
    }

    #[test]
    fn broken_axe_can_be_repaired_from_the_inventory() {
        let mut game = Game::new();
        let index = Game::index(33, 32).unwrap();
        game.save.cells[index].resource = Some(Resource::Tree);
        game.save.cells[index].depleted = false;
        game.save.axe = true;
        game.save.axe_durability = 1;

        assert!(game.gather());
        assert_eq!(game.save.wood, 7);
        assert_eq!(game.save.axe_durability, 0);
        game.save.stone = 1;
        assert!(game.craft_axe());
        assert_eq!(game.save.wood, 5);
        assert_eq!(game.save.stone, 0);
        assert_eq!(game.save.axe_durability, TOOL_MAX_DURABILITY);
    }

    #[test]
    fn workbench_and_furnace_unlock_real_smelted_materials() {
        let mut game = Game::new();
        game.save.wood = 30;
        game.save.stone = 30;
        game.player_facing = vec2(1.0, 0.0);
        assert!(game.craft_workbench());
        assert!(game.near_workbench());
        game.player_facing = vec2(0.0, 1.0);
        assert!(game.craft_furnace());
        assert!(game.near_furnace());

        game.save.copper_ore = 3;
        assert!(game.smelt_copper());
        assert_eq!(game.save.copper_ore, 0);
        assert_eq!(game.save.copper_ingots, 1);
    }

    #[test]
    fn smelting_is_blocked_when_player_is_away_from_a_furnace() {
        let mut game = Game::new();
        game.save.copper_ore = 3;
        game.save.wood = 2;
        assert!(!game.smelt_copper());
        assert_eq!(game.save.copper_ore, 3);
        assert_eq!(game.save.copper_ingots, 0);
    }

    #[test]
    fn reinforced_wall_consumes_iron_ingots_and_blocks_movement() {
        let mut game = Game::new();
        game.player_facing = vec2(1.0, 0.0);
        game.selected_wall = 2;
        game.save.iron_ingots = 2;
        game.save.wood = 1;
        assert!(game.build());
        assert_eq!(game.save.iron_ingots, 0);
        assert_eq!(game.save.wood, 0);
        assert!(game.wall_at(33, 32));
        assert!(game.blocked(vec2(33.5 * TILE, 32.5 * TILE)));
    }

    #[test]
    fn creature_species_drop_distinct_materials_when_defeated() {
        let mut game = Game::new();
        game.save.creatures.push(Creature {
            x: game.save.player[0] + 20.0,
            y: game.save.player[1],
            health: 1,
            kind: CreatureKind::Golem,
        });
        assert!(game.attack());
        assert_eq!(game.save.iron_ore, 1);
        assert_eq!(game.save.stone, 2);
    }

    #[test]
    fn cave_network_has_walkable_tunnels_walls_and_crystals() {
        let mut game = Game::new();
        assert_eq!(game.save.cave_cells.len(), MAP_SIZE * MAP_SIZE);
        assert!(game
            .save
            .cave_cells
            .iter()
            .any(|c| c.ground == Ground::CaveFloor));
        assert!(game
            .save
            .cave_cells
            .iter()
            .any(|c| c.ground == Ground::CaveWall));
        assert!(game
            .save
            .cave_cells
            .iter()
            .any(|c| c.resource == Some(Resource::Crystal)));
        game.save.in_cave = true;
        assert!(!game.blocked(vec2(32.5 * TILE, 36.5 * TILE)));
        assert!(game.blocked(vec2(5.5 * TILE, 5.5 * TILE)));
    }

    #[test]
    fn cave_entrance_saves_surface_position_and_returns_safely() {
        let mut game = Game::new();
        let site = game.save.cave_entrances[0];
        game.save.player = [(site[0] as f32 + 0.5) * TILE, (site[1] as f32 + 0.5) * TILE];
        let surface = game.save.player;
        assert!(game.gather());
        assert!(game.save.in_cave);
        assert_eq!(game.save.surface_player, surface);
        game.save.player = [32.5 * TILE, 32.5 * TILE];
        assert!(game.gather());
        assert!(!game.save.in_cave);
        assert_eq!(game.save.player, surface);
    }

    #[test]
    fn ruins_can_only_be_looted_once() {
        let mut game = Game::new();
        let site = game.save.ruins[0];
        game.save.player = [(site[0] as f32 + 0.5) * TILE, (site[1] as f32 + 0.5) * TILE];
        let nearby_resource = Game::index(site[0] as i32 + 1, site[1] as i32).unwrap();
        game.save.cells[nearby_resource].resource = Some(Resource::Tree);
        game.save.cells[nearby_resource].depleted = false;
        let before = (game.save.wood, game.save.stone, game.save.crystals);
        assert!(game.gather());
        let after = (game.save.wood, game.save.stone, game.save.crystals);
        assert_eq!(after.0 - before.0, 10);
        assert_eq!(after.1 - before.1, 12);
        assert_eq!(after.2 - before.2, 1);
        assert!(!game.loot_ruin());
        assert_eq!((game.save.wood, game.save.stone, game.save.crystals), after);
    }

    #[test]
    fn cave_crystals_require_pickaxe_and_survive_save_load() {
        let mut game = Game::new();
        game.save.in_cave = true;
        game.save.player = [32.5 * TILE, 36.5 * TILE];
        let (px, py) = Game::tile_at(vec2(game.save.player[0], game.save.player[1]));
        for y in py - 1..=py + 1 {
            for x in px - 1..=px + 1 {
                let neighbor = Game::index(x, y).unwrap();
                game.save.cave_cells[neighbor].resource = None;
                game.save.cave_cells[neighbor].depleted = false;
            }
        }
        let index = Game::index(33, 36).unwrap();
        game.save.cave_cells[index].resource = Some(Resource::Crystal);
        game.save.cave_cells[index].depleted = false;
        assert!(!game.gather());
        game.save.pickaxe_durability = 2;
        assert!(game.gather());
        assert_eq!(game.save.crystals, 1);
        assert_eq!(game.save.pickaxe_durability, 1);
        let loaded = Game::load(&serde_json::to_vec(&game.save).unwrap()).unwrap();
        assert!(loaded.save.in_cave);
        assert_eq!(loaded.save.crystals, 1);
    }

    #[test]
    fn cave_torches_are_saved_separately_from_surface_torches() {
        let mut game = Game::new();
        game.save.in_cave = true;
        game.save.wood = 2;
        game.player_facing = vec2(1.0, 0.0);
        let torch_site = Game::index(33, 32).unwrap();
        game.save.cave_cells[torch_site].resource = None;
        game.save.cave_cells[torch_site].depleted = false;
        assert!(game.craft_torch());
        assert_eq!(game.save.torches.len(), 0);
        assert_eq!(game.save.cave_torches.len(), 1);
        let loaded = Game::load(&serde_json::to_vec(&game.save).unwrap()).unwrap();
        assert_eq!(loaded.save.cave_torches.len(), 1);
        assert!(loaded.save.torches.is_empty());
    }

    #[test]
    fn camera_sensitivity_is_saved_and_validated() {
        let mut game = Game::new();
        game.save.camera_sensitivity = 1.7;
        let loaded = Game::load(&serde_json::to_vec(&game.save).unwrap()).unwrap();
        assert_eq!(loaded.save.camera_sensitivity, 1.7);

        let mut value = serde_json::to_value(Game::new().save).unwrap();
        value["camera_sensitivity"] = serde_json::json!(8.0);
        assert!(Game::load(&serde_json::to_vec(&value).unwrap()).is_none());
    }
}
