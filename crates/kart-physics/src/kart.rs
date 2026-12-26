use wasm_bindgen::prelude::*;

// Tuning values, in metres and seconds
const MAX_SPEED: f32 = 12.0;
const MAX_REVERSE_SPEED: f32 = 3.0;
const ACCELERATION: f32 = 5.0;
const BRAKING: f32 = 10.0;
const COAST_DRAG: f32 = 2.0;
const TURN_RATE: f32 = 2.0; // radians per second
const FULL_STEER_SPEED: f32 = 4.0;

#[wasm_bindgen]
pub struct Kart {
    pub x: f32,
    pub z: f32,
    pub heading: f32, // radians; 0 faces -z, positive turns left
    pub speed: f32,   // negative means reversing
}

#[wasm_bindgen]
impl Kart {
    #[wasm_bindgen(constructor)]
    pub fn new(x: f32, z: f32) -> Kart {
        Kart {
            x,
            z,
            heading: 0.0,
            speed: 0.0,
        }
    }

    /// Advance by `dt` seconds. `throttle` and `steer` range from -1 to 1.
    pub fn update(&mut self, throttle: f32, steer: f32, dt: f32) {
        if throttle > 0.0 {
            self.speed += ACCELERATION * throttle * dt;
        } else if throttle < 0.0 {
            if self.speed > 0.0 {
                self.speed = (self.speed + BRAKING * throttle * dt).max(0.0);
            } else {
                self.speed += ACCELERATION * throttle * dt;
            }
        } else if self.speed > 0.0 {
            self.speed = (self.speed - COAST_DRAG * dt).max(0.0);
        } else {
            self.speed = (self.speed + COAST_DRAG * dt).min(0.0);
        }
        self.speed = self.speed.clamp(-MAX_REVERSE_SPEED, MAX_SPEED);

        // A kart can only turn while it is rolling
        let grip = (self.speed / FULL_STEER_SPEED).clamp(-1.0, 1.0);
        self.heading += steer * TURN_RATE * grip * dt;

        self.x -= self.heading.sin() * self.speed * dt;
        self.z -= self.heading.cos() * self.speed * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn drive(kart: &mut Kart, throttle: f32, steer: f32, steps: u32) {
        for _ in 0..steps {
            kart.update(throttle, steer, DT);
        }
    }

    #[test]
    fn throttle_moves_kart_forward() {
        let mut kart = Kart::new(0.0, 0.0);
        drive(&mut kart, 1.0, 0.0, 60);
        assert!(kart.speed > 0.0);
        assert!(kart.z < 0.0);
    }

    #[test]
    fn speed_is_limited() {
        let mut kart = Kart::new(0.0, 0.0);
        drive(&mut kart, 1.0, 0.0, 600);
        assert_eq!(kart.speed, MAX_SPEED);
    }

    #[test]
    fn coasting_comes_to_a_stop() {
        let mut kart = Kart::new(0.0, 0.0);
        drive(&mut kart, 1.0, 0.0, 60);
        drive(&mut kart, 0.0, 0.0, 600);
        assert_eq!(kart.speed, 0.0);
    }

    #[test]
    fn cannot_turn_while_stopped() {
        let mut kart = Kart::new(0.0, 0.0);
        drive(&mut kart, 0.0, 1.0, 60);
        assert_eq!(kart.heading, 0.0);
    }

    #[test]
    fn steering_left_turns_left() {
        let mut kart = Kart::new(0.0, 0.0);
        drive(&mut kart, 1.0, 1.0, 60);
        assert!(kart.heading > 0.0);
        assert!(kart.x < 0.0);
    }
}