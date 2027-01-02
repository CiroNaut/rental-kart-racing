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
const BOUNCE: f32 = 0.4; // share of the speed into the wall that comes back
const BOUNCE_FADE: f32 = 5.0; // higher means a shorter bounce
const WALL_FRICTION: f32 = 0.25; // speed lost while rubbing along a wall
const DEFLECT: f32 = 0.25; // how far a glancing hit points the nose away
const GLANCING: f32 = 0.7; // hits below this (about 45 degrees) glance off
const PINNED: f32 = 0.94; // within about 20 degrees of head-on
const ALIGN_RATE: f32 = 7.0; // how quickly a hit turns the nose; lower is softer
const SLIDE_TURN: f32 = 1.5; // radians per second the bumper swings the nose
const PINNED_SECONDS: f32 = 1.0; // pushing while pinned before you are stuck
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
    bounce_x: f32, // velocity from bouncing off a barrier
    bounce_z: f32,
    pinned: f32, // seconds spent pushing nose-first into a barrier
    nose_turn: f32, // radians the nose still has to swing after a hit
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
            bounce_x: 0.0,
            bounce_z: 0.0,
            pinned: 0.0,
            nose_turn: 0.0,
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
        self.apply_bounce(dt);
        self.apply_nose_turn(dt);
        self.collide(throttle, dt);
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

    fn apply_bounce(&mut self, dt: f32) {
        self.x += self.bounce_x * dt;
        self.z += self.bounce_z * dt;
        let fade = (1.0 - BOUNCE_FADE * dt).max(0.0);
        self.bounce_x *= fade;
        self.bounce_z *= fade;
    }

    // Swing the nose a little each step, not all at once
    fn apply_nose_turn(&mut self, dt: f32) {
        let step = self.nose_turn * (ALIGN_RATE * dt).min(1.0);
        self.heading += step;
        self.nose_turn -= step;
    }

    fn collide(&mut self, throttle: f32, dt: f32) {
        if self.speed > 1.5 {
            self.pinned = 0.0; // moving freely again
        }
        let Some(hit) = track::barrier_hit(self.x, self.z) else {
            return;
        };
        self.x = hit.x;
        self.z = hit.z;
        let (nx, nz) = (hit.normal_x, hit.normal_z);

        // 1.0 means heading straight into the barrier, 0.0 means alongside it
        let (dx, dz) = (-self.travel.sin(), -self.travel.cos());
        let impact = dx * nx + dz * nz;
        if impact > 0.0 && self.speed > 0.0 {
            // Bounce back off the barrier
            let into_wall = self.speed * impact;
            self.bounce_x = -nx * into_wall * BOUNCE;
            self.bounce_z = -nz * into_wall * BOUNCE;

            // Keep the speed that runs along the barrier
            let (along_x, along_z) = (dx - impact * nx, dz - impact * nz);
            self.speed *= along_x.hypot(along_z) * (1.0 - WALL_FRICTION * impact);

            if impact < GLANCING {
                let out_x = along_x - nx * impact * DEFLECT;
                let out_z = along_z - nz * impact * DEFLECT;
                // The kart moves off at once; the nose follows smoothly
                self.travel = (-out_x).atan2(-out_z);
                let difference = self.travel - self.heading;
                self.nose_turn = difference.sin().atan2(difference.cos()); // shortest way
                self.travel = self.heading + self.nose_turn;
            }
        }

        // Steeper contact: the bumper swings the nose round, if it can
        let (fx, fz) = (-self.heading.sin(), -self.heading.cos());
        let nose_in = fx * nx + fz * nz;
        if nose_in >= PINNED {
            if throttle > 0.0 {
                self.pinned += dt;
            }
            if self.pinned >= PINNED_SECONDS {
                self.speed = 0.0;
                self.pinned = 0.0;
                self.waiting = ATTENDANT_SECONDS;
            }
        } else if nose_in > 0.0 && throttle > 0.0 {
            // Turn toward whichever side the nose already leans
            let side = if nx * fz - nz * fx >= 0.0 { 1.0 } else { -1.0 };
            let turned = self.heading - side * SLIDE_TURN * dt;
            let turned_in = -turned.sin() * nx - turned.cos() * nz;
            self.heading = if turned_in < nose_in {
                turned
            } else {
                self.heading + side * SLIDE_TURN * dt
            };
            self.travel = self.heading;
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
            self.bounce_x = 0.0;
            self.bounce_z = 0.0;
            self.nose_turn = 0.0;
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

    // A kart next to the outer barrier; `angle` is measured from head-on
    fn kart_facing_wall(speed: f32, angle: f32) -> Kart {
        let mut kart = kart_at_speed(speed);
        kart.x = 13.0;
        kart.heading = -std::f32::consts::FRAC_PI_2 + angle;
        kart.travel = kart.heading;
        kart
    }

    fn push(kart: &mut Kart, throttle: f32, steps: u32) {
        for _ in 0..steps {
            kart.update(throttle, 0.0, DT);
        }
    }

    #[test]
    fn head_on_hit_bounces_without_getting_stuck() {
        let mut kart = kart_facing_wall(8.0, 0.0);
        push(&mut kart, 0.0, 60);
        assert_eq!(kart.stuck_seconds(), 0.0);
        assert!(kart.x < 12.8);
    }

    #[test]
    fn pushing_head_on_gets_stuck_until_attendant_arrives() {
        let mut kart = kart_facing_wall(0.0, 0.0);
        push(&mut kart, 1.0, 240);
        assert!(kart.stuck_seconds() > 0.0);
        push(&mut kart, 0.0, 360);
        assert_eq!(kart.stuck_seconds(), 0.0);
        assert!((kart.x - 11.0).abs() < 0.1);
    }

    #[test]
    fn steep_angle_can_be_driven_out_of() {
        let mut kart = kart_facing_wall(0.0, 0.6);
        push(&mut kart, 1.0, 120);
        assert_eq!(kart.stuck_seconds(), 0.0);
        assert!(kart.speed > 2.0);
    }

    #[test]
    fn hit_turns_the_nose_gradually() {
        let mut kart = kart_facing_wall(8.0, 0.9);
        let mut previous = kart.heading;
        for _ in 0..60 {
            kart.update(0.0, 0.0, DT);
            assert!((kart.heading - previous).abs() < 0.15);
            previous = kart.heading;
        }
    }

    #[test]
    fn glancing_hit_points_nose_away() {
        let mut kart = kart_facing_wall(8.0, 1.27);
        push(&mut kart, 0.0, 30);
        assert!(kart.heading > 0.0);
        assert!(kart.speed > 4.0);
    }
}