use std::fmt::{Debug, Display, Formatter};
use std::ops::{Add, Div, Mul, Neg, Sub};

/* #[derive(Copy, Clone, Debug)]
pub struct Quaternion { pub x: f64, pub v: VQuaternion }
impl Quaternion {
 pub const fn pair(x: f64, v: VQuaternion) -> Quaternion { Quaternion { x, v } }
 pub const fn new(x: f64, i: f64, j: f64, k: f64) -> Quaternion {
     Quaternion::pair(x, VQuaternion::new(i, j, k))
 }
 pub fn conjugate(&self) -> Quaternion { Quaternion { v: -self.v, ..*self } }
 pub fn norm(&self) -> f64 { self.x * self.x + self.v.norm() }
 pub fn inverse(&self) -> Quaternion { self.conjugate() / self.norm() }
}
impl Mul for Quaternion {
 type Output = Quaternion;
 fn mul(self, rhs: Quaternion) -> Quaternion {
     Quaternion::pair(self.x * rhs.x - self.v.dot(&rhs.v),
         self.x * rhs.v + self.v * rhs.x + self.v.cross(&rhs.v))
 }
}
impl Mul<f64> for Quaternion {
 type Output = Quaternion;
 fn mul(self, rhs: f64) -> Quaternion {
     Quaternion::pair(self.x * rhs, self.v * rhs)
 }
}
impl Mul<Quaternion> for f64 {
 type Output = Quaternion;
 fn mul(self, rhs: Quaternion) -> Quaternion { rhs * self }
}
impl Div<f64> for Quaternion {
 type Output = Quaternion;
 fn div(self, rhs: f64) -> Self::Output { self * rhs.recip() }
}*/

#[derive(Copy, Clone, Default)]
pub struct QVector { pub i: f64, pub j: f64, pub k: f64 }
impl QVector {
    pub const fn new(i: f64, j: f64, k: f64) -> QVector {
        QVector { i, j, k }
    }
    pub fn norm(&self) -> f64 { QVector::dot(self, self) }
    pub fn unit(&self) -> (f64, QVector) {
        let r = self.norm().sqrt();
        (r, *self / r)
    }
    pub fn dot(&self, rhs: &QVector) -> f64 {
        self.i * rhs.i + self.j * rhs.j + self.k * rhs.k
    }
    pub fn cross(&self, rhs: &QVector) -> QVector {
        QVector::new(
            self.j * rhs.k - self.k * rhs.j,
            self.k * rhs.i - self.i * rhs.k,
            self.i * rhs.j - self.j * rhs.i,
        )
    }
    /*pub fn exp(&self) -> Quaternion {
        let (r, u) = self.unit();
        Quaternion { x: r.cos(), v: u * r.sin() }
    }*/
    pub fn conjugation(&self, p: &QVector) -> QVector {
        let (r, u) = self.unit();
        let sin = r.sin();
        let cos = r.cos();

        *p + 2.0 * cos * sin * u.cross(p)
            + 2.0 * sin * sin * u.cross(&u.cross(p))
    }
}
impl Debug for QVector {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{},{})", self.i, self.j, self.k)
    }
}
impl Display for QVector {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}i + {}j + {}k)", self.i, self.j, self.k)
    }
}
impl Add for QVector {
    type Output = QVector;
    fn add(self, rhs: QVector) -> QVector {
        QVector::new(self.i + rhs.i, self.j + rhs.j, self.k + rhs.k)
    }
}
impl Sub for QVector {
    type Output = QVector;
    fn sub(self, rhs: QVector) -> QVector {
        QVector::new(self.i - rhs.i, self.j - rhs.j, self.k - rhs.k)
    }
}
impl Neg for QVector {
    type Output = QVector;
    fn neg(self) -> QVector {
        QVector::new(-self.i, -self.j, -self.k)
    }
}
impl Mul<f64> for QVector {
    type Output = QVector;
    fn mul(self, rhs: f64) -> QVector {
        QVector::new(self.i * rhs, self.j * rhs, self.k * rhs)
    }
}
impl Mul<QVector> for f64 {
    type Output = QVector;
    fn mul(self, rhs: QVector) -> QVector { rhs * self }
}
impl Div<f64> for QVector {
    type Output = QVector;
    fn div(self, rhs: f64) -> QVector { self * rhs.recip() }
}
