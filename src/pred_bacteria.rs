use crate::body::Body;
use crate::Life;
#[derive(Clone, PartialEq, Copy, Debug)]
pub struct Pred_Bacteria {
    pub food: i16,
    pub reproduce: bool,
}

impl Pred_Bacteria {
    pub fn update(&mut self, body: &mut Body, dt: f64) {}
}
