


use crate::prey_bacteria::Prey_Bacteria;
use crate::pred_bacteria::Pred_Bacteria;
#[derive(Clone, PartialEq, Copy, Debug)]
pub enum Species {
    Prey_Bacteria(Prey_Bacteria),
    Pred_Bacteria(Pred_Bacteria)
    // Easy to add later: Plant(Plant), Predator(Predator), etc.
}
