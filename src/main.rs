use std::collections::HashMap;

use platformer::animation::Sprite;
use platformer::{Entity, KeyboardState, LevelManager, Projectile, Weapon, Weapons};
use sdl2::event::Event;
use sdl2::image::{InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Texture;
const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 600;
const HEALTH_BAR_X: i32 = 10;
const HEALTH_BAR_Y: i32 = 10;
const HEALTH_BAR_WIDTH: i32 = 200;
const HEALTH_BAR_HEIGHT: i32 = 20;
const MAX_HEALTH: f32 = 100.0;
const PLAYER_MODEL: &str = "./src/models/llama.png";

fn main() -> Result<(), String> {
    let _image_context = sdl2::image::init(InitFlag::PNG | InitFlag::JPG)?;
    let sdl_context = sdl2::init().map_err(|e| e.to_string())?;
    let video_subsystem = sdl_context.video().map_err(|e| e.to_string())?;

    let window = video_subsystem
        .window("Platformer", SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let texture_creator = canvas.texture_creator();
    let mut textures: HashMap<&str, Texture> = HashMap::new();
    textures.insert(
        "player",
        texture_creator.load_texture(PLAYER_MODEL).unwrap(),
    );

    let texture_data = Sprite::new("player");
    let mut player: Entity = Entity::new(100.0, 400.0, 32, 32);
    player.weapon = Weapon::Bow;
    let mut keyboard = KeyboardState::new();

    let mut level_manager = LevelManager::new(SCREEN_WIDTH, SCREEN_HEIGHT);

    let mut event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;

    let mut last_time = std::time::Instant::now();
    let mut total_time: f32 = 0.0;
    let mut projectiles: Vec<Projectile> = Vec::new();
    let mut mouse_pos: (i32, i32) = (0, 0);

    'running: loop {
        let current_time = std::time::Instant::now();
        let dt = current_time.duration_since(last_time).as_secs_f32();
        total_time += dt;
        last_time = current_time;

        let level = level_manager.current_level();
        let platforms = level_manager.levels[level].platforms.clone();

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    keycode: Some(key), ..
                } => keyboard.press(key),
                Event::KeyUp {
                    keycode: Some(key), ..
                } => keyboard.release(key),
                Event::MouseMotion { x, y, .. } => {
                    mouse_pos = (x, y);
                }
                Event::MouseButtonDown { mouse_btn, .. } => {
                    if mouse_btn == sdl2::mouse::MouseButton::Left && player.weapon.is_ranged() {
                        let dx = mouse_pos.0 as f32 - player.pos[0];
                        let dy = mouse_pos.1 as f32 - player.pos[1];
                        let len = (dx * dx + dy * dy).sqrt();
                        if len > 0.0 {
                            let speed = 500.0;
                            let vx = (dx / len) * speed;
                            let vy = (dy / len) * speed;
                            let damage = player.weapon.get_damage(300);
                            let projectile = Projectile::new(
                                player.pos[0],
                                player.pos[1],
                                vx,
                                vy,
                                damage,
                                player.weapon.get_type(),
                            );
                            projectiles.push(projectile);
                        }
                    }
                }
                _ => {}
            }
        }

        canvas.set_draw_color(Color::RGB(30, 30, 50));
        canvas.clear();
        player.handle_input(&keyboard);
        player.check_platform_collision(&platforms);
        player.update(dt);
        {
            let monsters = &mut level_manager.levels[level].monsters;
            for monster in monsters.iter_mut() {
                monster.update(&player, &platforms);

                if player.check_collision_with(&monster.entity) {
                    player.deal_damage_to(&mut monster.entity, total_time);
                }
                if monster.entity.check_collision_with(&player) {
                    monster.entity.deal_damage_to(&mut player, total_time);
                }
                canvas.set_draw_color(Color::RGB(150, 50, 200));
                canvas
                    .fill_rect(monster.entity.to_rect())
                    .map_err(|e| e.to_string())?;

                let monster_health_width = ((monster.entity.health / MAX_HEALTH) * 40.0) as u32;
                if monster_health_width > 0 {
                    canvas.set_draw_color(Color::RGB(80, 0, 0));
                    canvas
                        .fill_rect(Rect::new(
                            monster.entity.pos[0] as i32 - 4,
                            monster.entity.pos[1] as i32 - 10,
                            40,
                            6,
                        ))
                        .map_err(|e| e.to_string())?;

                    canvas.set_draw_color(Color::RGB(0, 255, 0));
                    canvas
                        .fill_rect(Rect::new(
                            monster.entity.pos[0] as i32 - 4,
                            monster.entity.pos[1] as i32 - 10,
                            monster_health_width,
                            6,
                        ))
                        .map_err(|e| e.to_string())?;
                }
            }
        }

        for projectile in projectiles.iter_mut() {
            projectile.update(dt);
        }
        projectiles.retain(|p| p.is_alive());

        for projectile in &projectiles {
            let monsters = &mut level_manager.levels[level].monsters;
            for monster in monsters.iter_mut() {
                let dx = projectile.pos[0] - monster.entity.pos[0];
                let dy = projectile.pos[1] - monster.entity.pos[1];
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 20.0 {
                    monster.entity.take_damage(projectile.damage);
                    monster.entity.statusevect = projectile.damage_type;
                    monster.entity.last_damage_time = total_time;
                    break;
                }
            }
        }

        level_manager.check_level_transition(&mut player);

        canvas.set_draw_color(Color::RGB(100, 200, 100));
        for platform in &platforms {
            canvas
                .fill_rect(platform.to_rect())
                .map_err(|e| e.to_string())?;
        }

        canvas.set_draw_color(Color::RGB(255, 100, 100));
        canvas
            .fill_rect(player.to_rect())
            .map_err(|e| e.to_string())?;

        canvas.set_draw_color(Color::RGB(255, 255, 0));
        for projectile in &projectiles {
            canvas
                .fill_rect(Rect::new(
                    projectile.pos[0] as i32,
                    projectile.pos[1] as i32,
                    8,
                    8,
                ))
                .map_err(|e| e.to_string())?;
        }

        canvas.set_draw_color(Color::RGB(80, 0, 0));
        canvas
            .fill_rect(Rect::new(
                HEALTH_BAR_X,
                HEALTH_BAR_Y,
                HEALTH_BAR_WIDTH as u32,
                HEALTH_BAR_HEIGHT as u32,
            ))
            .map_err(|e| e.to_string())?;

        let current_health_width = ((player.health / MAX_HEALTH) * HEALTH_BAR_WIDTH as f32) as u32;
        if current_health_width > 0 {
            canvas.set_draw_color(Color::RGB(0, 255, 0));
            canvas
                .fill_rect(Rect::new(
                    HEALTH_BAR_X,
                    HEALTH_BAR_Y,
                    current_health_width,
                    HEALTH_BAR_HEIGHT as u32,
                ))
                .map_err(|e| e.to_string())?;
        }
        let scale = 2.0;
        let dst = Rect::new(
            player.pos[0] as i32 - player.width / 2,
            player.pos[1] as i32 - player.height / 2,
            (player.width as f32 * scale) as u32,
            (player.height as f32 * scale) as u32,
        );
        canvas
            .copy(
                &textures["player"],
                Some(texture_data.settings.get_src_rect()),
                Some(dst),
            )
            .unwrap();

        canvas.present();
    }

    Ok(())
}
