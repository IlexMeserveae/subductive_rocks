use crate::maths::quaternions::Quaternion;
use crate::maths::QVector;
use std::cmp::min;
use std::collections::HashMap;
use std::ops::{Add, AddAssign};

#[derive(Eq, PartialEq, Hash, Copy, Clone, Debug)]
pub struct PlateId(u32);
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

pub struct SeqElement<T> { start: GeoTime, end: GeoTime, value: T }
impl<T> SeqElement<T> {
    pub fn new(start: GeoTime, end: GeoTime, value: T) -> Option<Self> {
        if start >= end { return None; }

        Self { start, end, value }.into()
    }
    pub fn start(&self) -> GeoTime { self.start }
    pub fn end(&self) -> GeoTime { self.end }
    pub fn value(&self) -> &T { &self.value }
    pub fn value_mut(&mut self) -> &mut T { &mut self.value }
    pub fn as_ref(&self) -> SeqElement<&T> {
        SeqElement { start: self.start, end: self.end,  value: self.value() }
    }
}

pub struct Sequence<T> { seq: Vec<SeqElement<T>> }
impl<T> Sequence<T> {
    pub fn empty() -> Self { Self { seq: Vec::new() } }
    pub fn new(seq: Vec<SeqElement<T>>) -> Option<Self> {
        let in_order = seq.iter().is_sorted_by(|&a, &b| a.end <= b.start);
        if in_order { Self { seq }.into() } else { None }
    }
    pub fn start(&self) -> Option<GeoTime> { self.seq.first().map(SeqElement::start) }
    pub fn end(&self) -> Option<GeoTime> { self.seq.last().map(SeqElement::end) }
    pub fn contains(&self, time: GeoTime) -> bool {
        let l = if let Some(start) = self.start() { start <= time } else { false };
        let u = if let Some(end) = self.end() { time < end } else { false };
        l && u
    }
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
    pub fn get_exactly(&self, time: GeoTime) -> Option<&T> {
        let idx = self.seq.binary_search_by_key(&time, SeqElement::start).ok()?;
        self.seq[idx].value().into()
    }
    pub fn get_exactly_mut(&mut self, time: GeoTime) -> Option<&mut T> {
        let idx = self.seq.binary_search_by_key(&time, SeqElement::start).ok()?;
        self.seq[idx].value_mut().into()
    }
    pub fn iter(&self) -> impl Iterator<Item = &SeqElement<T>> {
        self.seq.iter()
    }
}


pub enum Instruction {
    Absolute(QVector),
    Relative(Quaternion, PlateId),
}
pub struct Cached { pub pos: Quaternion, pub vel: QVector }
impl Cached {
    pub fn new(pos: Quaternion, vel: QVector) -> Cached {
        Cached { pos, vel }
    }
    pub fn calculate(&self, curr: GeoTime, start: GeoTime) -> Quaternion {
        self.pos * ((curr.myr() - start.myr()) * self.vel).exp()
    }
}

pub struct Controller {
    instructions: HashMap<PlateId, Sequence<Instruction>>,
    cache: HashMap<PlateId, Sequence<Cached>>,
}
impl Controller {
    pub fn new() -> Self { Self { instructions: HashMap::new(), cache: HashMap::new() } }
    pub fn insert_seq(&mut self, id: PlateId, seq: Sequence<Instruction>) -> bool {
        if self.instructions.contains_key(&id) { return false; }

        self.instructions.insert(id, seq);
        true
    }
    pub fn insert_instruction(&mut self, id: PlateId, inst: SeqElement<Instruction>) -> bool {
        self.instructions.entry(id).or_insert_with(|| Sequence::empty()).push(inst)
    }
    pub fn get_instructions(&self, id: PlateId) -> Option<&Sequence<Instruction>> {
        self.instructions.get(&id)
    }
    pub fn get_instructions_mut(&mut self, id: PlateId) -> Option<&mut Sequence<Instruction>> {
        self.instructions.get_mut(&id)
    }
    pub fn get_cache(&self, id: PlateId) -> Option<&Sequence<Cached>> {
        self.cache.get(&id)
    }
    pub fn get_cache_mut(&mut self, id: PlateId) -> Option<&mut Sequence<Cached>> {
        self.cache.get_mut(&id)
    }
    pub fn get_entry(&self, id: PlateId, time: GeoTime) -> Option<SeqElement<&Cached>> {
        self.cache.get(&id)?.get(time)
    }
    pub fn get_position(&self, id: PlateId, time: GeoTime) -> Option<Quaternion> {
        self.cache.get(&id)?.get(time).map(|elem| elem.value.calculate(time, elem.start))
    }
    pub fn cache_one(&mut self, id: PlateId, time: GeoTime) -> Option<bool> {
        if self.cache.get(&id).map_or(false, |seq|
            !seq.contains(time)) { return Some(false); }

        let elem1 = self.instructions.get(&id)?.get(time)?;
        let result = match **elem1.value() {
            Instruction::Absolute(vel) => {
                let elem2 = self.cache.get(&id)?.get(time)?;
                let cache = elem2.value();
                let pos = cache.calculate(elem1.start(), elem2.start());

                SeqElement::new(elem1.start(), elem1.end(), Cached::new(pos, vel))
            }
            Instruction::Relative(pos, id) => {
                let elem2 = self.cache.get(&id)?.get(time)?;
                let cache = elem2.value();
                let pos = cache.calculate(elem1.start(), elem2.start()) * pos;

                let end = min(elem1.end(), elem2.end());
                SeqElement::new(elem1.start(), end, Cached::new(pos, cache.vel))
            }
        }
            .expect("SeqElement should be valid!");

        self.cache.entry(id)
            .or_insert_with(|| Sequence::empty())
            .push(result).into()
    }
    pub fn cache_many(&mut self, start: GeoTime) -> Option<bool> {
        let mut pairs = self.instructions.iter().map(|(id, seq)| {
            seq.iter().filter(|&e| e.start() >= start)
                .map(|e| (*id, e.start()))
        }).flatten().collect::<Vec<_>>();
        pairs.sort_by_key(|&(_, time)| time);
        
        pairs.into_iter()
            .map(|(id, time)| self.cache_one(id, time))
            .fold(Some(true), |acc, val| match (acc, val) {
                (Some(a), Some(b)) => Some(a && b),
                _ => None
            })
    }
}