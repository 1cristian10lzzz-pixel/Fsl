use macroquad::prelude::*;
use std::collections::HashMap;
mod mesh;
mod physics;
mod raycast;
mod render;
mod save;
mod world;

const WORLD_RADIUS: i32 = 12;
const WORLD_SEED: u64 = 0x5449_5441_4E;

#[derive(Clone, Copy)]
struct Block { x: i32, y: i32, z: i32, kind: u8 }

fn make_world() -> Vec<Block> {
    let mut blocks = Vec::new();
    // The visible prototype is now populated by the same deterministic chunk
    // generator that the persistent world system will use.
    for chunk_z in -1..=0 {
        for chunk_x in -1..=0 {
            let chunk = world::generate_chunk(
                WORLD_SEED,
                world::ChunkPos { x: chunk_x, z: chunk_z },
            );
            for z in 0..world::CHUNK_SIZE {
                for x in 0..world::CHUNK_SIZE {
                    let world_x = chunk_x * world::CHUNK_SIZE as i32 + x as i32;
                    let world_z = chunk_z * world::CHUNK_SIZE as i32 + z as i32;
                    if world_x.abs() > WORLD_RADIUS || world_z.abs() > WORLD_RADIUS {
                        continue;
                    }
                    for y in 0..world::WORLD_HEIGHT {
                        let kind = match chunk.get(x, y, z) {
                            world::BlockId::Air | world::BlockId::Water => continue,
                            world::BlockId::Grass => 0,
                            world::BlockId::Dirt => 1,
                            world::BlockId::Stone => 2,
                            world::BlockId::Sand => 3,
                        };
                        blocks.push(Block {
                            x: world_x,
                            y: y as i32,
                            z: world_z,
                            kind,
                        });
                    }
                }
            }
        }
    }
    blocks
}

fn block_id_from_kind(kind: u8) -> world::BlockId {
    match kind {
        0 => world::BlockId::Grass,
        1 => world::BlockId::Dirt,
        2 => world::BlockId::Stone,
        _ => world::BlockId::Sand,
    }
}

fn build_world_meshes(
    blocks: &HashMap<(i32, i32, i32), world::BlockId>,
) -> Vec<macroquad::models::Mesh> {
    let mut meshes = Vec::new();
    for chunk_z in -1..=0 {
        for chunk_x in -1..=0 {
            let mut chunk_meshes = render::build_chunk_render_batches(chunk_x, chunk_z, |x, y, z| {
                blocks.get(&(x, y, z)).copied().unwrap_or(world::BlockId::Air)
            });
            meshes.append(&mut chunk_meshes);
        }
    }
    meshes
}


#[macroquad::main("TITÁN")]
async fn main() {
    let mut blocks = make_world();
    let mut block_map: HashMap<(i32, i32, i32), world::BlockId> = blocks.iter().map(|b| ((b.x, b.y, b.z), block_id_from_kind(b.kind))).collect();
    let mut render_meshes = build_world_meshes(&block_map);
    let spawn_y = (world::terrain_height(WORLD_SEED, 0, 8).clamp(1, world::WORLD_HEIGHT as i32 - 2) + 1) as f32;
    let mut player = vec3(0.0, spawn_y, 8.0);
    let mut vertical_velocity = 0.0_f32;
    let mut grounded = false;
    let mut yaw = 0.0_f32;
    let mut pitch = -0.45_f32;
    let mut selected = 0_u8;
    let mut message = String::from("Explora, rompe y construye");
    let mut message_timer = 4.0_f32;

    loop {
        let dt = get_frame_time().min(0.05);
        let forward = vec3(yaw.sin(), 0.0, -yaw.cos());
        let right = vec3(yaw.cos(), 0.0, yaw.sin());
        let mut movement = Vec3::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { movement += forward; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { movement -= forward; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { movement += right; }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { movement -= right; }
        if is_key_pressed(KeyCode::Space) && grounded { vertical_velocity = 8.5; }
        vertical_velocity -= 24.0 * dt;
        let horizontal = if movement.length() > 0.0 { movement.normalize() * 5.0 } else { Vec3::ZERO };
        let motion = physics::move_player(
            player.to_array(),
            [horizontal.x, vertical_velocity, horizontal.z],
            dt,
            |x, y, z| block_map.contains_key(&(x, y, z)),
        );
        player = vec3(motion.position[0], motion.position[1], motion.position[2]);
        vertical_velocity = motion.velocity[1];
        grounded = motion.grounded;
        if is_key_pressed(KeyCode::Key1) { selected = 0; }
        if is_key_pressed(KeyCode::Key2) { selected = 1; }
        if is_key_pressed(KeyCode::Key3) { selected = 2; }

        let look = vec3(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
        let camera_position = player + vec3(0.0, 1.62, 0.0);
        let target = camera_position + look * 3.0;
        let ray_hit = raycast::cast_voxels(
            camera_position.to_array(),
            look.to_array(),
            6.0,
            |x, y, z| block_map.contains_key(&(x, y, z)),
        );
        let camera = Camera3D {
            position: camera_position,
            target,
            up: vec3(0.0, 1.0, 0.0),
            ..Default::default()
        };
        set_camera(&camera);
        clear_background(Color::from_rgba(133, 190, 231, 255));
        for mesh in &render_meshes { macroquad::models::draw_mesh(mesh); }
        draw_grid(40, 1.0, GRAY, DARKGRAY);
        set_default_camera();

        let sw = screen_width();
        let sh = screen_height();
        draw_rectangle(12.0, 12.0, 290.0, 66.0, Color::from_rgba(12, 18, 25, 190));
        draw_text("TITÁN  |  Prototipo jugable 3D", 24.0, 38.0, 22.0, WHITE);
        draw_text("WASD mover  |  Espacio saltar  |  1-3 bloques", 24.0, 63.0, 15.0, LIGHTGRAY);

        let joystick = vec2(72.0, sh - 78.0);
        draw_circle(joystick.x, joystick.y, 48.0, Color::from_rgba(20, 28, 38, 150));
        draw_circle_lines(joystick.x, joystick.y, 48.0, 2.0, WHITE);
        draw_text("MOVER", joystick.x - 25.0, joystick.y + 5.0, 15.0, WHITE);
        let break_rect = Rect::new(sw - 148.0, sh - 108.0, 62.0, 62.0);
        let place_rect = Rect::new(sw - 76.0, sh - 108.0, 62.0, 62.0);
        let jump_rect = Rect::new(sw - 112.0, sh - 178.0, 96.0, 56.0);
        draw_rectangle(break_rect.x, break_rect.y, break_rect.w, break_rect.h, Color::from_rgba(130, 55, 48, 220));
        draw_rectangle(place_rect.x, place_rect.y, place_rect.w, place_rect.h, Color::from_rgba(48, 112, 70, 220));
        draw_text("ROMPER", break_rect.x + 5.0, break_rect.y + 36.0, 14.0, WHITE);
        draw_text("PONER", place_rect.x + 8.0, place_rect.y + 36.0, 14.0, WHITE);
        draw_rectangle(jump_rect.x, jump_rect.y, jump_rect.w, jump_rect.h, Color::from_rgba(50, 92, 145, 220));
        draw_text("SALTAR", jump_rect.x + 18.0, jump_rect.y + 34.0, 16.0, WHITE);

        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx < 150.0 && my > sh - 145.0 {
                let delta = vec2(mx - joystick.x, my - joystick.y);
                if delta.length() > 10.0 {
                    let touch = (right * delta.x - forward * delta.y) * 2.75;
                    let moved = physics::move_player(
                        player.to_array(),
                        [touch.x, 0.0, touch.z],
                        dt,
                        |x, y, z| block_map.contains_key(&(x, y, z)),
                    );
                    player = vec3(moved.position[0], moved.position[1], moved.position[2]);
                }
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if break_rect.contains(vec2(mx, my)) {
                if let Some(hit) = ray_hit {
                    if let Some(i) = blocks.iter().position(|b| [b.x, b.y, b.z] == hit.block) {
                        let removed = blocks.remove(i);
                        block_map.remove(&(removed.x, removed.y, removed.z));
                        render_meshes = build_world_meshes(&block_map);
                        message = "Bloque eliminado".to_string();
                    }
                }
            } else if place_rect.contains(vec2(mx, my)) {
                if let Some(hit) = ray_hit {
                    let [bx, by, bz] = hit.previous;
                    if !block_map.contains_key(&(bx, by, bz)) {
                        blocks.push(Block { x: bx, y: by, z: bz, kind: selected });
                        block_map.insert((bx, by, bz), block_id_from_kind(selected));
                        render_meshes = build_world_meshes(&block_map);
                        message = "Bloque colocado".to_string();
                    }
                }
            } else if jump_rect.contains(vec2(mx, my)) {
                if grounded {
                    vertical_velocity = 8.5;
                    grounded = false;
                }
            }
        }
        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if mx > 150.0 && my < sh - 120.0 {
                let delta = mouse_delta_position();
                yaw -= delta.x * screen_width() * 0.003;
                pitch = (pitch + delta.y * screen_height() * 0.003).clamp(-1.2, 1.2);
            }
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            if let Some(hit) = ray_hit {
                if let Some(i) = blocks.iter().position(|b| [b.x, b.y, b.z] == hit.block) {
                    let removed = blocks.remove(i);
                    block_map.remove(&(removed.x, removed.y, removed.z));
                    render_meshes = build_world_meshes(&block_map);
                }
            }
        }
        if is_key_pressed(KeyCode::Q) { yaw -= 0.12; }
        if is_key_pressed(KeyCode::E) { yaw += 0.12; }
        if is_key_pressed(KeyCode::R) { pitch = (pitch + 0.08).clamp(-1.2, 1.2); }
        if is_key_pressed(KeyCode::F) { pitch = (pitch - 0.08).clamp(-1.2, 1.2); }

        let palette = [GREEN, BROWN, GRAY];
        draw_circle(sw - 110.0, 36.0, 12.0, palette[selected as usize]);
        draw_text("Bloque", sw - 94.0, 42.0, 18.0, WHITE);
        message_timer -= dt;
        if message_timer <= 0.0 { message = "Toca ROMPER o PONER para editar el mundo".to_string(); }
        draw_text(&message, 24.0, sh - 18.0, 18.0, WHITE);
        if is_mouse_button_pressed(MouseButton::Left) { message_timer = 2.0; }
        next_frame().await;
    }
}
