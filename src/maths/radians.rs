use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::ops::{Add, Div, Mul, Neg, Sub};

const fn pos_mod(a: f64, b: f64) -> f64 { if a >= 0.0 { a % b } else { b + (a % b) } }
pub const fn normalise(value: f64) -> f64 { PI - pos_mod(PI - value, TAU) }

#[derive(Copy, Clone, Debug)]
pub struct Radians { value: f64 }
impl Radians {
    pub const ZERO: Radians = Radians { value: 0.0 };
    pub const TAU: Radians = Radians { value: TAU };
    pub const TAU_OVER_2: Radians = Radians { value: PI };
    pub const TAU_OVER_4: Radians = Radians { value: FRAC_PI_2 };
    pub const fn value(&self) -> f64 { self.value }
    pub const fn new(value: f64) -> Radians {
        Radians { value: normalise(value) }
    }
    pub const fn from_degrees(degrees: f64) -> Radians {
        Self::new(TAU * degrees / 360.0)
    }
    pub fn to_degrees(&self) -> f64 { 360.0 * self.value / TAU }
    pub fn abs(&self) -> Radians { Radians::new(self.value.abs()) }
}
impl Add for Radians {
    type Output = Radians;
    fn add(self, rhs: Radians) -> Radians { Radians::new(self.value + rhs.value) }
}
impl Sub for Radians {
    type Output = Radians;
    fn sub(self, rhs: Radians) -> Radians { Radians::new(self.value - rhs.value) }
}
impl Neg for Radians {
    type Output = Radians;
    fn neg(self) -> Radians { Radians::new(-self.value) }
}
impl Mul<f64> for Radians {
    type Output = Radians;
    fn mul(self, rhs: f64) -> Self::Output { Radians::new(self.value * rhs) }
}
impl Mul<Radians> for f64 {
    type Output = Radians;
    fn mul(self, rhs: Radians) -> Radians { rhs * self }
}
impl Div<f64> for Radians {
    type Output = Radians;
    fn div(self, rhs: f64) -> Radians { self * rhs.recip() }
}

pub fn sin(angle: Radians) -> f64 { angle.value.sin() }
pub fn cos(angle: Radians) -> f64 { angle.value.cos() }
pub fn tan(angle: Radians) -> f64 { angle.value.tan() }

pub fn asin(value: f64) -> Radians { Radians::new(value.asin()) }
pub fn acos(value: f64) -> Radians { Radians::new(value.acos()) }
pub fn atan(value: f64) -> Radians { Radians::new(value.atan()) }
pub fn atan2(y: f64, x: f64) -> Radians { Radians::new(f64::atan2(y, x)) }

