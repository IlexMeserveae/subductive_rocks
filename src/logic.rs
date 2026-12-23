use crate::maths::quaternions::Quaternion;
use crate::maths::{AxisAngle, QVector};
use core::str::Lines;
use std::cmp::PartialOrd;
use std::collections::{HashMap, VecDeque};
use std::ops::Neg;
use std::ops::{Add, AddAssign};
use std::str::FromStr;
use BoundType::{Exclusive, Inclusive};
use SeqBound::{End, Start};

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

#[derive(Clone, Default)]
pub struct SeqElement<T> { start: GeoTime, end: GeoTime, value: T }
impl<T> SeqElement<T> {
    pub fn new(start: GeoTime, end: GeoTime, value: T) -> Option<Self> {
        if start >= end { return None; }

        Self { start, end, value }.into()
    }
    pub fn bound(&self, bound: SeqBound) -> GeoTime {
        match bound {
            Start => self.start,
            End => self.end,
        }
    }
    pub fn value(&self) -> &T { &self.value }
    pub fn value_mut(&mut self) -> &mut T { &mut self.value }
    pub fn as_ref(&self) -> SeqElement<&T> {
        SeqElement { start: self.start, end: self.end,  value: self.value() }
    }
    pub fn as_mut(&mut self) -> SeqElement<&mut T> {
        SeqElement { start: self.start, end: self.end, value: self.value_mut() }
    }
}
impl<T: Clone> SeqElement<&T> {
    pub fn cloned(self) -> SeqElement<T> {
        SeqElement { start: self.start, end: self.end, value: T::clone(self.value()) }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SeqBound { Start, End }
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BoundType { Inclusive, Exclusive }

#[derive(Clone)]
pub struct Sequence<T> { seq: Vec<SeqElement<T>> }
impl Sequence<Instruction> {
    pub fn follows(&self, id: PlateId) -> bool {
        self.iter().any(|elem| {
            match elem.value {
                Instruction::Relative(id2) => id == id2,
                _ => false
            }
        })
    }
}
impl<T> Sequence<T> {
    pub fn empty() -> Self { Self { seq: Vec::new() } }
    pub fn new(seq: Vec<SeqElement<T>>) -> Option<Self> {
        let in_order = seq.iter().is_sorted_by(|&a, &b| a.end <= b.start);
        if in_order { Self { seq }.into() } else { None }
    }
    pub fn bound(&self, bound: SeqBound) -> Option<GeoTime> {
        self.seq.first().map(|e| e.bound(bound))
    }
    pub fn contains(&self, upper: BoundType, time: GeoTime) -> bool {
        match (self.bound(Start), self.bound(End)) {
            (Some(start), Some(end)) => match upper {
                Inclusive => start <= time && time <= end,
                Exclusive => start <= time && time < end,
            }
            _ => false
        }
    }
    pub fn bounds(&self, bound: SeqBound) -> VecDeque<GeoTime> {
        self.seq.iter().map(|e| e.bound(bound)).collect()
    }
    pub fn push(&mut self, element: SeqElement<T>) -> bool {
        let end = self.bound(End).unwrap_or_default();
        if end == element.bound(Start) {
            self.seq.push(element);
            true
        }
        else { false }
    }
    pub fn pop(&mut self) -> Option<SeqElement<T>> { self.seq.pop() }
    pub fn get(&self, upper: BoundType, time: GeoTime) -> Option<SeqElement<&T>> {
        if !self.contains(upper, time) { return None; }
        let idx = self.seq.binary_search_by_key(&time, |e| e.bound(Start))
            .unwrap_or_else(|idx| idx - 1);

        (&self.seq[idx]).as_ref().into()
    }

    pub fn get_exactly(&self, bound: SeqBound, time: GeoTime) -> Option<SeqElement<&T>> {
        let idx = self.seq.binary_search_by_key(&time, |e| e.bound(bound)).ok()?;
        self.seq[idx].as_ref().into()
    }
    pub fn get_exactly_mut(&mut self, bound: SeqBound, time: GeoTime) -> Option<SeqElement<&mut T>> {
        let idx = self.seq.binary_search_by_key(&time, |e| e.bound(bound)).ok()?;
        self.seq[idx].as_mut().into()
    }

    pub fn iter(&self) -> impl Iterator<Item = &SeqElement<T>> {
        self.seq.iter()
    }
}

fn parse_signed_f64(s: &str) -> Option<f64> {
    match &s[0..=0] {
        "+" => s[1..].parse::<f64>().ok(),
        "-" => s[1..].parse::<f64>().ok().map(f64::neg),
        _ => None,
    }
}
fn ignore<'a, I: Iterator<Item=&'a str>>(iter: &mut I, pat: &str) -> Option<&'a str> {
    match iter.next()? { s if pat == s => iter.next(), s => Some(s) }
}

fn parse_instruction(str: &str) -> Option<SeqElement<Instruction>> {
    let mut split = str.split_whitespace();

    let start = split.next()?.parse::<GeoTime>().ok()?;

    let end = ignore(&mut split, "to")?.parse::<GeoTime>().ok()?;

    let inst = match split.next()? {
        "rotate" | "r" => {
            let rot = parse_signed_f64(split.next()?)?;

            let inc = ignore(&mut split, "about")?.parse::<f64>().ok()?;

            let azi = parse_signed_f64(split.next()?)?;

            let aa = AxisAngle::from_degrees(inc, azi, rot);
            Instruction::Absolute(aa.to_vector())
        }
        "follow" | "f" => {
            let id = split.next()?.parse::<u32>().ok()?;

            Instruction::Relative(PlateId(id))
        }
        _ => { return None; }
    };

    if let Some(s) = split.next() && !s.starts_with('#') { return None; }

    SeqElement::new(start, end, inst)
}
pub fn parse_sequence(lines: Lines) -> Option<Sequence<Instruction>> {
    let seq = lines.filter(|str| !str.trim().is_empty())
        .map(parse_instruction).collect::<Option<Vec<_>>>()?;

    Sequence::new(seq)?.into()
}
pub fn parse_id(str: &str) -> Option<PlateId> {
    let mut split = str.split(':');
    let id = split.next()?.parse::<u32>().ok()?;

    if !split.next()?.trim()
        .split('#').next()?
        .is_empty() { None } else { PlateId(id).into() }
}
pub fn parse_spin_paragraph(str: &str) -> Option<SpinParagraph> {
    let mut lines = str.lines();
    let id = parse_id(lines.next()?)?;
    let seq = parse_sequence(lines)?;

    if seq.follows(id) { return None; }

    SpinParagraph(id, seq).into()
}

impl FromStr for GeoTime {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(GeoTime::from_kyr(s.parse::<u32>().map_err(|_| ())? * 1000))
    }
}
impl FromStr for SeqElement<Instruction> {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_instruction(s).ok_or(())
    }
}
impl FromStr for Sequence<Instruction> {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_sequence(s.lines()).ok_or(())
    }
}
impl FromStr for PlateId {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_id(s).ok_or(())
    }
}
impl FromStr for SpinParagraph {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_spin_paragraph(s).ok_or(())
    }
}

pub struct SpinParagraph(PlateId, Sequence<Instruction>);

#[derive(Copy, Clone, Debug)]
pub enum Instruction {
    Absolute(QVector),
    Relative(PlateId),
}

impl Instruction {
    pub fn valid_with_id(&self, id: PlateId) -> bool {
        match self {
            Instruction::Absolute(_) => true,
            Instruction::Relative(parent) => id < *parent,
        }
    }
}
impl Default for Instruction {
    fn default() -> Self { Instruction::Absolute(QVector::default()) }
}

#[derive(Clone, Default)]
pub struct Cached { pub pos: Quaternion, pub vel: QVector }
impl Cached {
    pub fn new(pos: Quaternion, vel: QVector) -> Cached {
        Cached { pos, vel }
    }
}
impl SeqElement<&Cached> {
    pub fn calculate(&self, curr: GeoTime) -> Quaternion {
        let pos = self.value.pos;
        let vel = self.value.vel;
        let start = self.start.myr();

        pos * ((curr.myr() - start) * vel).exp()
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
        if seq.iter().any(|elem| !elem.value().valid_with_id(id)) { return false; }

        self.instructions.insert(id, seq);
        true
    }
    pub fn insert_instruction(&mut self, id: PlateId, elem: SeqElement<Instruction>) -> bool {
        if !elem.value().valid_with_id(id) { return false; }

        self.instructions.entry(id)
            .or_insert_with(|| Sequence::empty())
            .push(elem)
    }

    pub fn get_position(&self, id: PlateId, time: GeoTime) -> Option<Quaternion> {
        self.cache.get(&id)?.get(Inclusive, time)
            .map(|elem| elem.calculate(time))
    }
    fn insert_cached(&mut self, id: PlateId, elem: SeqElement<Cached>) -> bool {
        self.cache.entry(id)
            .or_insert_with(|| Sequence::empty())
            .push(elem).into()
    }
    fn time_is_cached(&self, id: PlateId, time: GeoTime) -> bool {
        self.cache.get(&id).map_or(false, |seq|
            seq.contains(Exclusive, time))
    }
    fn cache_relative(&mut self, id: PlateId, start: GeoTime, end: GeoTime,
                      position: Quaternion, parent_id: PlateId) -> Option<bool> {
        self.cache_time(parent_id, start)?;

        let parent_elem_cached = self.cache
            .get(&parent_id).expect("Already cached!")
            .get(Exclusive, start).expect("Already cached!");

        let parent_end = parent_elem_cached.bound(End);

        let velocity = parent_elem_cached.value().vel;
        let cached = Cached::new(position, velocity);
        let elem_cached = SeqElement::new(start, end, cached)?;
        let r1 = self.insert_cached(id, elem_cached.clone());

        if parent_end < end {
            let position = elem_cached.as_ref().calculate(start);
            let start = parent_end;
            let r2 = self.cache_relative(
                id, start, end, position, parent_id)?;

            (r1 && r2).into()
        }
        else { r1.into() }
    }
    pub fn cache_elem(&mut self, id: PlateId, elem: SeqElement<Instruction>) -> Option<bool> {
        if !self.time_is_cached(id, elem.bound(Start)) { return false.into(); }

        let start = elem.bound(Start);
        let end = elem.bound(End);
        let position = self.get_position(id, start)
            .unwrap_or_default();

        match *elem.value() {
            Instruction::Relative(parent_id) =>
                self.cache_relative(id, start, end, position, parent_id),

            Instruction::Absolute(velocity) => {
                let cached = Cached::new(position, velocity);
                let cached_elem = SeqElement::new(start, end, cached)
                    .expect("Start should come before end!!");

                self.insert_cached(id, cached_elem).into()
            }
        }
    }
    pub fn cache_time(&mut self, id: PlateId, time: GeoTime) -> Option<bool> {
        if self.time_is_cached(id, time) { return false.into(); }

        let elem = self.instructions.get(&id)?.get(Exclusive, time)?;
        self.cache_elem(id, elem.cloned())
    }
    pub fn cache_many_instructions(&mut self, start: GeoTime) -> Option<bool> {
        let mut seq_elements = self.instructions.iter()
           .map(|(id, seq)| seq.iter().map(|elem| (*id, elem.clone())))
           .flatten()
           .filter(|(_, elem)| elem.bound(Start) < start)
           .collect::<Vec<_>>();

        seq_elements.sort_by_key(|(_, elem)| elem.bound(Start));

        let mut result = true;
        for (id, elem) in seq_elements {
            result &= self.cache_elem(id, elem)?
        };

        result.into()
    }
}