use std::{borrow::Cow, sync::LazyLock};

use anyhow::{Result, anyhow};
use bunny_plugin::bunny_3d::{
    DrawOptions,
    glam::{Quat, Vec3},
    mesh::{CapsuleBuilder, Mesh, SphereBuilder},
};
use mhfz_structs::{AttackEffectInfo, Entity, HitzoneInfo, Monster};

use crate::{
    address::Addresses,
    game_structs::{GameCapsule, GameSphere},
};

pub fn handle_skip_hitbox(hitzone: *const HitzoneInfo, attack: AttackEffectInfo) -> u16 {
    unsafe {
        let attack_raw = attack.inner();
        if attack_raw.wrapping_byte_add(0xc).read() == 0xff
            || attack_raw.wrapping_byte_add(0x92).read() == 0
        {
            return 0;
        }
        let attacker = attack.attacker_addr() as *const u8;
        if ((attacker.wrapping_byte_add(0xb5c) as *const u16).read() & (*hitzone).is_capsule) == 0 {
            return 0;
        }
        (*hitzone).hzv_index
    }
}

pub fn handle_skip_hurtbox(hitzone: *const HitzoneInfo, monster: Monster) -> u16 {
    unsafe {
        if ((monster.inner().wrapping_byte_add(0xb5c) as *const u16).read() & (*hitzone).is_capsule)
            == 0
        {
            0
        } else {
            (*hitzone).hzv_index
        }
    }
}

pub fn is_real_hurtbox(hitzone: *const HitzoneInfo, check: u8) -> bool {
    let flags = unsafe { (*hitzone).flags };
    (check != 0 || flags[2] & 0x12 == 0)
        && (flags[2] & 0x8 == 0 || (check != 0 && flags[3] & 1 == 0))
        && flags[1] & 0x4 == 0
        && (check != 0 || flags[0] & 0x4 == 0)
        && flags[1] & 0x12 == 0
}

pub fn to_component_hitbox(
    hitzone: *const HitzoneInfo,
    attack: AttackEffectInfo,
    addresses: &Addresses,
) -> Result<(Cow<'static, Mesh>, DrawOptions)> {
    unsafe {
        let transform_idx = (*hitzone).transform_idx as usize;
        let scale = attack.scale();
        let radius = (*hitzone).scale * scale;
        match transform_idx {
            0..=0x75 => Ok(addresses
                .transform_hitzone(attack.attacker_addr() as usize, hitzone)
                .to_component()),
            0x77 => {
                let end1 = (*hitzone).position1 * scale + attack.position_adjust1();
                let end2 = (*hitzone).position1 * scale + attack.position_adjust2();
                Ok(HitboxKind::Capsule { end1, end2, radius }.to_component())
            }
            0x78 => Ok(rotation(hitzone, attack, Some(scale), radius)),
            0x79 => Ok(rotation(hitzone, attack, None, radius)),
            0x7a => {
                let end1 = attack.position_adjust2();
                let end2 = attack.position_adjust3();
                Ok(HitboxKind::Capsule { end1, end2, radius }.to_component())
            }
            0x7b => {
                let end1 = attack.position_adjust1();
                let end2 = attack.position_adjust3();
                Ok(HitboxKind::Capsule { end1, end2, radius }.to_component())
            }
            0x7c => Ok(adjusted(hitzone, radius, attack.position_adjust2())),
            0x7e => {
                let end1 = attack.position_adjust1();
                let end2 = attack.position_adjust2();
                Ok(HitboxKind::Capsule { end1, end2, radius }.to_component())
            }
            0x7f => Ok(adjusted(hitzone, radius, attack.position_adjust1())),
            _ => Err(anyhow!("Invalid transform idx: {}", transform_idx)),
        }
    }
}

pub fn to_component_hurtbox(
    hitzone: *const HitzoneInfo,
    monster: Monster,
    addresses: &Addresses,
) -> Result<(Cow<'static, Mesh>, DrawOptions)> {
    unsafe {
        let transform_idx = (*hitzone).transform_idx as usize;
        match transform_idx {
            0..=0x75 => Ok(addresses
                .transform_hitzone(monster.inner().addr(), hitzone)
                .to_component()),
            0x77 | 0x79 | 0x7a | 0x7b | 0x7c | 0x7e | 0x7f => {
                // 0x78 seems to lead to a nonsensical result, and I couldn't find any monsters with a matching hitzone in testing
                let monster_pos = monster.pos();
                let radius = (*hitzone).scale;
                if (*hitzone).is_capsule == 0 {
                    let pos = (*hitzone).position1 + monster_pos;
                    Ok(HitboxKind::Sphere { pos, radius }.to_component())
                } else {
                    let end1 = (*hitzone).position1 + monster_pos;
                    let end2 = (*hitzone).position2 + monster_pos;
                    Ok(HitboxKind::Capsule { end1, end2, radius }.to_component())
                }
            }
            _ => Err(anyhow!("Invalid transform idx: {}", transform_idx)),
        }
    }
}

fn rotation(
    hitzone: *const HitzoneInfo,
    attack: AttackEffectInfo,
    scale: Option<f32>,
    radius: f32,
) -> (Cow<'static, Mesh>, DrawOptions) {
    unsafe {
        let scale = scale.unwrap_or(1.0);
        let pos_adjust = attack.position_adjust1();
        let radians_x =
            ((attack.rotation_x() as f64 * core::f64::consts::TAU) / u16::MAX as f64) as f32;
        let radians_y =
            ((attack.rotation_y() as f64 * core::f64::consts::TAU) / u16::MAX as f64) as f32;
        let pos1 = ((*hitzone).position1 * scale)
            .rotate_x(radians_x)
            .rotate_y(radians_y)
            + pos_adjust;
        if (*hitzone).is_capsule == 0 {
            HitboxKind::Sphere { pos: pos1, radius }.to_component()
        } else {
            let pos2 = ((*hitzone).position2 * scale)
                .rotate_x(radians_x)
                .rotate_y(radians_y)
                + pos_adjust;
            HitboxKind::Capsule {
                end1: pos1,
                end2: pos2,
                radius,
            }
            .to_component()
        }
    }
}

fn adjusted(
    hitzone: *const HitzoneInfo,
    radius: f32,
    adjust: Vec3,
) -> (Cow<'static, Mesh>, DrawOptions) {
    unsafe {
        if (*hitzone).is_capsule == 0 {
            let pos = (*hitzone).position1 + adjust;
            HitboxKind::Sphere { pos, radius }.to_component()
        } else {
            let end1 = (*hitzone).position1 + adjust;
            let end2 = (*hitzone).position2 + adjust;
            HitboxKind::Capsule { end1, end2, radius }.to_component()
        }
    }
}

pub static BASE_SPHERE: LazyLock<Mesh> = LazyLock::new(|| SphereBuilder::default().into());

fn sphere(pos: Vec3, radius: f32) -> (&'static Mesh, DrawOptions) {
    (
        &BASE_SPHERE,
        DrawOptions::new()
            .with_translation(pos)
            .with_scale(Vec3::splat(radius)),
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HitboxKind {
    Sphere { pos: Vec3, radius: f32 },
    Capsule { end1: Vec3, end2: Vec3, radius: f32 },
}

impl HitboxKind {
    pub fn to_component(self) -> (Cow<'static, Mesh>, DrawOptions) {
        match self {
            HitboxKind::Sphere { pos, radius } => {
                let (mesh, options) = sphere(pos, radius);
                (Cow::Borrowed(mesh), options)
            }
            HitboxKind::Capsule { end1, end2, radius } => {
                if end1 == end2 {
                    let (mesh, options) = sphere(end1, radius);
                    (Cow::Borrowed(mesh), options)
                } else {
                    let height = end1.distance(end2);
                    let pos = end1.midpoint(end2);
                    let mesh = CapsuleBuilder::new(radius, height);
                    let dir = (end1 - end2).normalize();
                    let rot = Quat::from_rotation_arc(Vec3::Y, dir);
                    (
                        Cow::Owned(mesh.into()),
                        DrawOptions::new().with_rotation(rot).with_translation(pos),
                    )
                }
            }
        }
    }
}

impl From<GameCapsule> for HitboxKind {
    fn from(value: GameCapsule) -> Self {
        if value.end1 == value.end2 {
            Self::Sphere {
                pos: value.end1,
                radius: value.radius,
            }
        } else {
            Self::Capsule {
                end1: value.end1,
                end2: value.end2,
                radius: value.radius,
            }
        }
    }
}

impl From<GameSphere> for HitboxKind {
    fn from(value: GameSphere) -> Self {
        Self::Sphere {
            pos: value.pos,
            radius: value.radius,
        }
    }
}
