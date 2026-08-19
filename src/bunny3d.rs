use bunny_plugin::{bunny_3d::Bunny3d, bunny_ui::Color32};
use mhfz_structs::{Entity, PlayerState};
use tracing::error;

use crate::{
    hitzone::{
        HitboxKind, handle_skip_hitbox, handle_skip_hurtbox, is_real_hurtbox, to_component_hitbox,
        to_component_hurtbox,
    },
    plugin::STATE,
};

pub unsafe extern "C" fn bunny3d(bunny3d: &mut Bunny3d) {
    let state = unsafe { STATE.get_unchecked_mut() };
    let config = &state.config;
    let Some(player_info) = state.structs.player_info() else {
        return;
    };
    if !player_info
        .state()
        .is_some_and(|state| state == PlayerState::Quest)
    {
        return;
    }

    let draw_on_top = config.draw_on_top;
    if (config.player_hitboxes || config.monster_hitboxes)
        && let Some(attack_info) = state.structs.attack_info()
    {
        for attack in attack_info.into_iter().filter(|a| {
            a.active() && a.hitbox_active() && a.valid_hitbox() && a.area() == player_info.area()
        }) {
            let Some(hzv) = attack.hitzone_info() else {
                continue;
            };
            let attacker = attack.attacker_addr() as usize;
            let color = if state.structs.is_address_part_of_player_structs(attacker)
                || state.structs.is_address_part_of_halk_structs(attacker)
            {
                if !config.player_hitboxes {
                    continue;
                }
                if !config.other_player_hitboxes
                    && attacker
                        != state
                            .structs
                            .own_player_from_info(player_info)
                            .inner()
                            .addr()
                {
                    continue;
                }
                config.player_hitbox_color
            } else if config.monster_hitboxes {
                config.monster_hitbox_color
            } else {
                continue;
            };

            let mut skip = 0;
            for hzv in hzv {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                unsafe {
                    if (*hzv).transform_idx == 0x7d {
                        skip = handle_skip_hitbox(hzv, attack);
                        continue;
                    }
                    match to_component_hitbox(hzv, attack, &state.addresses) {
                        Ok((mesh, mut options)) => {
                            options = options.color(color).draw_on_top(draw_on_top);
                            bunny3d.draw(&mesh, &options);
                        }
                        Err(e) => error!("Hitzone to 3D component conversion error: {e:#}"),
                    }
                }
            }
        }
    }

    if config.player_hurtboxes {
        let color = config.player_hurtbox_color;
        if config.other_player_hurtboxes {
            for player in state
                .structs
                .players()
                .take(4)
                .filter(|p| p.exists() && p.area() == player_info.area())
            {
                let hitbox: HitboxKind = state.addresses.player_capsule(player).into();
                let (mesh, mut options) = hitbox.to_component();
                options = options.color(color).draw_on_top(draw_on_top);
                bunny3d.draw(&mesh, &options);
            }
        } else {
            let player = state.structs.own_player_from_info(player_info);
            let hitbox: HitboxKind = state.addresses.player_capsule(player).into();
            let (mesh, mut options) = hitbox.to_component();
            options = options.color(color).draw_on_top(draw_on_top);
            bunny3d.draw(&mesh, &options);
        }
    }

    if config.monster_hurtboxes
        && let Some(m) = state.structs.monsters()
    {
        for monster in m.filter(|m| m.exists() && m.area() == player_info.area()) {
            let Some(hzvs) = state.addresses.get_hitzones(monster) else {
                continue;
            };
            let check = unsafe { monster.inner().wrapping_byte_add(0xcb0).read() };
            let mut skip = 0;
            for hzv in hzvs {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                let transform = unsafe { (*hzv).transform_idx };
                if transform == 0x7d {
                    skip = handle_skip_hurtbox(hzv, monster);
                    continue;
                }
                if !is_real_hurtbox(hzv, check) {
                    continue;
                }
                let part_index = unsafe { (*hzv).part_index } as usize;
                let enabled = config
                    .monster_hurtbox_parts
                    .get(part_index)
                    .copied()
                    .unwrap_or(true);
                if !enabled {
                    continue;
                }
                let color = match config.monster_hurtbox_category {
                    crate::config::HurtboxCategory::Part => config
                        .monster_hurtbox_colors
                        .get(part_index)
                        .copied()
                        .unwrap_or(Color32::PLACEHOLDER),
                    crate::config::HurtboxCategory::Hzv => {
                        let colors_len = config.monster_hurtbox_colors.len();
                        let hzv_idx = unsafe { (*hzv).hzv_index } as usize;
                        config.monster_hurtbox_colors[hzv_idx % colors_len]
                    }
                };

                match to_component_hurtbox(hzv, monster, &state.addresses) {
                    Ok((mesh, mut options)) => {
                        options = options.color(color).draw_on_top(draw_on_top);
                        if config.monster_hurtbox_numbers {
                            state
                                .hurtbox_numbers
                                .push((options.transform.translation, color));
                        }
                        bunny3d.draw(&mesh, &options);
                    }
                    Err(e) => error!("Hitzone to 3D component conversion error: {e:#}"),
                }
            }
        }
    }
}
