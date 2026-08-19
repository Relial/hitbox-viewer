use std::arch::asm;

use bunny_plugin::{GameMode, MhfoInfo};
use mhfz_structs::{Entity, HitzoneInfo, Monster, Player};

use crate::{
    game_structs::{GameCapsule, GameSphere},
    hitzone::HitboxKind,
};

#[derive(Clone, Copy, Debug)]
pub struct Addresses {
    get_player_capsule: usize,
    transform_hitbox: usize,
    get_hzv_info: usize,
}

impl Addresses {
    pub fn new(mhfo_info: MhfoInfo) -> Self {
        let dll = mhfo_info.address;
        match mhfo_info.game_mode {
            GameMode::LowGrade => Self {
                get_player_capsule: dll + 0xa644d0,
                transform_hitbox: dll + 0xa76030,
                get_hzv_info: dll + 0x82c1d0,
            },
            GameMode::HighGrade => Self {
                get_player_capsule: dll + 0xa82260,
                transform_hitbox: dll + 0xa93dd0,
                get_hzv_info: dll + 0x846ca0,
            },
        }
    }

    pub fn player_capsule(&self, player: Player) -> GameCapsule {
        let mut capsule = GameCapsule::default();
        unsafe {
            asm!(
                "push {player}",
                "call {get_capsule}",
                "add esp, 0x4",
                player = in(reg) player.inner(),
                in("edi") &raw mut capsule,
                get_capsule = in(reg) self.get_player_capsule,
                clobber_abi("C"),
            );
        }
        capsule
    }

    pub fn transform_hitzone(
        &self,
        entity_addr: usize,
        hitzone_info: *const HitzoneInfo,
    ) -> HitboxKind {
        let mut capsule = GameCapsule::default();
        let mut sphere = GameSphere::default();
        unsafe {
            asm!(
                "push {capsule}",
                "push {entity}",
                "call {transform_hitbox}",
                "add esp, 0x8",
                capsule = in(reg) &raw mut capsule,
                entity = in(reg) entity_addr,
                transform_hitbox = in(reg) self.transform_hitbox,
                in("ecx") &raw mut sphere,
                in("edx") hitzone_info,
                clobber_abi("C"),
            );
            if (*hitzone_info).is_capsule == 0 {
                sphere.into()
            } else {
                capsule.into()
            }
        }
    }

    pub fn get_hitzones(
        &self,
        monster: Monster,
    ) -> Option<impl Iterator<Item = *const HitzoneInfo>> {
        unsafe {
            let info_addr: u32;
            asm!(
                "push 0x0",
                "call {get_info}",
                "add esp, 0x4",
                in("eax") monster.inner(),
                get_info = in(reg) self.get_hzv_info,
                lateout("eax") info_addr,
                out("ecx") _,
                out("edx") _,
            );
            let ptr = info_addr as *const HitzoneInfo;
            if ptr.is_null() {
                return None;
            }
            Some((0..).map_while(move |i| {
                let ptr = ptr.wrapping_byte_add(0x28 * i);
                let check = (ptr as *const u16).read();
                (check != 0xffff).then_some(ptr)
            }))
        }
    }
}
