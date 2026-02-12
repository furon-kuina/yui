use crate::state::AgentState;
use rand::RngExt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PhysicsMode {
    Gravity,
    Float,
}

impl PhysicsMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "float" => Self::Float,
            _ => Self::Gravity,
        }
    }
}

pub struct WalkState {
    pub x: f32,
    pub y: f32,
    pub direction: Direction,
    pub paused: bool,
    speed: f32,
    physics: PhysicsMode,
    screen_width: f32,
    screen_height: f32,
    char_size: f32,
    // Timer for random direction changes
    direction_timer: f32,
    direction_interval: f32,
    // Timer for random pauses
    pause_timer: f32,
    pause_chance: f32,
    // Float mode velocity
    vy: f32,
}

impl WalkState {
    pub fn new(
        screen_width: f32,
        screen_height: f32,
        char_size: f32,
        speed: f32,
        physics: PhysicsMode,
        pause_chance: f32,
    ) -> Self {
        let floor_y = match physics {
            PhysicsMode::Gravity => screen_height - char_size - 48.0, // 48px above bottom for taskbar
            PhysicsMode::Float => screen_height / 2.0,
        };

        Self {
            x: screen_width / 2.0,
            y: floor_y,
            direction: Direction::Right,
            paused: false,
            speed,
            physics,
            screen_width,
            screen_height,
            char_size,
            direction_timer: 0.0,
            direction_interval: 3.0,
            pause_timer: 0.0,
            pause_chance,
            vy: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, agent_state: AgentState) {
        if !agent_state.should_walk() {
            self.paused = true;
            return;
        }

        self.paused = false;

        // Random direction changes
        self.direction_timer += dt;
        if self.direction_timer >= self.direction_interval {
            self.direction_timer = 0.0;
            self.randomize_direction();
        }

        // Random pauses
        self.pause_timer += dt;
        if self.pause_timer >= 2.0 {
            self.pause_timer = 0.0;
            let mut rng = rand::rng();
            if rng.random::<f32>() < self.pause_chance {
                self.paused = true;
                return;
            }
            self.paused = false;
        }

        // Movement
        let dx = match self.direction {
            Direction::Right => self.speed * dt,
            Direction::Left => -self.speed * dt,
        };

        self.x += dx;

        match self.physics {
            PhysicsMode::Gravity => {
                let floor = self.screen_height - self.char_size - 48.0;
                self.y = floor;
            }
            PhysicsMode::Float => {
                // Gentle sinusoidal vertical movement
                self.vy = (self.direction_timer * 0.5).sin() * 20.0;
                self.y += self.vy * dt;
                // Clamp to screen
                self.y = self.y.clamp(0.0, self.screen_height - self.char_size - 48.0);
            }
        }

        // Bounce off screen edges
        if self.x < 0.0 {
            self.x = 0.0;
            self.direction = Direction::Right;
        } else if self.x > self.screen_width - self.char_size {
            self.x = self.screen_width - self.char_size;
            self.direction = Direction::Left;
        }
    }

    fn randomize_direction(&mut self) {
        let mut rng = rand::rng();
        self.direction = if rng.random::<bool>() {
            Direction::Right
        } else {
            Direction::Left
        };
        self.direction_interval = rng.random_range(2.0..6.0);
    }
}
