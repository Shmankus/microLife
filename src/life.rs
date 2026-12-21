use crate::body::Body;
use crate::pred_bacteria::Pred_Bacteria;
use crate::prey_bacteria::Prey_Bacteria;
use crate::species::Species;
#[derive(Clone, PartialEq, Copy)]
pub struct Life {
    // Shared physics & rendering fields
    pub body: Body,

    // Specific "subclass" data
    pub species: Species,
}
impl Life {
    /// Center point of the particle's box (`x`/`y` are the top-left corner).
    pub fn center(&self) -> (f64, f64) {
        let half = self.body.size as f64 / 2.0;
        (self.body.x + half, self.body.y + half)
    }

    /// Move the particle one step and bounce it off the walls.
    pub fn update(&mut self, dt: f64, gravity: f64, window_width: u64, window_height: u64) {
        match &mut self.species {
            Species::Prey_Bacteria(b) => {
                b.update(&mut self.body, dt);
            }
            Species::Pred_Bacteria(p) => {
                p.update(&mut self.body, dt);
            }
        }

        self.body.vel_y += gravity * dt;
        self.body.x += self.body.vel_x * dt;
        self.body.y += self.body.vel_y * dt;

        //*****************
        //* WALL COLLISIONS
        //******************
        // Left Wall
        if self.body.x < 0.0 {
            self.body.x = 0.0;
            if self.body.vel_x < 0.0 {
                self.body.vel_x = -(self.body.vel_x * self.body.bounciness);
            }
        }
        // Right Wall
        if self.body.x + self.body.size as f64 > window_width as f64 {
            self.body.x = window_width as f64 - self.body.size as f64;
            if self.body.vel_x > 0.0 {
                self.body.vel_x = -(self.body.vel_x * self.body.bounciness);
            }
        }
        // Top Wall
        if self.body.y < 0.0 {
            self.body.y = 0.0;
            if self.body.vel_y < 0.0 {
                self.body.vel_y = -(self.body.vel_y * self.body.bounciness);
            }
        }
        // Bottom Wall
        if self.body.y + self.body.size as f64 > window_height as f64 {
            self.body.y = window_height as f64 - self.body.size as f64;
            if self.body.vel_y > 0.0 {
                self.body.vel_y = -(self.body.vel_y * self.body.bounciness);
            }
        }
    }
}

/// How far two boxes overlap on each axis, or None if they aren't touching.
/// Measured from the centers, so for a small box inside a big one this is the
/// distance to the big box's nearest edge (how far it must move to get out).
fn overlap(a: &mut Life, b: &Life) -> Option<(f64, f64)> {
    let (a_cx, a_cy) = a.center();
    let (b_cx, b_cy) = b.center();
    let reach = (a.body.size as f64 + b.body.size as f64) / 2.0; // half-size of a + half-size of b
    let ox = reach - (a_cx - b_cx).abs();
    let oy = reach - (a_cy - b_cy).abs();
    if ox > 0.0 && oy > 0.0 {
        Some((ox, oy))
    } else {
        None
    }
}

/// 1D collision with restitution `e`.
fn bounce(va: f64, vb: f64, ma: f64, mb: f64, e: f64) -> (f64, f64) {
    let total = ma + mb;
    let p = ma * va + mb * vb; // total momentum
    (
        (p + mb * e * (vb - va)) / total,
        (p + ma * e * (va - vb)) / total,
    )
}

/// Resolve a collision between two Lifes, if they overlap.
pub fn collide(a: &mut Life, b: &mut Life) {
    let Some((ox, oy)) = overlap(a, b) else {
        return;
    };

    match (&mut a.species, &mut b.species) {
        (Species::Pred_Bacteria(pred), Species::Prey_Bacteria(_)) => {
            b.body.health = b.body.health.saturating_sub(1);
            pred.food += 1;

            if pred.food >= 50 {
                pred.reproduce = true;
                pred.food = 1;
            }
            return;
        }
        (Species::Prey_Bacteria(_), Species::Pred_Bacteria(pred)) => {
            a.body.health = a.body.health.saturating_sub(1);
            pred.food += 1;

            if pred.food >= 50 {
                pred.reproduce = true;
                pred.food = 1;
            }
            return;
        }
        _ => {}
    }

    let e = a.body.bounciness.max(b.body.bounciness);
    let total = a.body.mass + b.body.mass;

    // Centers, so boxes of different sizes compare correctly
    let (a_cx, a_cy) = a.center();
    let (b_cx, b_cy) = b.center();

    // Resolve along the axis with the smaller overlap (that's the side they hit on)
    if ox < oy {
        let dir = if a_cx < b_cx { -1.0 } else { 1.0 }; // which way `a` gets pushed
                                                        // Push them apart so they don't overlap next step (heavier one moves less)
        a.body.x += dir * ox * (b.body.mass / total);
        b.body.x -= dir * ox * (a.body.mass / total);
        // Only bounce if they're moving toward each other
        if (b.body.vel_x - a.body.vel_x) * dir > 0.0 {
            (a.body.vel_x, b.body.vel_x) =
                bounce(a.body.vel_x, b.body.vel_x, a.body.mass, b.body.mass, e);
        }
    } else {
        let dir = if a_cy < b_cy { -1.0 } else { 1.0 };
        a.body.y += dir * oy * (b.body.mass / total);
        b.body.y -= dir * oy * (a.body.mass / total);
        if (b.body.vel_y - a.body.vel_y) * dir > 0.0 {
            (a.body.vel_y, b.body.vel_y) =
                bounce(a.body.vel_y, b.body.vel_y, a.body.mass, b.body.mass, e);
        }
    }
}

/// Mutable references to two different Lifes at once (`i != j`, either order).
pub fn pair_mut(Lifes: &mut [Life], i: usize, j: usize) -> (&mut Life, &mut Life) {
    if i < j {
        let (left, right) = Lifes.split_at_mut(j);
        (&mut left[i], &mut right[0])
    } else {
        let (left, right) = Lifes.split_at_mut(i);
        (&mut right[0], &mut left[j])
    }
}

// fn Life_to_mouse_physics(
//     &mut self,
//     Lifes: &mut [Life],
//     mousePos: (f32, f32),
//     dt: f64,
// ) {
// }
