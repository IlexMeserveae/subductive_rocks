
mod radians {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    use std::ops::{Add, Div, Mul, Neg, Sub};

    const fn pos_mod(a: f64, b: f64) -> f64 { if a >= 0.0 { a % b } else { b + (a % b) } }
    const fn normalise(value: f64) -> f64 { PI - pos_mod(PI - value, TAU) }
    pub(super) fn test_normalise() {
        println!("1pi/3 = {:3}pi", normalise(1.0 * PI / 3.0) / PI);
        println!("2pi/3 = {:3}pi", normalise(2.0 * PI / 3.0) / PI);
        println!("3pi/3 = {:3}pi", normalise(3.0 * PI / 3.0) / PI);
        println!("4pi/3 = {:3}pi", normalise(4.0 * PI / 3.0) / PI);
        println!("5pi/3 = {:3}pi", normalise(5.0 * PI / 3.0) / PI);
        println!("6pi/3 = {:3}pi", normalise(6.0 * PI / 3.0) / PI);
    }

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

}
mod axis_angle {
    use super::radians::Radians;
    use std::ops::{Div, Mul};

    pub struct AxisAngle { inc: Radians, azi: Radians, rot: Radians }
    impl AxisAngle {
        pub const fn new(inc: Radians, azi: Radians, rot: Radians) -> AxisAngle {
            AxisAngle { inc, azi, rot }
        }
        pub fn inc(&self) -> Radians { self.inc }
        pub fn azi(&self) -> Radians { self.azi }
        pub fn rot(&self) -> Radians { self.rot }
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
}
mod quaternions {
    use std::ops::{Add, Div, Mul, Neg, Sub};

    #[derive(Copy, Clone, Debug)]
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
    }

    #[derive(Copy, Clone, Debug, Default)]
    pub struct VQuaternion { pub i: f64, pub j: f64, pub k: f64 }
    impl VQuaternion {
        pub const fn new(i: f64, j: f64, k: f64) -> VQuaternion {
            VQuaternion { i, j, k }
        }
        pub fn norm(&self) -> f64 { VQuaternion::dot(self, self) }
        pub fn unit(&self) -> (f64, VQuaternion) {
            let r = self.norm().sqrt();
            (r, *self / r)
        }
        pub fn exp(&self) -> Quaternion {
            let (r, n) = self.unit();
            Quaternion { x: r.cos(), v: n * r.sin() }
        }
        pub fn dot(&self, rhs: &VQuaternion) -> f64 {
            self.i * rhs.i + self.j * rhs.j + self.k * rhs.k
        }
        pub fn cross(&self, rhs: &VQuaternion) -> VQuaternion {
            VQuaternion::new(
                self.j * rhs.k - self.k * rhs.j,
                self.k * rhs.i - self.i * rhs.k,
                self.i * rhs.j - self.j * rhs.i,
            )
        }
    }
    impl Add for VQuaternion {
        type Output = VQuaternion;
        fn add(self, rhs: VQuaternion) -> VQuaternion {
            VQuaternion::new(self.i + rhs.i, self.j + rhs.j, self.k + rhs.k)
        }
    }
    impl Sub for VQuaternion {
        type Output = VQuaternion;
        fn sub(self, rhs: VQuaternion) -> VQuaternion {
            VQuaternion::new(self.i - rhs.i, self.j - rhs.j, self.k - rhs.k)
        }
    }
    impl Neg for VQuaternion {
        type Output = VQuaternion;
        fn neg(self) -> VQuaternion {
            VQuaternion::new(-self.i, -self.j, -self.k)
        }
    }
    impl Mul<f64> for VQuaternion {
        type Output = VQuaternion;
        fn mul(self, rhs: f64) -> VQuaternion {
            VQuaternion::new(self.i * rhs, self.j * rhs, self.k * rhs)
        }
    }
    impl Mul<VQuaternion> for f64 {
        type Output = VQuaternion;
        fn mul(self, rhs: VQuaternion) -> VQuaternion { rhs * self }
    }
    impl Div<f64> for VQuaternion {
        type Output = VQuaternion;
        fn div(self, rhs: f64) -> VQuaternion { self * rhs.recip() }
    }
}





fn main() {

}
