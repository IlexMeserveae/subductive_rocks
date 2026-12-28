use crate::logic::{GeoTime, Instruction, PlateId};
use std::collections::VecDeque;
use BoundType::{Exclusive, Inclusive};
use SeqBound::{End, Start};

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
        match bound {
            Start => self.seq.first(),
            End => self.seq.last(),
        }?
            .bound(bound).into()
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
        if let Some(end) = self.bound(End) &&
            end != element.bound(Start) { return false }

            self.seq.push(element);
            true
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
