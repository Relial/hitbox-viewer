use std::path::PathBuf;

use bunny_components::{Text, TextShadow};
use bunny_plugin::{
    GameMode, PluginContext,
    bunny_3d::glam::Vec3,
    bunny_ui::{
        Color32, align::Align2, containers::frame::Frame, paint::text::fonts::FontId, ui::BunnyUi,
    },
};
use mhfz_structs::MhfzStructs;
use tracing::error;

use crate::{address::Addresses, config::Config};

pub struct State {
    pub addresses: Addresses,
    pub config: Config,
    config_path: PathBuf,
    pub structs: MhfzStructs,
    pub hurtbox_numbers: Vec<(Vec3, Color32)>,
}

impl State {
    pub fn new(context: &PluginContext, addresses: Addresses) -> Self {
        let config_path = context
            .config_dir()
            .join(format!("{}.toml", env!("CARGO_PKG_NAME")));
        let config = Config::load(&config_path).unwrap_or_default();
        let info = context.mhfo_info();
        let structs = MhfzStructs::new(info.address, info.game_mode == GameMode::HighGrade);
        Self {
            addresses,
            config_path,
            config,
            structs,
            hurtbox_numbers: Vec::new(),
        }
    }
}

impl<'a> State {
    pub fn menu(&'a mut self, ui: &mut BunnyUi<'a>) {
        let config = &mut self.config;
        ui.checkbox(&mut config.draw_on_top, "Draw on top of the game world");
        Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Player hitboxes");
            ui.checkbox(&mut config.player_hitboxes, "Enabled");
            ui.checkbox(&mut config.other_player_hitboxes, "Other players");
            ui.horizontal(|ui| {
                ui.label("Color:");
                ui.color_edit_button(&mut config.player_hitbox_color);
            });
        });
        Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Monster hitboxes");
            ui.checkbox(&mut config.monster_hitboxes, "Enabled");
            ui.horizontal(|ui| {
                ui.label("Color:");
                ui.color_edit_button(&mut config.monster_hitbox_color);
            });
        });
        ui.separator();
        Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Player hurtboxes");
            ui.checkbox(&mut config.player_hurtboxes, "Enabled");
            ui.checkbox(&mut config.other_player_hurtboxes, "Other players");
            ui.horizontal(|ui| {
                ui.label("Color:");
                ui.color_edit_button(&mut config.player_hurtbox_color);
            });
        });
        Frame::group(ui.style()).show(ui, |ui| {
            ui.label("Monster hurtboxes");
            ui.checkbox(&mut config.monster_hurtboxes, "Enabled");
            ui.checkbox(&mut config.monster_hurtbox_numbers, "Show hurtbox numbers")
                .on_hover_text_at_pointer(ui, "This is the internal iteration order of hurtboxes. In general when a hitbox overlaps multiple hurtboxes the lower numbered hurtbox gets hit");
            ui.indent(|ui| {
                ui.horizontal(|ui| {
                    ui.label("Separate colors: ");
                    ui.radio_value(
                        &mut config.monster_hurtbox_category,
                        crate::config::HurtboxCategory::Part,
                        "By part",
                    );
                    ui.radio_value(
                        &mut config.monster_hurtbox_category,
                        crate::config::HurtboxCategory::Hzv,
                        "By hitzone",
                    );
                });
                if ui.button("All").clicked() {
                    let enabled_count = config.monster_hurtbox_parts.iter().filter(|b| **b).count();
                    let total_count = config.monster_hurtbox_parts.len();
                    if enabled_count < total_count {
                        config
                            .monster_hurtbox_parts
                            .iter_mut()
                            .for_each(|b| *b = true);
                    } else {
                        config
                            .monster_hurtbox_parts
                            .iter_mut()
                            .for_each(|b| *b = false);
                    }
                }
                for (part_index, (part_enabled, part_color)) in config
                    .monster_hurtbox_parts
                    .iter_mut()
                    .zip(config.monster_hurtbox_colors.iter_mut())
                    .enumerate()
                {
                    ui.horizontal(|ui| {
                        ui.checkbox(part_enabled, format!("Part {}:", part_index));
                        ui.color_edit_button(part_color);
                    });
                }
            });
        });
    }

    pub fn ui(&'a mut self, ui: &mut BunnyUi<'a>) {
        let camera = ui.camera();
        for (i, (position, color)) in self.hurtbox_numbers.drain(..).enumerate().rev() {
            if let Some((screen_position, _)) = camera.world_to_screen(position) {
                let text = Text::new(i.to_string(), FontId::proportional(32.0))
                    .color(color)
                    .shadow(TextShadow::default())
                    .pos([screen_position.x, screen_position.y])
                    .pivot(Align2::CENTER_CENTER);
                text.paint(ui.painter(), ui.max_rect());
            }
        }
    }

    pub fn save_config(&self) {
        if let Err(e) = self.config.save(&self.config_path) {
            error!("Config save error: {e}");
        }
    }
}
