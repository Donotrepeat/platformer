pub mod animation;
pub mod levels;
pub mod platforms;

pub use animation::Animation;
pub use animation::Sprite;
pub use levels::{Level, LevelBounds, LevelManager};
pub use platforms::Platform;

use sdl2::keyboard::Keycode;
use sdl2::rect::Rect;
use std::collections::HashSet;

pub const TIMESTEP: f32 = 0.016;
pub const GRAVITY: f32 = 600.0;
pub const PLAYER_SPEED: f32 = 600.0;
pub const JUMP_FORCE: f32 = 400.0;
pub const FRICTION: f32 = 0.9;

#[derive(Debug, Default)]
pub struct KeyboardState {
    keys: HashSet<Keycode>,
}

impl KeyboardState {
    pub fn new() -> Self {
        Self {
            keys: HashSet::new(),
        }
    }

    pub fn press(&mut self, key: Keycode) {
        self.keys.insert(key);
    }

    pub fn release(&mut self, key: Keycode) {
        self.keys.remove(&key);
    }

    pub fn is_pressed(&self, key: Keycode) -> bool {
        self.keys.contains(&key)
    }

    pub fn left_pressed(&self) -> bool {
        self.keys.contains(&Keycode::Left) || self.keys.contains(&Keycode::A)
    }

    pub fn right_pressed(&self) -> bool {
        self.keys.contains(&Keycode::Right) || self.keys.contains(&Keycode::D)
    }

    pub fn jump_pressed(&self) -> bool {
        self.keys.contains(&Keycode::Space)
            || self.keys.contains(&Keycode::Up)
            || self.keys.contains(&Keycode::W)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DamageType {
    Fire,
    Poison,
    Normal,
    Bleeding,
    Healing,
}

pub trait Weapons: std::fmt::Debug + Clone + 'static {
    fn attack(&self, other: Option<&mut Entity>, direction: f32);
    fn get_range(&self) -> [i32; 2];
    fn get_damage(&self, distance: i32) -> f32;
    fn get_type(&self) -> DamageType;
    fn is_ranged(&self) -> bool;
}

#[derive(Debug, Clone, Copy)]
pub struct NoWeapon;

#[derive(Debug, Clone, Copy)]
pub enum Weapon {
    None,
    BaseWeapon,
    Sword,
    Bow,
}

impl Weapons for NoWeapon {
    fn attack(&self, _other: Option<&mut Entity>, _direction: f32) {}
    fn get_range(&self) -> [i32; 2] {
        [0, 0]
    }
    fn get_damage(&self, _distance: i32) -> f32 {
        0.0
    }
    fn get_type(&self) -> DamageType {
        DamageType::Normal
    }
    fn is_ranged(&self) -> bool {
        false
    }
}

impl Weapon {
    pub fn get_range(&self) -> [i32; 2] {
        match self {
            Weapon::None => [0, 0],
            Weapon::BaseWeapon => [100, 200],
            Weapon::Sword => [10, 400],
            Weapon::Bow => [100, 600],
        }
    }

    pub fn get_damage(&self, distance: i32) -> f32 {
        let range = self.get_range();
        if distance < range[0] || distance > range[1] {
            return 0.0;
        }
        match self {
            Weapon::None => 0.0,
            Weapon::BaseWeapon => 2.0 * (1000.0 / distance.max(1) as f32),
            Weapon::Sword => 20.0 * (1000.0 / distance.max(1) as f32),
            Weapon::Bow => 15.0 * (1000.0 / distance.max(1) as f32),
        }
    }

    pub fn get_type(&self) -> DamageType {
        match self {
            Weapon::None => DamageType::Normal,
            Weapon::BaseWeapon => DamageType::Normal,
            Weapon::Sword => DamageType::Bleeding,
            Weapon::Bow => DamageType::Normal,
        }
    }
}

impl Weapons for Weapon {
    fn attack(&self, _other: Option<&mut Entity>, _direction: f32) {}
    fn get_range(&self) -> [i32; 2] {
        self.get_range()
    }
    fn get_damage(&self, distance: i32) -> f32 {
        self.get_damage(distance)
    }
    fn get_type(&self) -> DamageType {
        self.get_type()
    }

    fn is_ranged(&self) -> bool {
        matches!(self, Weapon::Bow)
    }
}

#[derive(Debug, Clone)]
pub struct Projectile {
    pub pos: [f32; 2],
    pub velocity: [f32; 2],
    pub damage: f32,
    pub damage_type: DamageType,
    pub lifetime: f32,
}

impl Projectile {
    pub fn new(x: f32, y: f32, vx: f32, vy: f32, damage: f32, damage_type: DamageType) -> Self {
        Self {
            pos: [x, y],
            velocity: [vx, vy],
            damage,
            damage_type,
            lifetime: 2.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.pos[0] += self.velocity[0] * dt;
        self.pos[1] += self.velocity[1] * dt;
        self.lifetime -= dt;
    }

    pub fn is_alive(&self) -> bool {
        self.lifetime > 0.0
    }
}

#[derive(Debug, Clone)]
pub struct Entity {
    pub pos: [f32; 2],
    pub velocity: [f32; 2],
    pub direction: f32,
    pub health: f32,
    pub weapon: Weapon,
    pub weight: f32,
    pub width: i32,
    pub height: i32,
    pub on_ground: bool,
    pub last_damage_time: f32,
    friction: f32,
    pub statusevect: DamageType,
}

impl Entity {
    pub fn new(x: f32, y: f32, width: i32, height: i32) -> Self {
        Self {
            pos: [x, y],
            velocity: [0.0, 0.0],
            direction: 0.0,
            health: 100.0,
            weapon: Weapon::None,
            weight: 0.5,
            width,
            height,
            on_ground: false,
            last_damage_time: -1.0,
            friction: FRICTION,
            statusevect: DamageType::Normal,
        }
    }

    pub fn to_rect(&self) -> Rect {
        Rect::new(
            self.pos[0] as i32,
            self.pos[1] as i32,
            self.width as u32,
            self.height as u32,
        )
    }

    pub fn get_damage_rect(&self) -> Rect {
        let range = self.weapon.get_range();
        Rect::new(
            self.pos[0] as i32 - (range[0] / 2),
            self.pos[1] as i32 - (range[1] / 2),
            (self.width + range[0]) as u32,
            (self.height + range[1]) as u32,
        )
    }

    pub fn update(&mut self, dt: f32) {
        if !self.on_ground {
            self.velocity[1] += GRAVITY * dt;
        } else {
            self.velocity[1] = 0.0;
        }
        self.velocity[0] *= self.friction;
        self.pos[0] += self.velocity[0] * dt;
        self.pos[1] += self.velocity[1] * dt;
        self.preform_statusevect();
    }

    pub fn jump(&mut self) {
        if self.on_ground {
            self.velocity[1] = -JUMP_FORCE;
            self.on_ground = false;
        }
    }

    pub fn move_left(&mut self) {
        self.velocity[0] = -PLAYER_SPEED;
    }

    pub fn move_right(&mut self) {
        self.velocity[0] = PLAYER_SPEED;
    }

    pub fn move_toward(&mut self, target: &[f32; 2], speed: f32) {
        if target[0] > self.pos[0] {
            self.velocity[0] = speed;
        } else {
            self.velocity[0] = -speed;
        }
    }

    pub fn move_away(&mut self, target: &[f32; 2], speed: f32) {
        if target[0] > self.pos[0] {
            self.velocity[0] = -speed;
        } else {
            self.velocity[0] = speed;
        }
    }

    pub fn distance_to(&self, target: &[f32; 2]) -> [f32; 2] {
        [target[0] - self.pos[0], target[1] - self.pos[1]]
    }

    fn preform_statusevect(&mut self) {
        match self.statusevect {
            DamageType::Normal => {}
            DamageType::Fire => self.health -= 0.5,
            DamageType::Poison => self.health -= 0.8,
            DamageType::Bleeding => self.health -= 0.1,
            DamageType::Healing => self.health += 0.5,
        }
    }

    pub fn handle_input(&mut self, keyboard: &KeyboardState) {
        let mut move_direction = 0.0;

        if keyboard.left_pressed() {
            move_direction -= 1.0;
        }
        if keyboard.right_pressed() {
            move_direction += 1.0;
        }

        if move_direction != 0.0 {
            self.velocity[0] = move_direction * PLAYER_SPEED;
        }

        if keyboard.jump_pressed() && self.on_ground {
            self.jump();
        }
    }

    pub fn check_platform_collision(&mut self, platforms: &[Platform]) {
        let player_rect = self.to_rect();
        self.on_ground = false;

        for platform in platforms {
            let plat_rect = platform.to_rect();
            if player_rect.has_intersection(plat_rect) {
                let collision = player_rect.intersection(plat_rect);
                if let Some(collision_rect) = collision {
                    let overlap_left = collision_rect.width() as i32;
                    let overlap_top = collision_rect.height() as i32;

                    let player_center_x = self.pos[0] as i32 + self.width / 2;
                    let player_center_y = self.pos[1] as i32 + self.height / 2;
                    let plat_center_x = platform.x + platform.width / 2;
                    let plat_center_y = platform.y + platform.height / 2;

                    let dx = player_center_x - plat_center_x;
                    let dy = player_center_y - plat_center_y;

                    if overlap_left < overlap_top {
                        if dx > 0 {
                            self.pos[0] += overlap_left as f32;
                        } else {
                            self.pos[0] -= overlap_left as f32;
                        }
                        self.velocity[0] = 0.0;
                    } else if dy > 0 {
                        self.pos[1] += overlap_top as f32;
                        self.velocity[1] = 0.0;
                    } else {
                        self.pos[1] -= overlap_top as f32 - 0.1;
                        self.velocity[1] = 0.0;
                        self.on_ground = true;
                        self.friction = platform.friction;
                    }
                }
            }
        }
    }

    pub fn check_collision_with(&self, other: &Entity) -> bool {
        self.get_damage_rect().has_intersection(other.to_rect())
    }

    pub fn take_damage(&mut self, damage: f32) {
        self.health = (self.health - damage).max(0.0);
    }

    pub fn deal_damage_to(&mut self, target: &mut Entity, current_time: f32) -> bool {
        if current_time - target.last_damage_time < 0.5 {
            return false;
        }

        let distance = ((self.pos[0] - target.pos[0]).powi(2)
            + (self.pos[1] - target.pos[1]).powi(2))
        .sqrt() as i32;

        let damage = self.weapon.get_damage(distance);
        let st_ev = self.weapon.get_type();

        target.take_damage(damage);
        target.statusevect = st_ev;
        target.last_damage_time = current_time;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Behavior {
    Aggressive,
    Constant,
    Evasive,
    Passive,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ControllerState {
    Patrolling,
    Chasing,
    Fleeing,
    Idle,
}

fn calc_distance(target: &[f32; 2], current: &[f32; 2]) -> [f32; 2] {
    [target[0] - current[0], target[1] - current[1]]
}

pub trait Controller: Sized {
    fn new(move_speed: f32, jump_force: f32) -> Self;
    fn get_state(&self) -> ControllerState;
    fn set_state(&mut self, state: ControllerState);
    fn control_object(&mut self, entity: &mut Entity, target: &Entity, platforms: &[Platform]);
}

pub struct AggressiveController {
    move_speed: f32,
    jump_force: f32,
    state: ControllerState,
    detection_range: f32,
}

impl Controller for AggressiveController {
    fn new(move_speed: f32, jump_force: f32) -> Self {
        Self {
            move_speed,
            jump_force,
            state: ControllerState::Idle,
            detection_range: 300.0,
        }
    }

    fn get_state(&self) -> ControllerState {
        self.state
    }

    fn set_state(&mut self, state: ControllerState) {
        self.state = state;
    }

    fn control_object(&mut self, entity: &mut Entity, target: &Entity, _platforms: &[Platform]) {
        let distance = calc_distance(&target.pos, &entity.pos);
        let distance_magnitude = (distance[0].powi(2) + distance[1].powi(2)).sqrt();

        if distance_magnitude < self.detection_range {
            if distance[0] > 0.0 {
                entity.velocity[0] = self.move_speed;
            } else {
                entity.velocity[0] = -self.move_speed;
            }

            if distance[1] < -50.0 && entity.on_ground {
                entity.velocity[1] = -self.jump_force;
            }
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ConstantController {
    move_speed: f32,
    jump_force: f32,
    state: ControllerState,
    patrol_points: Vec<[f32; 2]>,
    current_point_index: usize,
    detection_range: f32,
}

impl ConstantController {
    pub fn with_patrol_points(
        move_speed: f32,
        jump_force: f32,
        patrol_points: Vec<[f32; 2]>,
    ) -> Self {
        Self {
            move_speed,
            jump_force,
            state: ControllerState::Patrolling,
            patrol_points,
            current_point_index: 0,
            detection_range: 200.0,
        }
    }
}

impl Controller for ConstantController {
    fn new(move_speed: f32, jump_force: f32) -> Self {
        Self::with_patrol_points(move_speed, jump_force, vec![])
    }

    fn get_state(&self) -> ControllerState {
        self.state
    }

    fn set_state(&mut self, state: ControllerState) {
        self.state = state;
    }

    fn control_object(&mut self, entity: &mut Entity, target: &Entity, _platforms: &[Platform]) {
        let distance_to_player = calc_distance(&target.pos, &entity.pos);
        let player_distance_magnitude =
            (distance_to_player[0].powi(2) + distance_to_player[1].powi(2)).sqrt();

        let current_target = if player_distance_magnitude < self.detection_range {
            target.pos
        } else if !self.patrol_points.is_empty() {
            self.patrol_points[self.current_point_index]
        } else {
            entity.pos
        };

        let distance = calc_distance(&current_target, &entity.pos);

        if distance[0] > 10.0 {
            entity.velocity[0] = self.move_speed;
        } else if distance[0] < -10.0 {
            entity.velocity[0] = -self.move_speed;
        }

        if !self.patrol_points.is_empty() {
            let dist_to_point = (distance[0].powi(2) + distance[1].powi(2)).sqrt();
            if dist_to_point < 10.0 {
                entity.velocity[0] = 0.0;
            }
        }
    }
}

impl ConstantController {
    pub fn update_patrol(&mut self, entity: &Entity) {
        if self.patrol_points.is_empty() {
            return;
        }

        let target = self.patrol_points[self.current_point_index];
        let distance = [target[0] - entity.pos[0], target[1] - entity.pos[1]];
        let dist_magnitude = (distance[0].powi(2) + distance[1].powi(2)).sqrt();

        if dist_magnitude < 10.0 {
            self.current_point_index = (self.current_point_index + 1) % self.patrol_points.len();
        }
    }
}

#[allow(dead_code)]
pub struct EvasiveController {
    move_speed: f32,
    jump_force: f32,
    state: ControllerState,
    flee_range: f32,
}

impl Controller for EvasiveController {
    fn new(move_speed: f32, jump_force: f32) -> Self {
        Self {
            move_speed,
            jump_force,
            state: ControllerState::Fleeing,
            flee_range: 200.0,
        }
    }

    fn get_state(&self) -> ControllerState {
        self.state
    }

    fn set_state(&mut self, state: ControllerState) {
        self.state = state;
    }

    fn control_object(&mut self, entity: &mut Entity, target: &Entity, _platforms: &[Platform]) {
        let distance = calc_distance(&target.pos, &entity.pos);
        let distance_magnitude = (distance[0].powi(2) + distance[1].powi(2)).sqrt();

        if distance_magnitude < self.flee_range {
            if distance[0] > 0.0 {
                entity.velocity[0] = -self.move_speed;
            } else {
                entity.velocity[0] = self.move_speed;
            }
        }
    }
}

#[allow(dead_code)]
pub struct PassiveController {
    move_speed: f32,
    jump_force: f32,
    state: ControllerState,
    attacked: bool,
}

impl Controller for PassiveController {
    fn new(move_speed: f32, jump_force: f32) -> Self {
        Self {
            move_speed,
            jump_force,
            state: ControllerState::Idle,
            attacked: false,
        }
    }

    fn get_state(&self) -> ControllerState {
        self.state
    }

    fn set_state(&mut self, state: ControllerState) {
        self.state = state;
    }

    fn control_object(&mut self, _entity: &mut Entity, _target: &Entity, _platforms: &[Platform]) {}
}

impl PassiveController {
    pub fn was_attacked(&self) -> bool {
        self.attacked
    }
}

#[derive(Debug, Clone)]
pub struct Monster<C: Controller> {
    pub entity: Entity,
    pub jump_force: f32,
    pub move_speed: f32,
    pub behavior: Behavior,
    pub controller: C,
    pub patrol_points: Vec<[f32; 2]>,
    pub patrol_index: usize,
}

impl<C: Controller> Monster<C> {
    pub fn new(x: f32, y: f32, width: i32, height: i32, behavior: Behavior, controller: C) -> Self {
        Self {
            entity: Entity::new(x, y, width, height),
            jump_force: JUMP_FORCE,
            move_speed: PLAYER_SPEED * 0.5,
            behavior,
            controller,
            patrol_points: Vec::new(),
            patrol_index: 0,
        }
    }

    pub fn with_patrol_points(&mut self, points: Vec<[f32; 2]>) {
        self.patrol_points = points;
    }

    pub fn update(&mut self, target: &Entity, platforms: &[Platform]) {
        match self.behavior {
            Behavior::Aggressive => {
                self.controller
                    .control_object(&mut self.entity, target, platforms);
            }
            Behavior::Constant => {
                if !self.patrol_points.is_empty() {
                    let target_point = self.patrol_points[self.patrol_index];
                    let distance = [
                        target_point[0] - self.entity.pos[0],
                        target_point[1] - self.entity.pos[1],
                    ];
                    let dist = distance[0];

                    if dist.abs() > 10.0 {
                        if distance[0] > 0.0 {
                            self.entity.velocity[0] = self.move_speed;
                        } else {
                            self.entity.velocity[0] = -self.move_speed;
                        }
                    } else {
                        self.patrol_index = (self.patrol_index + 1) % self.patrol_points.len();
                    }
                }
            }
            Behavior::Evasive => {
                self.controller
                    .control_object(&mut self.entity, target, platforms);
            }
            Behavior::Passive => {}
        }

        self.entity.check_platform_collision(platforms);
        self.entity.update(1.0 / 60.0);
    }

    pub fn take_damage(&mut self, damage: f32) {
        self.entity.health -= damage;
        if self.behavior == Behavior::Passive {
            self.behavior = Behavior::Aggressive;
        }
    }
}
