use crate::maths::QVector;
use std::collections::HashMap;
use std::ops::{Add, AddAssign};

#[derive(Eq, PartialEq, Hash, Copy, Clone, Debug)]
struct PlateId(u32);
#[derive(Default, Ord, PartialOrd, Eq, PartialEq, Copy, Clone, Debug)]
struct GeoTime { kyr: u32 }
impl GeoTime {
    pub const fn zero() -> GeoTime { GeoTime { kyr: 0} }
    pub const fn from_kyr(kyr: u32) -> GeoTime { GeoTime { kyr } }
    pub const fn kyr(&self) -> u32 { self.kyr }
}
impl AddAssign for GeoTime {
    fn add_assign(&mut self, rhs: Self) { self.kyr += rhs.kyr }
}
impl Add for GeoTime {
    type Output = GeoTime;
    fn add(mut self, rhs: Self) -> GeoTime { self += rhs; self }
}

struct SeqElement<T> { start: GeoTime, end: GeoTime, value: T }
impl<T> SeqElement<T> {
    pub fn new(start: GeoTime, end: GeoTime, value: T) -> Option<Self> {
        if start >= end { return None; }

        Self { start, end, value }.into()
    }
    pub fn start(&self) -> GeoTime { self.start }
    pub fn end(&self) -> GeoTime { self.end }
    pub fn value(&self) -> &T { &self.value }

    pub fn as_ref(&self) -> SeqElement<&T> {
        SeqElement { start: self.start, end: self.end,  value: self.value() }
    }
}

struct Sequence<T> { seq: Vec<SeqElement<T>> }
impl<T> Sequence<T> {
    pub fn new(seq: Vec<SeqElement<T>>) -> Option<Self> {
        let in_order = seq.iter().is_sorted_by(|&a, &b| a.end <= b.start);
        if in_order { Self { seq }.into() } else { None }
    }
    pub fn start(&self) -> Option<GeoTime> { self.seq.first().map(SeqElement::start) }
    pub fn end(&self) -> Option<GeoTime> { self.seq.last().map(SeqElement::end) }
    pub fn push(&mut self, element: SeqElement<T>) -> bool {
        if let Some(end) = self.end() && element.start != end { return false; }

        self.seq.push(element);
        true
    }
    pub fn pop(&mut self) -> Option<SeqElement<T>> { self.seq.pop() }
    pub fn get(&self, time: GeoTime) -> Option<SeqElement<&T>> {
        if time < self.start()? || time >= self.end()? { return None; }
        let idx = self.seq.binary_search_by_key(&time, SeqElement::start)
            .unwrap_or_else(|idx| idx - 1);

        (&self.seq[idx]).as_ref().into()
    }
}


// Constant position relative to another Id
struct RelativeInstruction { relative: QVector, parent: PlateId }

// Movement with respect to the Globe
struct AbsoluteInstruction { rotation: QVector }

enum Instruction {
    Relative(RelativeInstruction),
    Absolute(AbsoluteInstruction),
}
struct CacheEntry { initial: QVector, rotation: QVector }

struct Controller {
    instructions: HashMap<PlateId, Sequence<Instruction>>,
    cache: HashMap<PlateId, Sequence<CacheEntry>>,
}

