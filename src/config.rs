use std::path::Path;

use anyhow::Result;
use bunny_plugin::bunny_ui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    pub draw_on_top: bool,
    pub monster_hitboxes: bool,
    pub monster_hitbox_color: Color32,
    pub player_hitboxes: bool,
    pub other_player_hitboxes: bool,
    pub player_hitbox_color: Color32,
    pub monster_hurtboxes: bool,
    pub monster_hurtbox_numbers: bool,
    pub monster_hurtbox_parts: [bool; 8],
    pub monster_hurtbox_colors: [Color32; 8],
    pub monster_hurtbox_category: HurtboxCategory,
    pub player_hurtboxes: bool,
    pub other_player_hurtboxes: bool,
    pub player_hurtbox_color: Color32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            draw_on_top: false,
            monster_hitboxes: true,
            monster_hitbox_color: Color32::YELLOW,
            player_hitboxes: true,
            other_player_hitboxes: true,
            player_hitbox_color: Color32::RED,
            monster_hurtboxes: false,
            monster_hurtbox_numbers: false,
            monster_hurtbox_parts: [true; 8],
            monster_hurtbox_colors: [
                Color32::CYAN,
                Color32::ORANGE,
                Color32::LIGHT_GREEN,
                Color32::BLUE,
                Color32::PURPLE,
                Color32::WHITE,
                Color32::LIGHT_RED,
                Color32::from_rgb(226, 160, 255),
            ],
            monster_hurtbox_category: HurtboxCategory::Part,
            player_hurtboxes: false,
            other_player_hurtboxes: true,
            player_hurtbox_color: Color32::GREEN,
        }
    }
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let bytes = std::fs::read(path)?;
        let config = toml::from_slice(&bytes)?;
        Ok(config)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let contents = toml::to_string(self)?;
        std::fs::write(path, contents)?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum HurtboxCategory {
    Part,
    Hzv,
}
