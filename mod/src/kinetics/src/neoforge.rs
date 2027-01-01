//! Literal numeric paths from Create for NeoForge 1.21.1 6.0.10, ac0c444d.
//! Copyright (c) The Create Team / The Creators of Create. MIT, see LICENSE.
//! Keep Java float operation order. See parity.py for executable Java comparisons.
#[derive(Clone, Copy, Default)]
pub struct CrankMotion {
    pub chasing_angular_velocity: f32,
    pub independent_angle: f32,
}

impl CrankMotion {
    /// HandCrankBlockEntity.tick + KineticBlockEntity.convertToAngular
    pub fn tick(&mut self, speed: f32) {
        let actual_angular_speed = speed * 360.0 / 60.0 / 20.0;
        self.chasing_angular_velocity +=
            (actual_angular_speed - self.chasing_angular_velocity) / 4.0;
        self.independent_angle += self.chasing_angular_velocity;
    }
    pub fn independent_angle(&self, partial_ticks: f32) -> f32 {
        self.independent_angle + partial_ticks * self.chasing_angular_velocity
    }
}

/// PressingBehaviour.getRenderedHeadOffset. The return branch depends on the
/// integer tick, not on the interpolated position. Math.pow runs in double.
pub fn press_head(running: bool, prev: i32, current: i32, partial_ticks: f32) -> f32 {
    if !running {
        return 0.;
    }
    let cycle = super::press::CYCLE;
    let running_ticks = current.abs();
    let ticks = prev as f32 + partial_ticks * (running_ticks - prev) as f32;
    if running_ticks < cycle * 2 / 3 {
        return f64::from(ticks / cycle as f32 * 2.).powi(3).clamp(0., 1.) as f32;
    }
    ((cycle as f32 - ticks) / cycle as f32 * 3.).clamp(0., 1.)
}

/// MechanicalMixerBlockEntity uses Mth.cos on a float obtained from a
/// double-precision product. Compute the same indexed sine without allocating
/// a 64k lookup table for each WASM instance.
pub fn mixer_curve(num: f32) -> f32 {
    let a = (f64::from(num) * std::f64::consts::PI) as f32;
    let i = ((a * 10430.378_f32 + 16384.) as i32) & 65535;
    let cos = (f64::from(i) * std::f64::consts::TAU / 65536.).sin() as f32;
    (2. - cos) / 2. - 0.5
}

/// FlywheelBlockEntity.tick, Ponder 1.0.82 LerpedFloat.linear()/Chaser.EXP
/// and FlywheelRenderer.renderSafe. Only the interpolator and chaser widen.
#[derive(Clone, Copy, Default)]
pub struct FlywheelMotion {
    previous: f32,
    visual_speed: f32,
    angle: f32,
}
impl FlywheelMotion {
    pub fn tick(&mut self, rpm: f32) {
        self.previous = self.visual_speed;
        let old = f64::from(self.previous);
        let delta = f64::from(rpm) - old;
        self.visual_speed = if delta.abs() < 1e-5 {
            rpm
        } else {
            (old + delta / 64.) as f32
        };
        self.angle += self.visual_speed * 3. / 10.;
        self.angle %= 360.;
    }
    pub fn angle(&self, partial: f32) -> f32 {
        let start = f64::from(self.previous);
        let visual = (start + f64::from(partial) * (f64::from(self.visual_speed) - start)) as f32;
        let speed = visual * 3. / 10.;
        self.angle + speed * partial
    }
    pub fn stopped(&self) -> bool {
        self.visual_speed == 0. && self.previous == 0.
    }
}
