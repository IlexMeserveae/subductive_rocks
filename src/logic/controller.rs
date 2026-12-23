use crate::logic::BoundType::{Exclusive, Inclusive};
use crate::logic::SeqBound::{End, Start};
use crate::logic::{Cached, GeoTime, Instruction, PlateId, SeqElement, Sequence};
use crate::maths::quaternions::Quaternion;
use std::collections::HashMap;

impl SeqElement<&Cached> {
    pub fn calculate(&self, curr: GeoTime) -> Quaternion {
        let pos = self.value().pos;
        let vel = self.value().vel;
        let start = self.bound(Start).myr();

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
