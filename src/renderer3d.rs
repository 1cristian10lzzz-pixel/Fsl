use super::{Ground, Resource, Save, MAP_SIZE, TILE};
use macroquad::prelude::*;

/// Renderiza el mundo de supervivencia como un escenario voxel 3D.
pub fn draw_world(save: &Save, night: bool, yaw: f32, pitch: f32, zoom: f32) {
    let player_x = save.player[0] / TILE;
    let player_z = save.player[1] / TILE;
    let px = player_x.floor() as i32;
    let pz = player_z.floor() as i32;
    let cells = if save.in_cave {
        &save.cave_cells
    } else {
        &save.cells
    };
    let active_torches = if save.in_cave {
        &save.cave_torches
    } else {
        &save.torches
    };
    // Índices compactos creados una vez por fotograma: búsqueda O(1) y sin
    // asignaciones por bloque en el bucle de renderizado.
    let mut wall_map = [0_u8; MAP_SIZE * MAP_SIZE];
    for wall in &save.walls {
        let x = wall[0] as i32;
        let z = wall[1] as i32;
        if x >= 0 && z >= 0 && x < MAP_SIZE as i32 && z < MAP_SIZE as i32 {
            wall_map[z as usize * MAP_SIZE + x as usize] = wall[2] as u8 + 1;
        }
    }
    let mut torch_light = [false; MAP_SIZE * MAP_SIZE];
    if save.in_cave {
        for torch in active_torches {
            let tx = torch[0] as i32;
            let tz = torch[1] as i32;
            for dz in -4_i32..=4 {
                for dx in -4_i32..=4 {
                    let x = tx + dx;
                    let z = tz + dz;
                    if dx * dx + dz * dz <= 16
                        && x >= 0
                        && z >= 0
                        && x < MAP_SIZE as i32
                        && z < MAP_SIZE as i32
                    {
                        torch_light[z as usize * MAP_SIZE + x as usize] = true;
                    }
                }
            }
        }
    }
    let horizontal = zoom * pitch.cos();
    let camera = Camera3D {
        position: vec3(
            player_x + yaw.sin() * horizontal,
            1.5 + zoom * pitch.sin(),
            player_z + yaw.cos() * horizontal,
        ),
        target: vec3(player_x, 0.35, player_z),
        up: vec3(0.0, 1.0, 0.0),
        fovy: 52.0,
        ..Default::default()
    };
    set_camera(&camera);

    // Terreno visible alrededor del jugador: limita los cubos para móviles.
    for z in (pz - 14).max(0)..(pz + 15).min(MAP_SIZE as i32) {
        for x in (px - 14).max(0)..(px + 15).min(MAP_SIZE as i32) {
            let idx = z as usize * MAP_SIZE + x as usize;
            let cell = cells[idx];
            let center = vec3(x as f32 + 0.5, -0.12, z as f32 + 0.5);
            let ground_color = match cell.ground {
                Ground::Grass => {
                    if (x * 13 + z * 7) % 5 == 0 {
                        Color::new(0.25, 0.43, 0.22, 1.0)
                    } else {
                        Color::new(0.34, 0.53, 0.27, 1.0)
                    }
                }
                Ground::Dirt => Color::new(0.48, 0.37, 0.24, 1.0),
                Ground::Water => Color::new(0.12, 0.34, 0.52, 1.0),
                Ground::Sand => Color::new(0.72, 0.62, 0.38, 1.0),
                Ground::Snow => Color::new(0.78, 0.84, 0.90, 1.0),
                Ground::Rocky => Color::new(0.39, 0.40, 0.38, 1.0),
                Ground::Moss => Color::new(0.20, 0.39, 0.26, 1.0),
                Ground::CaveFloor => {
                    if torch_light[idx] {
                        Color::new(0.28, 0.30, 0.25, 1.0)
                    } else {
                        Color::new(0.10, 0.12, 0.15, 1.0)
                    }
                }
                Ground::CaveWall => Color::new(0.09, 0.11, 0.14, 1.0),
            };
            if cell.ground == Ground::CaveWall {
                draw_cube(
                    vec3(x as f32 + 0.5, 0.55, z as f32 + 0.5),
                    vec3(1.0, 1.1, 1.0),
                    None,
                    ground_color,
                );
            } else {
                draw_cube(center, vec3(1.0, 0.24, 1.0), None, ground_color);
            }
            if cell.ground == Ground::Water {
                draw_cube(
                    vec3(x as f32 + 0.5, 0.015, z as f32 + 0.5),
                    vec3(0.92, 0.035, 0.92),
                    None,
                    Color::new(0.22, 0.53, 0.69, 0.82),
                );
            }

            // Nivel de detalle por distancia: los objetos lejanos se simplifican
            // a su terreno base; los objetos cercanos conservan su geometría completa.
            let near_detail = (x - px).abs().max((z - pz).abs()) <= 10;
            if near_detail && !cell.depleted {
                match cell.resource {
                    Some(Resource::Tree) => {
                        draw_cube(
                            vec3(x as f32 + 0.5, 0.58, z as f32 + 0.5),
                            vec3(0.22, 1.15, 0.22),
                            None,
                            Color::new(0.35, 0.22, 0.12, 1.0),
                        );
                        draw_cube(
                            vec3(x as f32 + 0.5, 1.45, z as f32 + 0.5),
                            vec3(0.95, 1.05, 0.95),
                            None,
                            Color::new(0.12, 0.34, 0.17, 1.0),
                        );
                        draw_cube(
                            vec3(x as f32 + 0.18, 1.12, z as f32 + 0.5),
                            vec3(0.58, 0.58, 0.58),
                            None,
                            Color::new(0.17, 0.42, 0.20, 1.0),
                        );
                    }
                    Some(Resource::Rock) => {
                        draw_cube(
                            vec3(x as f32 + 0.5, 0.28, z as f32 + 0.5),
                            vec3(0.66, 0.56, 0.62),
                            None,
                            Color::new(0.55, 0.58, 0.57, 1.0),
                        );
                        draw_cube(
                            vec3(x as f32 + 0.38, 0.55, z as f32 + 0.48),
                            vec3(0.30, 0.24, 0.32),
                            None,
                            Color::new(0.70, 0.72, 0.68, 1.0),
                        );
                    }
                    Some(Resource::BerryBush) => {
                        draw_cube(
                            vec3(x as f32 + 0.5, 0.30, z as f32 + 0.5),
                            vec3(0.72, 0.52, 0.72),
                            None,
                            Color::new(0.13, 0.37, 0.19, 1.0),
                        );
                        for (bx, bz) in [(0.28, 0.32), (0.68, 0.60), (0.50, 0.76)] {
                            draw_cube(
                                vec3(x as f32 + bx, 0.57, z as f32 + bz),
                                vec3(0.12, 0.12, 0.12),
                                None,
                                Color::new(0.88, 0.18, 0.23, 1.0),
                            );
                        }
                    }
                    Some(Resource::CopperOre) => {
                        draw_cube(
                            vec3(x as f32 + 0.5, 0.31, z as f32 + 0.5),
                            vec3(0.72, 0.58, 0.68),
                            None,
                            Color::new(0.40, 0.41, 0.42, 1.0),
                        );
                        for (ox, oy, oz) in
                            [(0.30, 0.48, 0.32), (0.66, 0.54, 0.58), (0.45, 0.25, 0.72)]
                        {
                            draw_cube(
                                vec3(x as f32 + ox, oy, z as f32 + oz),
                                vec3(0.18, 0.16, 0.18),
                                None,
                                Color::new(0.78, 0.39, 0.20, 1.0),
                            );
                        }
                    }
                    Some(Resource::Crystal) => {
                        draw_cube(
                            vec3(x as f32 + 0.5, 0.38, z as f32 + 0.5),
                            vec3(0.56, 0.76, 0.56),
                            None,
                            Color::new(0.17, 0.62, 0.82, 1.0),
                        );
                        draw_cube(
                            vec3(x as f32 + 0.5, 0.82, z as f32 + 0.5),
                            vec3(0.22, 0.32, 0.22),
                            None,
                            Color::new(0.65, 0.94, 1.0, 1.0),
                        );
                    }
                    Some(Resource::IronOre) => {
                        draw_cube(
                            vec3(x as f32 + 0.5, 0.31, z as f32 + 0.5),
                            vec3(0.72, 0.58, 0.68),
                            None,
                            Color::new(0.39, 0.42, 0.45, 1.0),
                        );
                        for (ox, oy, oz) in
                            [(0.30, 0.48, 0.32), (0.66, 0.54, 0.58), (0.45, 0.25, 0.72)]
                        {
                            draw_cube(
                                vec3(x as f32 + ox, oy, z as f32 + oz),
                                vec3(0.18, 0.16, 0.18),
                                None,
                                Color::new(0.70, 0.74, 0.79, 1.0),
                            );
                        }
                    }
                    None => {}
                }
            }

            let wall_kind = wall_map[idx];
            if wall_kind > 0 {
                let color = match wall_kind - 1 {
                    0 => Color::new(0.48, 0.29, 0.15, 1.0),
                    1 => Color::new(0.52, 0.56, 0.57, 1.0),
                    _ => Color::new(0.37, 0.44, 0.47, 1.0),
                };
                draw_cube(
                    vec3(x as f32 + 0.5, 0.55, z as f32 + 0.5),
                    vec3(0.92, 1.1, 0.92),
                    None,
                    color,
                );
                draw_cube_wires(
                    vec3(x as f32 + 0.5, 0.55, z as f32 + 0.5),
                    vec3(0.92, 1.1, 0.92),
                    BLACK,
                );
            }
        }
    }

    if !save.in_cave {
        for site in &save.cave_entrances {
            let x = site[0] as f32;
            let z = site[1] as f32;
            if (x - player_x).abs() < 18.0 && (z - player_z).abs() < 18.0 {
                draw_cube(
                    vec3(x + 0.5, 0.12, z + 0.5),
                    vec3(0.92, 0.18, 0.92),
                    None,
                    Color::new(0.30, 0.32, 0.34, 1.0),
                );
                draw_cube(
                    vec3(x + 0.5, 0.17, z + 0.5),
                    vec3(0.52, 0.045, 0.52),
                    None,
                    Color::new(0.015, 0.02, 0.025, 1.0),
                );
                for (dx, dz) in [(-0.34, -0.30), (0.34, -0.30), (-0.34, 0.30), (0.34, 0.30)] {
                    draw_cube(
                        vec3(x + 0.5 + dx, 0.28, z + 0.5 + dz),
                        vec3(0.28, 0.32, 0.28),
                        None,
                        Color::new(0.43, 0.45, 0.46, 1.0),
                    );
                }
            }
        }
        for site in &save.ruins {
            let x = site[0] as f32;
            let z = site[1] as f32;
            if (x - player_x).abs() < 18.0 && (z - player_z).abs() < 18.0 {
                for (dx, dz, height) in [
                    (-0.34, -0.34, 0.88),
                    (0.34, -0.34, 0.68),
                    (-0.34, 0.34, 0.72),
                    (0.34, 0.34, 0.98),
                ] {
                    draw_cube(
                        vec3(x + 0.5 + dx, height * 0.5, z + 0.5 + dz),
                        vec3(0.30, height, 0.30),
                        None,
                        Color::new(0.43, 0.45, 0.44, 1.0),
                    );
                }
                draw_cube(
                    vec3(x + 0.5, 0.20, z + 0.5),
                    vec3(0.72, 0.34, 0.70),
                    None,
                    Color::new(0.30, 0.31, 0.29, 1.0),
                );
                if site[2] == 0 {
                    draw_cube(
                        vec3(x + 0.5, 0.40, z + 0.5),
                        vec3(0.46, 0.22, 0.44),
                        None,
                        Color::new(0.56, 0.32, 0.10, 1.0),
                    );
                    draw_cube(
                        vec3(x + 0.5, 0.53, z + 0.5),
                        vec3(0.48, 0.08, 0.46),
                        None,
                        Color::new(0.89, 0.66, 0.25, 1.0),
                    );
                }
            }
        }
    } else if (player_x - 32.5).abs() < 18.0 && (player_z - 32.5).abs() < 18.0 {
        // Portal de regreso, visible desde el interior.
        draw_cube(
            vec3(32.5, 0.16, 32.5),
            vec3(1.0, 0.22, 1.0),
            None,
            Color::new(0.28, 0.30, 0.33, 1.0),
        );
        draw_cube(
            vec3(32.5, 0.30, 32.5),
            vec3(0.56, 0.045, 0.56),
            None,
            Color::new(0.08, 0.24, 0.31, 1.0),
        );
    }

    // Banco de trabajo: tablero, patas y detalles de herramienta.
    for station in &save.workbenches {
        let x = station[0] as f32;
        let z = station[1] as f32;
        if (x - player_x).abs() < 18.0 && (z - player_z).abs() < 18.0 {
            draw_cube(
                vec3(x + 0.5, 0.48, z + 0.5),
                vec3(0.92, 0.18, 0.82),
                None,
                Color::new(0.42, 0.25, 0.13, 1.0),
            );
            for (dx, dz) in [(0.12, 0.12), (0.88, 0.12), (0.12, 0.88), (0.88, 0.88)] {
                draw_cube(
                    vec3(x + dx, 0.22, z + dz),
                    vec3(0.12, 0.48, 0.12),
                    None,
                    Color::new(0.29, 0.18, 0.11, 1.0),
                );
            }
            draw_cube(
                vec3(x + 0.50, 0.60, z + 0.47),
                vec3(0.28, 0.08, 0.28),
                None,
                Color::new(0.67, 0.60, 0.45, 1.0),
            );
        }
    }

    // Hornos: bloque de piedra con boca caliente.
    for station in &save.furnaces {
        let x = station[0] as f32;
        let z = station[1] as f32;
        if (x - player_x).abs() < 18.0 && (z - player_z).abs() < 18.0 {
            draw_cube(
                vec3(x + 0.5, 0.42, z + 0.5),
                vec3(0.90, 0.82, 0.90),
                None,
                Color::new(0.43, 0.45, 0.45, 1.0),
            );
            draw_cube(
                vec3(x + 0.5, 0.35, z + 0.05),
                vec3(0.42, 0.38, 0.07),
                None,
                Color::new(0.08, 0.10, 0.11, 1.0),
            );
            draw_cube(
                vec3(x + 0.5, 0.35, z + 0.10),
                vec3(0.22, 0.17, 0.05),
                None,
                Color::new(1.0, 0.37, 0.06, 1.0),
            );
        }
    }

    // Antorchas: poste y llama luminosa.
    for torch in active_torches {
        let x = torch[0] as f32;
        let z = torch[1] as f32;
        if (x - player_x).abs() < 18.0 && (z - player_z).abs() < 18.0 {
            draw_cube(
                vec3(x + 0.5, 0.40, z + 0.5),
                vec3(0.12, 0.72, 0.12),
                None,
                Color::new(0.34, 0.21, 0.12, 1.0),
            );
            draw_cube(
                vec3(x + 0.5, 0.88, z + 0.5),
                vec3(0.20, 0.24, 0.20),
                None,
                Color::new(1.0, 0.55, 0.10, 1.0),
            );
            draw_cube(
                vec3(x + 0.5, 1.05, z + 0.5),
                vec3(0.11, 0.18, 0.11),
                None,
                Color::new(1.0, 0.85, 0.35, 1.0),
            );
        }
    }

    // Fogatas: base de piedra y llama voxel visible incluso durante la noche.
    for campfire in &save.campfires {
        let x = campfire[0] as f32;
        let z = campfire[1] as f32;
        if (x - player_x).abs() < 18.0 && (z - player_z).abs() < 18.0 {
            draw_cube(
                vec3(x + 0.5, 0.12, z + 0.5),
                vec3(0.82, 0.24, 0.82),
                None,
                Color::new(0.34, 0.34, 0.32, 1.0),
            );
            draw_cube(
                vec3(x + 0.5, 0.43, z + 0.5),
                vec3(0.20, 0.48, 0.20),
                None,
                Color::new(1.0, 0.34, 0.06, 1.0),
            );
            draw_cube(
                vec3(x + 0.5, 0.66, z + 0.5),
                vec3(0.12, 0.30, 0.12),
                None,
                Color::new(1.0, 0.78, 0.20, 1.0),
            );
        }
    }

    for creature in save.creatures.iter().filter(|_| !save.in_cave) {
        let x = creature.x / TILE;
        let z = creature.y / TILE;
        if (x - player_x).abs() < 18.0 && (z - player_z).abs() < 18.0 {
            let (body, eye) = match creature.kind {
                super::CreatureKind::Shade => (
                    Color::new(0.20, 0.12, 0.24, 1.0),
                    Color::new(1.0, 0.18, 0.12, 1.0),
                ),
                super::CreatureKind::Wolf => (
                    Color::new(0.42, 0.34, 0.28, 1.0),
                    Color::new(0.95, 0.68, 0.20, 1.0),
                ),
                super::CreatureKind::Golem => (
                    Color::new(0.38, 0.43, 0.47, 1.0),
                    Color::new(0.35, 0.85, 1.0, 1.0),
                ),
            };
            let size = if creature.kind == super::CreatureKind::Golem {
                0.78
            } else {
                0.58
            };
            draw_cube(
                vec3(
                    x,
                    if creature.kind == super::CreatureKind::Golem {
                        0.62
                    } else {
                        0.48
                    },
                    z,
                ),
                vec3(
                    size,
                    if creature.kind == super::CreatureKind::Golem {
                        1.18
                    } else {
                        0.86
                    },
                    size,
                ),
                None,
                body,
            );
            draw_cube(
                vec3(x - 0.13, 0.65, z - 0.28),
                vec3(0.09, 0.09, 0.05),
                None,
                eye,
            );
            draw_cube(
                vec3(x + 0.13, 0.65, z - 0.28),
                vec3(0.09, 0.09, 0.05),
                None,
                eye,
            );
        }
    }

    draw_cube(
        vec3(player_x, 0.62, player_z),
        vec3(0.48, 1.12, 0.48),
        None,
        Color::new(0.78, 0.62, 0.42, 1.0),
    );
    draw_cube(
        vec3(player_x, 0.92, player_z),
        vec3(0.58, 0.48, 0.58),
        None,
        Color::new(0.22, 0.43, 0.34, 1.0),
    );
    if save.armor && save.armor_durability > 0 {
        draw_cube(
            vec3(player_x, 0.58, player_z - 0.03),
            vec3(0.54, 0.42, 0.54),
            None,
            Color::new(0.48, 0.55, 0.62, 1.0),
        );
        draw_cube(
            vec3(player_x, 0.60, player_z - 0.31),
            vec3(0.16, 0.16, 0.08),
            None,
            Color::new(0.78, 0.72, 0.52, 1.0),
        );
    }

    set_default_camera();
    if save.in_cave {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.008, 0.014, 0.025, 0.48),
        );
    } else if night {
        // Tinte nocturno; la interfaz se dibuja después y queda legible.
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.025, 0.045, 0.13, 0.34),
        );
    }
}
