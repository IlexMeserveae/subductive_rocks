use core::str::Lines;
use crate::maths::quaternions::Quaternion;
use crate::maths::{AxisAngle, QVector};
use std::cmp::min;
use std::collections::HashMap;
use std::num::NonZero;
use std::ops::Neg;
use std::ops::{Add, AddAssign};
use std::str::FromStr;

#[derive(Eq, PartialEq, Hash, Copy, Clone, Debug)]
pub struct PlateId(pub NonZero<u32>);
impl PlateId {
    pub fn force(id: u32) -> PlateId { PlateId(NonZero::new(id).unwrap()) }
}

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
    pub fn start(&self) -> GeoTime { self.start }
    pub fn end(&self) -> GeoTime { self.end }
    pub fn value(&self) -> &T { &self.value }
    pub fn value_mut(&mut self) -> &mut T { &mut self.value }
    pub fn as_ref(&self) -> SeqElement<&T> {
        SeqElement { start: self.start, end: self.end,  value: self.value() }
    }
}
impl<T: Clone> SeqElement<&T> {
    pub fn cloned(self) -> SeqElement<T> {
        SeqElement { start: self.start, end: self.end, value: T::clone(self.value()) }
    }
}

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
    pub fn get_inclusive(&self, time: GeoTime) -> Option<SeqElement<&T>> {
        if time < self.start()? || time > self.end()? { return None; }
        let idx = self.seq.binary_search_by_key(&time, SeqElement::start)
            .unwrap_or_else(|idx| idx - 1);

        (&self.seq[idx]).as_ref().into()
    }
    pub fn get_exclusive(&self, time: GeoTime) -> Option<SeqElement<&T>> {
        if time == self.end()? { return None; }
        self.get_inclusive(time)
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
            let id = split.next()?.parse::<NonZero<u32>>().ok()?;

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
    let id = split.next()?.parse::<NonZero<u32>>().ok()?;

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
impl Default for Instruction {
    fn default() -> Self { Instruction::Absolute(QVector::default()) }
}

#[derive(Clone, Default)]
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
        if self.instructions.contains_key(&id) || seq.follows(id) { return false; }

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
    pub fn get_position(&self, id: PlateId, time: GeoTime) -> Option<Quaternion> {
        self.cache.get(&id)?.get_inclusive(time).map(|elem| elem.value.calculate(time, elem.start))
    }
    fn fetch_inclusive(&self, id: PlateId, time: GeoTime) -> Option<Result<SeqElement<&Cached>, ()>> {
        match self.cache.get(&id) {
            Some(seq) => Ok(seq.get_inclusive(time)?),
            None => Err(()),
        }.into()
    }
    fn fetch_exclusive(&self, id: PlateId, time: GeoTime) -> Option<Result<SeqElement<&Cached>, ()>> {
        match self.cache.get(&id) {
            Some(seq) => Ok(seq.get_exclusive(time)?),
            None => Err(()),
        }.into()
    }

    pub fn cache_one(&mut self, id: PlateId, time: GeoTime) -> Option<bool> {
        if self.cache.get(&id).map_or(false, |seq|
            seq.contains(time)) { return Some(false); }

        let elem = self.instructions.get(&id)?.get_exclusive(time)?;

        let result = match **elem.value() {
            Instruction::Absolute(vel) => {
                match self.fetch_inclusive(id, elem.start())? {
                    Ok(elem2) => {
                        let pos = elem2.value().calculate(elem.start(), elem2.start());
                        SeqElement::new(elem.start(), elem.end(), Cached::new(pos, vel))
                    }
                    Err(()) => {
                        let pos = Quaternion::default();
                        SeqElement::new(elem.start(), elem.end(), Cached::new(pos, vel))
                    },
                }
            }
            Instruction::Relative(id2) => {
                match self.fetch_exclusive(id2, time)? {
                    Ok(elem2) => {
                        let cache = elem2.value();
                        let pos = self.get_position(id, elem.start())
                            .unwrap_or_else(|| Quaternion::ID);

                        let end = min(elem.end(), elem2.end());
                        SeqElement::new(elem.start(), end, Cached::new(pos, cache.vel))
                    },
                    Err(()) => {
                        let pos = self.get_position(id, elem.start())
                            .unwrap_or_else(|| Quaternion::ID);
                        let vel = QVector::default();

                        SeqElement::new(elem.start(), elem.end(), Cached::new(pos, vel))
                    }
                }
            }
        }
            .expect("SeqElement should be valid!");

        let seq = self.cache.entry(id)
            .or_insert_with(|| Sequence::empty());

        seq.push(result).into()
    }
    pub fn cache_many(&mut self, start: GeoTime) -> Option<bool> {
        let mut pairs = self.instructions.iter().map(|(id, seq)| {
            seq.iter().filter(|&e| e.start() >= start)
                .map(|e| (*id, e.start()))
        }).flatten().collect::<Vec<_>>();
        pairs.sort_by_key(|&(_, time)| time);

        pairs.into_iter()
            .inspect(|&p| println!("{:?}", p))
            .map(|(id, time)| self.cache_one(id, time))
            .inspect(|&c| println!("{c:?}"))
            .fold(Some(true), |acc, val| match (acc, val) {
                (Some(a), Some(b)) => Some(a && b),
                _ => None
            })
    }
}