use crate::track;
use wasm_bindgen::prelude::*;

// Speed, in metres and seconds
const MAX_SPEED: f32 = 12.0;
const ACCELERATION: f32 = 3.0;
const BRAKING: f32 = 10.0;
const COAST_DRAG: f32 = 2.0;

// Steering
const STEER_IN_RATE: f32 = 2.5; // how fast the wheel turns (1.0 = full lock)
const STEER_RETURN_RATE: f32 = 4.0; // how fast it centres
const TURN_RADIUS: f32 = 4.0; // tightest circle at low speed

// Front grip: lower means more understeer
const FRONT_GRIP: f32 = 9.0; // max cornering acceleration off throttle
const POWER_GRIP_LOSS: f32 = 2.5; // front grip lost at full throttle
const POWER_PUSH: f32 = 0.15; // share of steering lost at full throttle

// Rear grip: lower means more slide
const REAR_GRIP: f32 = 9.0;
const BRAKING_REAR_GRIP: f32 = 3.5;
const HEAVY_BRAKE: f32 = 0.5; // brake input that counts as heavy

// Barriers
const STUCK_IMPACT: f32 = 0.8; // 1.0 is head-on; 0.7 is about 45 degrees
const SCRUB: f32 = 0.5; // speed lost in a glancing hit
const ATTENDANT_SECONDS: f32 = 5.0;

#[wasm_bindgen]
pub struct Kart {
    pub x: f32,
    pub z: f32,
    pub heading: f32, // where the nose points; 0 faces -z, positive is left
    pub speed: f32,
    steering: f32, // actual wheel position, -1 to 1
    travel: f32,   // direction the kart is really moving
    waiting: f32,  // seconds until the attendant frees a stuck kart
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
            steering: 0.0,
            travel: 0.0,
            waiting: 0.0,
        }
    }

    /// Seconds left before the attendant arrives; 0 when not stuck.
    pub fn stuck_seconds(&self) -> f32 {
        self.waiting
    }

    /// Advance by `dt` seconds. `throttle` and `steer` range from -1 to 1.
    /// Negative throttle is the brake.
    pub fn update(&mut self, throttle: f32, steer: f32, dt: f32) {
        if self.waiting > 0.0 {
            self.wait_for_attendant(dt);
            return; // the driver has no control while stuck
        }
        self.simulate(throttle, steer, dt);
        self.collide();
    }
}

// Private helpers: no #[wasm_bindgen], so JavaScript cannot see them
impl Kart {
    // Driving physics on open ground, without barriers
    fn simulate(&mut self, throttle: f32, steer: f32, dt: f32) {
        let gas = throttle.max(0.0);
        let brake = (-throttle).max(0.0);

        self.update_speed(gas, brake, dt);
        self.update_steering(steer, dt);

        // Front tyres: how fast can the nose come round?
        let wanted = self.steering * self.speed / TURN_RADIUS * (1.0 - POWER_PUSH * gas);
        let limit = (FRONT_GRIP - POWER_GRIP_LOSS * gas) / self.speed.max(1.0);
        self.heading += wanted.clamp(-limit, limit) * dt;

        // Rear tyres: how quickly does movement follow the nose?
        let braking_in_turn = brake >= HEAVY_BRAKE && self.steering.abs() > 0.2;
        let rear_grip = if braking_in_turn {
            BRAKING_REAR_GRIP
        } else {
            REAR_GRIP
        };
        self.travel += (self.heading - self.travel) * (rear_grip * dt).min(1.0);
        if self.speed == 0.0 {
            self.travel = self.heading;
        }

        self.x -= self.travel.sin() * self.speed * dt;
        self.z -= self.travel.cos() * self.speed * dt;
    }

    fn collide(&mut self) {
        let Some(hit) = track::barrier_hit(self.x, self.z) else {
            return;
        };
        self.x = hit.x;
        self.z = hit.z;

        // How directly are we driving into the barrier?
        let (dx, dz) = (-self.travel.sin(), -self.travel.cos());
        let impact = dx * hit.normal_x + dz * hit.normal_z;
        if impact <= 0.0 {
            return; // already moving away
        }

        if impact > STUCK_IMPACT {
            self.speed = 0.0;
            self.waiting = ATTENDANT_SECONDS;
        } else {
            // Glancing hit: lose some speed and slide along the barrier
            let along_x = dx - impact * hit.normal_x;
            let along_z = dz - impact * hit.normal_z;
            self.heading = (-along_x).atan2(-along_z);
            self.travel = self.heading;
            self.speed *= 1.0 - SCRUB * impact;
        }
    }

    fn wait_for_attendant(&mut self, dt: f32) {
        self.waiting = (self.waiting - dt).max(0.0);
        if self.waiting == 0.0 {
            let (x, z, heading) = track::rescue_spot(self.x, self.z);
            self.x = x;
            self.z = z;
            self.heading = heading;
            self.travel = heading;
            self.steering = 0.0;
        }
    }

    fn update_speed(&mut self, gas: f32, brake: f32, dt: f32) {
        if brake > 0.0 {
            self.speed -= BRAKING * brake * dt;
        } else if gas > 0.0 {
            self.speed += ACCELERATION * gas * dt;
        } else {
            self.speed -= COAST_DRAG * dt;
        }
        // No reverse: speed never drops below zero
        self.speed = self.speed.clamp(0.0, MAX_SPEED);
    }

    fn update_steering(&mut self, target: f32, dt: f32) {
        let rate = if target == 0.0 {
            STEER_RETURN_RATE
        } else {
            STEER_IN_RATE
        };
        let max_change = rate * dt;
        self.steering += (target - self.steering).clamp(-max_change, max_change);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn drive(kart: &mut Kart, throttle: f32, steer: f32, steps: u32) {
        for _ in 0..steps {
            kart.simulate(throttle, steer, DT);
        }
    }

    fn kart_at_speed(speed: f32) -> Kart {
        let mut kart = Kart::new(0.0, 0.0);
        kart.speed = speed;
        kart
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
    fn braking_stops_without_reversing() {
        let mut kart = kart_at_speed(8.0);
        drive(&mut kart, -1.0, 0.0, 300);
        assert_eq!(kart.speed, 0.0);
    }

    #[test]
    fn steering_builds_up_gradually() {
        let mut kart = Kart::new(0.0, 0.0);
        drive(&mut kart, 0.0, 1.0, 6); // 0.1 seconds
        assert!(kart.steering > 0.0 && kart.steering < 0.5);
    }

    #[test]
    fn cannot_turn_while_stopped() {
        let mut kart = Kart::new(0.0, 0.0);
        drive(&mut kart, 0.0, 1.0, 60);
        assert_eq!(kart.heading, 0.0);
    }

    #[test]
    fn throttle_causes_understeer() {
        let mut coasting = kart_at_speed(10.0);
        let mut powered = kart_at_speed(10.0);
        drive(&mut coasting, 0.0, 1.0, 30);
        drive(&mut powered, 1.0, 1.0, 30);
        assert!(powered.heading < coasting.heading);
    }

    #[test]
    fn heavy_braking_in_a_turn_slides_the_rear() {
        let mut coasting = kart_at_speed(10.0);
        let mut braking = kart_at_speed(10.0);
        drive(&mut coasting, 0.0, 1.0, 30);
        drive(&mut braking, -1.0, 1.0, 30);
        let slip = |k: &Kart| (k.heading - k.travel).abs();
        assert!(slip(&braking) > slip(&coasting));
    }

    #[test]
    fn head_on_hit_gets_stuck_until_attendant_arrives() {
        let mut kart = kart_at_speed(8.0);
        kart.x = 11.0;
        kart.heading = -std::f32::consts::FRAC_PI_2; // face the outer barrier
        kart.travel = kart.heading;
        for _ in 0..60 {
            kart.update(1.0, 0.0, DT);
        }
        assert!(kart.stuck_seconds() > 0.0);
        assert_eq!(kart.speed, 0.0);

        for _ in 0..300 {
            kart.update(0.0, 0.0, DT);
        }
        assert_eq!(kart.stuck_seconds(), 0.0);
        assert!((kart.x - 11.0).abs() < 0.1);
        assert!(kart.heading.abs() < 0.1);
    }

    #[test]
    fn glancing_hit_slides_along_the_barrier() {
        let mut kart = kart_at_speed(8.0);
        kart.x = 13.1;
        kart.heading = -0.3; // angled slightly toward the outer barrier
        kart.travel = kart.heading;
        for _ in 0..10 {
            kart.update(0.0, 0.0, DT);
        }
        assert_eq!(kart.stuck_seconds(), 0.0);
        assert!(kart.speed > 0.0 && kart.speed < 8.0);
        assert!(kart.x <= 13.21);
    }
}