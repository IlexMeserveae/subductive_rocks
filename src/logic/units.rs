use std::ops::{Add, AddAssign};
#[derive(Eq, PartialEq, PartialOrd, Ord, Hash, Copy, Clone, Debug)]
pub struct PlateId(pub u32);

#[derive(Default, Ord, PartialOrd, Eq, PartialEq, Copy, Clone, Debug)]
pub struct GeoTime { kyr: u32 }
impl GeoTime {
    pub const fn zero() -> GeoTime { GeoTime { kyr: 0} }
    pub const fn from_kyr(kyr: u32) -> GeoTime { GeoTime { kyr } }
    pub const fn kyr(&self) -> u32 { self.kyr }
    pub fn myr(&self) -> f64 { self.kyr as f64 * 0.001 }
}
impl AddAssign for GeoTime {
    fn add_assign(&mut self, rhs: Self) { self.kyr += rhs.kyr }
}
impl Add for GeoTime {
    type Output = GeoTime;
    fn add(mut self, rhs: Self) -> GeoTime { self += rhs; self }
}
