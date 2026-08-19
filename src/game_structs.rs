use bunny_plugin::bunny_3d::glam::Vec3;

#[derive(Clone, Copy, Default, Debug)]
#[repr(C)]
pub struct GameSphere {
    pub pos: Vec3,
    pub radius: f32,
}

#[derive(Clone, Copy, Default, Debug)]
#[repr(C)]
pub struct GameCapsule {
    pub end1: Vec3,
    pub end2: Vec3,
    pub radius: f32,
}
