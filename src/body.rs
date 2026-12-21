
#[derive(Clone, PartialEq, Copy, Debug)]
pub struct Body {
    pub x: f64,
    pub y: f64,
    pub vel_x: f64,
    pub vel_y: f64,
    pub size: i16,
    pub bounciness: f64,
    pub max_velocity: f64,
    pub mass: f64,
    pub color: [u8; 4],
    pub tick: i16,
    pub health: i16,
}