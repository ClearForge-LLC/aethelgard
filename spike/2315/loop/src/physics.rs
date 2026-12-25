//! AET-WO-2315: a rigid-body X quad in virtual time, and the sensors it gives the twin.
//!
//! Axes: the world is NED, the body FRD. Every parameter comes from `model/params.tsv` (R2), parsed here; nothing is
//! read from ArduPilot. The step is fixed (`step`, 10 µs), so the ODE's solution does not depend on the coupling
//! quantum. A motor command is applied at its own instant, by splitting the step there.

use std::collections::BTreeMap;

pub type V3 = [f64; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A unit quaternion `[w, x, y, z]`, body to world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat(pub [f64; 4]);

impl Quat {
    pub const ONE: Quat = Quat([1.0, 0.0, 0.0, 0.0]);
    fn mul(self, o: Quat) -> Quat {
        let [a1, b1, c1, d1] = self.0;
        let [a2, b2, c2, d2] = o.0;
        Quat([
            a1 * a2 - b1 * b2 - c1 * c2 - d1 * d2,
            a1 * b2 + b1 * a2 + c1 * d2 - d1 * c2,
            a1 * c2 - b1 * d2 + c1 * a2 + d1 * b2,
            a1 * d2 + b1 * c2 - c1 * b2 + d1 * a2,
        ])
    }
    fn norm(self) -> Quat {
        let n = self.0.iter().map(|x| x * x).sum::<f64>().sqrt();
        Quat(self.0.map(|x| x / n))
    }
    /// Rotate a body vector into the world.
    pub fn rotate(self, v: V3) -> V3 {
        let p = Quat([0.0, v[0], v[1], v[2]]);
        let c = Quat([self.0[0], -self.0[1], -self.0[2], -self.0[3]]);
        let r = self.mul(p).mul(c).0;
        [r[1], r[2], r[3]]
    }
    /// Rotate a world vector into the body.
    pub fn unrotate(self, v: V3) -> V3 {
        Quat([self.0[0], -self.0[1], -self.0[2], -self.0[3]]).rotate(v)
    }
    /// Advance by a body rate `w` (rad/s) over `h` seconds: q ⊗ exp(w h / 2).
    pub fn advance(self, w: V3, h: f64) -> Quat {
        let a = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt() * h;
        if a == 0.0 {
            return self;
        }
        let (s, c) = (a / 2.0).sin_cos();
        let k = s / (a / h);
        self.mul(Quat([c, w[0] * k, w[1] * k, w[2] * k])).norm()
    }
    /// Roll, pitch, yaw (ZYX), radians.
    pub fn euler(self) -> V3 {
        let [w, x, y, z] = self.0;
        [
            (2.0 * (w * x + y * z)).atan2(1.0 - 2.0 * (x * x + y * y)),
            (2.0 * (w * y - z * x)).clamp(-1.0, 1.0).asin(),
            (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z)),
        ]
    }
    pub fn from_yaw(yaw: f64) -> Quat {
        let (s, c) = (yaw / 2.0).sin_cos();
        Quat([c, 0.0, 0.0, s])
    }
}

/// `model/params.tsv`, every row by name.
#[derive(Clone, Debug)]
pub struct Params {
    pub g: f64,
    pub mass: f64,
    pub inertia: V3,
    pub thrust_max: f64,
    pub thrust_law: f64,
    pub motor_tau: f64,
    pub yaw_coeff: f64,
    pub drag_lin: f64,
    pub drag_rot: f64,
    /// Each motor's position (FRD, m) and spin sign (+1 counter-clockwise from above).
    pub motors: [(V3, f64); 4],
    pub dshot_min: u16,
    pub dshot_max: u16,
    pub isa: [f64; 4],
    pub baro_alt_mpa: i64,
    pub baro_alt_ns: u64,
    pub step_ns: u64,
    /// Units per g, per deg/s and per Pa of the values sent and traced.
    pub q_accel: f64,
    pub q_gyro: f64,
    pub q_press: f64,
}

impl Params {
    pub fn parse(text: &str) -> Result<Params, String> {
        let mut row = BTreeMap::new();
        for line in text.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() != 4 || f[3].trim().is_empty() {
                return Err(format!("a row without four columns and a source: {line}"));
            }
            if row.insert(f[0].to_owned(), f[1].to_owned()).is_some() {
                return Err(format!("{} twice", f[0]));
            }
        }
        let num = |k: &str| -> Result<f64, String> {
            row.get(k)
                .ok_or(format!("{k} undeclared"))?
                .parse::<f64>()
                .map_err(|_| format!("{k} is not a number"))
        };
        let arm = num("arm")?;
        let mut motors = [([0.0; 3], 0.0); 4];
        for (i, m) in motors.iter_mut().enumerate() {
            let k = format!("motor{}", i + 1);
            let v = row.get(&k).ok_or(format!("{k} undeclared"))?;
            let (deg, spin) = v.split_once(' ').ok_or(format!("{k}: angle spin"))?;
            let a = deg.parse::<f64>().map_err(|_| format!("{k} angle"))?.to_radians();
            let s = match spin {
                "ccw" => 1.0,
                "cw" => -1.0,
                _ => return Err(format!("{k} spin")),
            };
            *m = ([arm * a.cos(), arm * a.sin(), 0.0], s);
        }
        Ok(Params {
            g: num("g")?,
            mass: num("mass")?,
            inertia: [num("ixx")?, num("iyy")?, num("izz")?],
            thrust_max: num("thrust_max")?,
            thrust_law: num("thrust_law")?,
            motor_tau: num("motor_tau")?,
            yaw_coeff: num("yaw_coeff")?,
            drag_lin: num("drag_lin")?,
            drag_rot: num("drag_rot")?,
            motors,
            dshot_min: num("dshot_min")? as u16,
            dshot_max: num("dshot_max")? as u16,
            isa: [num("isa_p0")?, num("isa_t0")?, num("isa_lapse")?, num("isa_exp")?],
            baro_alt_mpa: num("baro_alt_mpa")? as i64,
            baro_alt_ns: num("baro_alt_ns")? as u64,
            step_ns: num("step")? as u64,
            q_accel: 1.0 / num("q_accel")?,
            q_gyro: 1.0 / num("q_gyro")?,
            q_press: 1.0 / num("q_press")?,
        })
    }

    /// A DShot throttle value as a command in 0..=1: 0 below the throttle range (stop, or a DShot command).
    pub fn command(&self, v: u16) -> f64 {
        if v < self.dshot_min {
            0.0
        } else {
            f64::from(v.min(self.dshot_max) - self.dshot_min) / f64::from(self.dshot_max - self.dshot_min)
        }
    }
}

/// The sensor values sent to the twin, as integers in the declared resolutions, in the chip's axes:
/// accel µg (x, y, z), gyro 10⁻⁴ deg/s (x, y, z), pressure mPa.
pub type Sensors = [i64; 7];

/// What the body does. `Kinematic` is S0's open-loop frame check: rates are scripted and the motors ignored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Flight,
    Kinematic,
}

#[derive(Clone, Debug)]
pub struct Body {
    pub p: Params,
    pub mode: Mode,
    pub t_ns: u64,
    pub pos: V3,
    pub vel: V3,
    pub q: Quat,
    pub w: V3,
    /// Rotor states, the commands they lag, and a thrust factor per motor (A1's fault).
    pub s: [f64; 4],
    pub u: [f64; 4],
    pub factor: [f64; 4],
    pub on_ground: bool,
    /// Specific force in the body, m/s², at the last step.
    pub f_body: V3,
}

impl Body {
    pub fn new(p: Params, mode: Mode) -> Body {
        let g = p.g;
        Body {
            p,
            mode,
            t_ns: 0,
            pos: [0.0; 3],
            vel: [0.0; 3],
            q: Quat::ONE,
            w: [0.0; 3],
            s: [0.0; 4],
            u: [0.0; 4],
            factor: [1.0; 4],
            on_ground: true,
            f_body: [0.0, 0.0, -g],
        }
    }

    pub fn height(&self) -> f64 {
        -self.pos[2]
    }

    /// S0's scripted body rate at `t_ns`: +10 deg/s roll 9–10 s, +10 deg/s pitch 10–11 s, +20 deg/s yaw 11–12 s.
    fn scripted_rate(t_ns: u64) -> V3 {
        let r = |d: f64| d.to_radians();
        match t_ns {
            9_000_000_000..10_000_000_000 => [r(10.0), 0.0, 0.0],
            10_000_000_000..11_000_000_000 => [0.0, r(10.0), 0.0],
            11_000_000_000..12_000_000_000 => [0.0, 0.0, r(20.0)],
            _ => [0.0; 3],
        }
    }

    fn step(&mut self, h_ns: u64) {
        let h = h_ns as f64 * 1e-9;
        let p = &self.p;
        if self.mode == Mode::Kinematic {
            self.w = Self::scripted_rate(self.t_ns);
            self.q = self.q.advance(self.w, h);
            self.f_body = self.q.unrotate([0.0, 0.0, -p.g]);
            self.t_ns += h_ns;
            return;
        }
        for i in 0..4 {
            self.s[i] += (self.u[i] - self.s[i]) * (h / p.motor_tau).min(1.0);
        }
        let thrust: [f64; 4] =
            std::array::from_fn(|i| p.thrust_max * self.s[i].max(0.0).powf(p.thrust_law) * self.factor[i]);
        let total: f64 = thrust.iter().sum();
        let mut torque = [0.0; 3];
        for (i, (r, spin)) in p.motors.iter().enumerate() {
            torque = add(torque, cross(*r, [0.0, 0.0, -thrust[i]]));
            torque[2] += spin * p.yaw_coeff * thrust[i];
        }
        let f_nograv_world = add(self.q.rotate([0.0, 0.0, -total]), scale(self.vel, -p.drag_lin));
        let force = add(f_nograv_world, [0.0, 0.0, p.mass * p.g]);
        if self.on_ground && force[2] >= 0.0 {
            // Held by the ground: level, still, yaw kept.
            let yaw = self.q.euler()[2];
            self.q = Quat::from_yaw(yaw);
            self.pos[2] = 0.0;
            self.vel = [0.0; 3];
            self.w = [0.0; 3];
            self.f_body = self.q.unrotate([0.0, 0.0, -p.g]);
            self.t_ns += h_ns;
            return;
        }
        self.on_ground = false;
        let iw = [p.inertia[0] * self.w[0], p.inertia[1] * self.w[1], p.inertia[2] * self.w[2]];
        let gyro = cross(self.w, iw);
        let wdot: V3 = std::array::from_fn(|k| (torque[k] - gyro[k] - p.drag_rot * self.w[k]) / p.inertia[k]);
        self.w = add(self.w, scale(wdot, h));
        self.vel = add(self.vel, scale(force, h / p.mass));
        self.pos = add(self.pos, scale(self.vel, h));
        self.q = self.q.advance(self.w, h);
        self.f_body = self.q.unrotate(scale(f_nograv_world, 1.0 / p.mass));
        if self.pos[2] >= 0.0 && self.vel[2] >= 0.0 {
            self.on_ground = true;
            self.pos[2] = 0.0;
            self.vel = [0.0; 3];
            self.w = [0.0; 3];
            let yaw = self.q.euler()[2];
            self.q = Quat::from_yaw(yaw);
            self.f_body = self.q.unrotate([0.0, 0.0, -p.g]);
        }
        self.t_ns += h_ns;
    }

    /// Advance to `until_ns`, applying each `(at_ns, motor, command)` at its own instant (sorted by time).
    pub fn advance(&mut self, until_ns: u64, commands: &[(u64, usize, f64)]) {
        let mut next = commands.iter().peekable();
        while self.t_ns < until_ns {
            while let Some(&&(at, m, u)) = next.peek() {
                if at > self.t_ns {
                    break;
                }
                self.u[m] = u;
                next.next();
            }
            let grid = (self.t_ns / self.p.step_ns + 1) * self.p.step_ns;
            let mut to = grid.min(until_ns);
            if let Some(&&(at, _, _)) = next.peek() {
                to = to.min(at);
            }
            self.step(to - self.t_ns);
        }
        for &(_, m, u) in next {
            self.u[m] = u;
        }
    }

    /// The sensors now, in the chip's axes (declared orientation x right, z up: chip = (b_y, b_x, −b_z)).
    pub fn sensors(&self) -> Sensors {
        let p = &self.p;
        let fb = scale(self.f_body, 1.0 / p.g);
        let wd = self.w.map(f64::to_degrees);
        let chip = |v: V3| [v[1], v[0], -v[2]];
        let a = chip(fb);
        let g = chip(wd);
        let [p0, t0, lapse, ex] = p.isa;
        let press = p0 * (1.0 - lapse * self.height() / t0).powf(ex);
        let alt = if (self.t_ns / p.baro_alt_ns) % 2 == 0 { p.baro_alt_mpa } else { -p.baro_alt_mpa };
        [
            (a[0] * p.q_accel).round() as i64,
            (a[1] * p.q_accel).round() as i64,
            (a[2] * p.q_accel).round() as i64,
            (g[0] * p.q_gyro).round() as i64,
            (g[1] * p.q_gyro).round() as i64,
            (g[2] * p.q_gyro).round() as i64,
            (press * p.q_press).round() as i64 + alt,
        ]
    }
}

/// An integer in units of 10^-`digits` as a decimal: -12345, 4 -> "-1.2345".
pub fn decimal(v: i64, digits: u32) -> String {
    let d = 10i64.pow(digits);
    let sign = if v < 0 { "-" } else { "" };
    let a = v.unsigned_abs();
    format!("{sign}{}.{:0w$}", a / d as u64, a % d as u64, w = digits as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        Params::parse(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../model/params.tsv")).unwrap())
            .unwrap()
    }

    #[test]
    fn at_rest_the_chip_reads_one_g_up() {
        let b = Body::new(params(), Mode::Flight);
        let s = b.sensors();
        assert_eq!(&s[..6], &[0, 0, 1_000_000, 0, 0, 0]);
        assert_eq!(s[6], 101_325_000 + 80);
    }

    #[test]
    fn decimals() {
        assert_eq!(decimal(-12345, 4), "-1.2345");
        assert_eq!(decimal(80, 3), "0.080");
        assert_eq!(decimal(101_325_080, 3), "101325.080");
    }

    #[test]
    fn hover_needs_the_predicted_command() {
        let p = params();
        let u = (p.mass * p.g / 4.0 / p.thrust_max).powf(1.0 / p.thrust_law);
        assert!((u - 0.4208).abs() < 1e-3, "{u}");
    }

    #[test]
    fn right_motors_up_rolls_left() {
        let mut b = Body::new(params(), Mode::Flight);
        b.on_ground = false;
        b.pos[2] = -10.0;
        // motor 1 front right, motor 4 rear right: more thrust there rolls the body left (negative roll)
        b.u = [0.6, 0.4, 0.4, 0.6];
        b.s = b.u;
        b.advance(20_000_000, &[]);
        assert!(b.q.euler()[0] < -0.01, "{:?}", b.q.euler());
        // the gyro's chip y is the body's x (roll rate): negative
        assert!(b.sensors()[4] < 0);
    }

    #[test]
    fn ccw_motors_up_yaws_right() {
        let mut b = Body::new(params(), Mode::Flight);
        b.on_ground = false;
        b.pos[2] = -10.0;
        b.u = [0.5, 0.5, 0.4, 0.4];
        b.s = b.u;
        b.advance(20_000_000, &[]);
        assert!(b.w[2] > 0.0);
    }
}
