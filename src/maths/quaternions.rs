use std::fmt::{Debug, Display, Formatter};
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Copy, Clone, Debug)]
pub struct Quaternion { pub x: f64, pub v: QVector }
impl Quaternion {
    pub const ID: Quaternion = Self::new(1.0, 0.0, 0.0, 0.0);
    pub const fn pair(x: f64, v: QVector) -> Quaternion { Quaternion { x, v } }
    pub const fn new(x: f64, i: f64, j: f64, k: f64) -> Quaternion {
        Quaternion::pair(x, QVector::new(i, j, k))
    }
    pub fn conjugate(&self) -> Quaternion { Quaternion { v: -self.v, ..*self } }
    pub fn norm(&self) -> f64 { self.x * self.x + self.v.norm() }
    pub fn inverse(&self) -> Quaternion { self.conjugate() / self.norm() }
}
impl Default for Quaternion {
    fn default() -> Self { Self::ID }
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
}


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
    /// Deprecated.
    pub fn _conjugation(&self, p: &QVector) -> QVector {
        let (r, u) = self.unit();
        let sin = r.sin();
        let cos = r.cos();

        *p + (2.0 * cos * sin) * u.cross(p)
            + (2.0 * sin * sin) * u.cross(&u.cross(p))
    }
    pub fn exp(&self) -> Quaternion {
        let (r, u) = self.unit();
        let sin = r.sin();
        let cos = r.cos();

        Quaternion::pair(cos, sin * u)
    }
    /// Simplified from: `(lhs * self.to_quaternion() * rhs).v`
    pub fn rotate_by(&self, q: Quaternion) -> QVector {
        let x = -q.v.dot(&self);
        let v = q.x * *self + q.v.cross(&self);

        q.v * x + v * q.x + v.cross(&-q.v)

        // let q_ = q.conjugate();
        // q_.v * x + v * q_.x + v.cross(&q_.v)
    }
    pub fn to_quaternion(self) -> Quaternion { Quaternion::pair(0.0, self) }
}
impl Debug for QVector {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{},{})", self.i, self.j, self.k)
    }
}
fn display(w: usize, value: f64) -> String {
    let str = format!("{:0<-1$}", value, w + 1);
    str.chars().take(w).collect::<String>()
}
fn sign_char(value: f64) -> &'static str { if value.is_sign_negative() { "-" } else { "+" } }

impl Display for QVector {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let w = f.width().unwrap_or(16);
        write!(f, "({}{}i {} {}j {} {}k)",
               sign_char(self.i), display(w, self.i.abs()),
               sign_char(self.j), display(w, self.j.abs()),
               sign_char(self.k), display(w, self.k.abs()))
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

//
