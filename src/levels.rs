use crate::{Behavior, ConstantController, Monster, Platform};

pub struct Level {
    pub id: i32,
    pub platforms: Vec<Platform>,
    pub player_start: [f32; 2],
    pub bounds: LevelBounds,
    pub monsters: Vec<Monster<ConstantController>>,
}

#[derive(Debug, Clone, Copy)]
pub struct LevelBounds {
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
}

impl LevelBounds {
    pub fn new(left: i32, right: i32, top: i32, bottom: i32) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }
}

impl Level {
    pub fn new(id: i32, screen_width: i32, screen_height: i32) -> Self {
        let bounds = LevelBounds::new(0, screen_width, 0, screen_height);
        Self {
            id,
            platforms: Vec::new(),
            player_start: [100.0, 400.0],
            bounds,
            monsters: Vec::new(),
        }
    }

    pub fn with_platforms(mut self, platforms: Vec<Platform>) -> Self {
        self.platforms = platforms;
        self
    }

    pub fn with_player_start(mut self, start: [f32; 2]) -> Self {
        self.player_start = start;
        self
    }

    pub fn with_monsters(mut self, monsters: Vec<Monster<ConstantController>>) -> Self {
        self.monsters = monsters;
        self
    }

    pub fn update_monsters(&mut self, target: &crate::Entity, platforms: &[Platform]) {
        for monster in &mut self.monsters {
            monster.update(target, platforms);
        }
    }
}

pub struct LevelManager {
    pub levels: Vec<Level>,
    pub current_level_index: usize,
    pub screen_width: i32,
    pub screen_height: i32,
}

impl LevelManager {
    pub fn new(screen_width: i32, screen_height: i32) -> Self {
        let levels = vec![
            Self::create_level_1(screen_width, screen_height),
            Self::create_level_2(screen_width, screen_height),
            Self::create_level_3(screen_width, screen_height),
        ];
        Self {
            levels,
            current_level_index: 0,
            screen_width,
            screen_height,
        }
    }

    pub fn current_level(&mut self) -> usize {
        self.current_level_index
    }

    pub fn current_level_mut(&mut self) -> &mut Level {
        &mut self.levels[self.current_level_index]
    }

    pub fn check_level_transition(&mut self, player: &mut crate::Entity) -> bool {
        let level = &self.levels[self.current_level_index];
        let mut transitioned = false;
        let transition_direction: i32; // -1 = went left, 1 = went right

        if player.pos[0] < level.bounds.left as f32 - 32.0 {
            if self.current_level_index > 0 {
                self.current_level_index -= 1;
                transition_direction = -1;
                transitioned = true;
            } else {
                player.pos[0] = level.bounds.left as f32;
                transition_direction = 0;
            }
        } else if player.pos[0] > level.bounds.right as f32 {
            if self.current_level_index < self.levels.len() - 1 {
                self.current_level_index += 1;
                transition_direction = 1;
                transitioned = true;
            } else {
                player.pos[0] = level.bounds.right as f32 - 32.0;
                transition_direction = 0;
            }
        } else {
            transition_direction = 0;
        }

        if transitioned {
            let new_level = &self.levels[self.current_level_index];
            if transition_direction == 1 {
                player.pos[0] = new_level.bounds.left as f32 + 50.0;
            } else if transition_direction == -1 {
                player.pos[0] = new_level.bounds.right as f32 - 50.0;
            }
            player.velocity[0] = 0.0;
        }

        if player.pos[1] > level.bounds.bottom as f32 + 100.0
            || player.pos[1] < level.bounds.top as f32 - 100.0
        {
            self.respawn_player(player);
            return true;
        }

        transitioned
    }

    pub fn respawn_player(&mut self, player: &mut crate::Entity) {
        let level = self.current_level();
        player.pos = self.levels[level].player_start;
        player.velocity = [0.0, 0.0];
        player.health = 100.0;
    }

    fn create_level_1(screen_width: i32, screen_height: i32) -> Level {
        let mut level = Level::new(1, screen_width, screen_height);
        level.platforms = vec![
            Platform::new(0, screen_height - 40, screen_width, 40),
            Platform::new(200, 450, 150, 20),
            Platform::new(450, 380, 150, 20),
            Platform::new(100, 300, 120, 20),
            Platform::new(350, 200, 150, 20),
            Platform::new(600, 280, 120, 20),
        ];

        let mut monster = Monster::new(
            500.0,
            400.0,
            32,
            32,
            Behavior::Constant,
            ConstantController::with_patrol_points(
                200.0,
                300.0,
                vec![[300.0, 400.0], [600.0, 400.0]],
            ),
        );
        monster.with_patrol_points(vec![[100.0, 400.0], [700.0, 400.0]]);
        level.monsters = vec![monster];
        level
    }

    fn create_level_2(screen_width: i32, screen_height: i32) -> Level {
        let mut level = Level::new(2, screen_width, screen_height);
        level.player_start = [50.0, 500.0];
        level.platforms = vec![
            Platform::new(0, screen_height - 40, 200, 40),
            Platform::new(300, screen_height - 40, 200, 40),
            Platform::new(600, screen_height - 40, 200, 40),
            Platform::new(100, 400, 100, 20),
            Platform::new(350, 350, 100, 20),
            Platform::new(600, 300, 100, 20),
            Platform::new(200, 200, 150, 20),
            Platform::new(500, 150, 150, 20),
        ];

        let mut monster1 = Monster::new(
            300.0,
            300.0,
            32,
            32,
            Behavior::Constant,
            ConstantController::with_patrol_points(
                200.0,
                300.0,
                vec![[200.0, 300.0], [400.0, 300.0]],
            ),
        );
        monster1.with_patrol_points(vec![[200.0, 300.0], [400.0, 300.0]]);

        let monster2 = Monster::new(
            600.0,
            200.0,
            32,
            32,
            Behavior::Aggressive,
            ConstantController::with_patrol_points(250.0, 350.0, vec![]),
        );

        level.monsters = vec![monster1, monster2];
        level
    }

    fn create_level_3(screen_width: i32, screen_height: i32) -> Level {
        let mut level = Level::new(3, screen_width, screen_height);
        level.player_start = [50.0, 500.0];
        level.platforms = vec![
            Platform::new(0, screen_height - 40, 150, 40),
            Platform::new(200, screen_height - 100, 100, 20),
            Platform::new(400, screen_height - 160, 100, 20),
            Platform::new(600, screen_height - 220, 100, 20),
            Platform::new(750, screen_height - 40, 50, 40),
            Platform::new(300, 300, 200, 20),
            Platform::new(100, 200, 100, 20),
            Platform::new(500, 100, 100, 20),
        ];

        let mut monster1 = Monster::new(
            300.0,
            250.0,
            32,
            32,
            Behavior::Constant,
            ConstantController::with_patrol_points(
                200.0,
                300.0,
                vec![[200.0, 250.0], [500.0, 250.0]],
            ),
        );
        monster1.with_patrol_points(vec![[200.0, 250.0], [500.0, 250.0]]);

        let monster2 = Monster::new(
            100.0,
            150.0,
            32,
            32,
            Behavior::Evasive,
            ConstantController::with_patrol_points(200.0, 300.0, vec![]),
        );

        let monster3 = Monster::new(
            500.0,
            50.0,
            32,
            32,
            Behavior::Aggressive,
            ConstantController::with_patrol_points(300.0, 400.0, vec![]),
        );

        level.monsters = vec![monster1, monster2, monster3];
        level
    }
}
