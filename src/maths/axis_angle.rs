use super::radians::{cos, sin, Radians};
use super::quaternions::QVector;
use std::ops::{Div, Mul};

pub struct AxisAngle { inc: Radians, azi: Radians, rot: Radians }
impl AxisAngle {
    pub const fn new(inc: Radians, azi: Radians, rot: Radians) -> AxisAngle {
        AxisAngle { inc, azi, rot }
    }
    pub fn from_degrees(inc: f64, azi: f64, rot: f64) -> AxisAngle {
        AxisAngle::new(Radians::from_degrees(inc),
                       Radians::from_degrees(azi),
                       Radians::from_degrees(rot))
    }

    pub fn inc(&self) -> Radians { self.inc }
    pub fn azi(&self) -> Radians { self.azi }
    pub fn rot(&self) -> Radians { self.rot }

    pub fn to_vector(&self) -> QVector {
        let x = sin(self.inc) * cos(self.azi);
        let y = sin(self.inc) * sin(self.azi);
        let z = cos(self.inc);

        QVector::new(x, y, z) * 0.5 * self.rot.value()
    }
}
impl Mul<f64> for AxisAngle {
    type Output = AxisAngle;
    fn mul(self, rhs: f64) -> AxisAngle {
        AxisAngle { rot: self.rot * rhs, ..self }
    }
}
impl Mul<AxisAngle> for f64 {
    type Output = AxisAngle;
    fn mul(self, rhs: AxisAngle) -> AxisAngle { rhs * self }
}
impl Div<f64> for AxisAngle {
    type Output = AxisAngle;
    fn div(self, rhs: f64) -> AxisAngle { self * rhs.recip() }
}
