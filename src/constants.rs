use tcod::colors::Color;
use tcod::map::FovAlgorithm;

pub const SCREEN_WIDTH: i32 = 80;
pub const SCREEN_HEIGHT: i32 = 50;
pub const FPS: i32 = 20;

pub const MAP_WIDTH: i32 = 80;
pub const MAP_HEIGHT: i32 = 43;
pub const COLOR_DARK_WALL: Color = Color {
    r: 20,
    g: 10,
    b: 28,
};
pub const COLOR_LIGHT_WALL: Color = Color {
    r: 45,
    g: 24,
    b: 61,
};
pub const COLOR_DARK_GROUND: Color = Color {
    r: 42,
    g: 30,
    b: 51,
};
pub const COLOR_LIGHT_GROUND: Color = Color {
    r: 94,
    g: 68,
    b: 115,
};

pub const ROOM_MAX_SIZE: i32 = 10;
pub const ROOM_MIN_SIZE: i32 = 6;
pub const MAX_ROOMS: i32 = 30;

pub const CHARACTER_SCREEN_WIDTH: i32 = 30;
pub const LEVEL_SCREEN_WIDTH: i32 = 40;
pub const LEVEL_UP_BASE: i32 = 50;
pub const LEVEL_UP_FACTOR: i32 = 70;

pub const HEAL_AMOUNT: i32 = 40;
pub const LIGHTNING_DAMAGE: i32 = 40;
pub const LIGHTNING_RANGE: i32 = 5;
pub const CONFUSE_RANGE: i32 = 8;
pub const CONFUSE_TURNS: i32 = 10;
pub const FIREBALL_RADIUS: i32 = 3;
pub const FIREBALL_DAMAGE: i32 = 25;
pub const PLAYER: usize = 0;

pub const FOV_ALGORITHM: FovAlgorithm = FovAlgorithm::Basic;
pub const FOV_LIGHT_WALLS: bool = true;
pub const TORCH_RADIUS: i32 = 10;

pub const INVENTORY_WIDTH: i32 = 50;
pub const PANEL_HEIGHT: i32 = 7;
pub const PANEL_Y: i32 = SCREEN_HEIGHT - PANEL_HEIGHT;
pub const XP_BAR_WIDTH: i32 = 20;
pub const HP_BAR_WIDTH: i32 = 20;
pub const MSG_X: i32 = HP_BAR_WIDTH + 2;
pub const MSG_WIDTH: i32 = SCREEN_WIDTH - HP_BAR_WIDTH - 2;
pub const MSG_HEIGHT: usize = PANEL_HEIGHT as usize - 1;
