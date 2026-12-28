use std::cmp::min;
use crate::logic::BoundType::{Exclusive, Inclusive};
use crate::logic::SeqBound::{End, Start};
use crate::logic::{BoundType, Cached, GeoTime, Instruction, PlateId, SeqBound, SeqElement, Sequence};
use crate::maths::quaternions::Quaternion;
use std::collections::HashMap;
use crate::logic::parsing::SpinParagraph;

impl SeqElement<&Cached> {
    pub fn calculate(&self, curr: GeoTime) -> Quaternion {
        let pos = self.value().pos;
        let vel = self.value().vel;
        let start = self.bound(Start).myr();

        pos * ((curr.myr() - start) * vel).exp()
    }
}
impl Sequence<Instruction> {
    pub fn valid_with_id(&self, id: PlateId) -> bool {
        self.iter().all(|elem| 
            elem.value().valid_with_id(id))
    }
}

pub struct Controller {
    instructions: HashMap<PlateId, Sequence<Instruction>>,
    cache: HashMap<PlateId, Sequence<Cached>>,
}
impl Controller {
    pub fn new() -> Self { Self { instructions: HashMap::new(), cache: HashMap::new() } }
    pub fn insert_para(&mut self, para: SpinParagraph) -> bool {
        if self.instructions.contains_key(&para.id()) { return false; }

        self.instructions.insert(para.id(), para.into_seq());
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
    fn is_cached(&self, upper: BoundType, id: PlateId, time: GeoTime) -> bool {
        self.cache.get(&id).map_or(false, |seq|
            seq.contains(upper, time))
    }
    fn cache_relative(&mut self, id: PlateId, start: GeoTime, end: GeoTime,
                      position: Quaternion, parent_id: PlateId) -> Option<bool> {

        let parent_elem_cached = self.cache
            .get(&parent_id)?
            .get(Exclusive, start)?;

        let parent_end = parent_elem_cached.bound(End);

        let velocity = parent_elem_cached.value().vel;
        let cached = Cached::new(position, velocity);

        if parent_end < end {
            let elem_cached = SeqElement::new(start, parent_end, cached)?;
            let position2 = elem_cached.as_ref().calculate(start);
            let start2 = parent_end;

            let r1 = self.insert_cached(id, elem_cached);
            let r2 = self.cache_relative(id, start2, end, position2, parent_id)?;

            (r1 && r2).into()
        }
        else {
            let elem_cached = SeqElement::new(start, end, cached)?;
            let r1 = self.insert_cached(id, elem_cached);
            r1.into()
        }
    }
    pub fn cache_elem(&mut self, id: PlateId, elem: SeqElement<Instruction>) -> Option<bool> {
        let start = elem.bound(Start);
        let end = elem.bound(End);

        let cached_prev = self.is_cached(Inclusive, id, start);
        let cached_this = self.is_cached(Exclusive, id, start);
        let cached_none = self.cache.get(&id).is_none();

        if cached_this { return Some(false) ; }
        if !cached_prev && !cached_none { return None }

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
   /* pub fn cache_time(&mut self, id: PlateId, time: GeoTime) -> Option<bool> {
        if self.is_cached(Exclusive, id, time) { return false.into(); }

        let elem = self.instructions.get(&id)?.get(Exclusive, time)?;
        self.cache_elem(id, elem.cloned())
    }*/
    pub fn cache_many_instructions(&mut self, initial_time: GeoTime) -> Option<bool> {
        let mut ids = self.instructions.keys().copied().collect::<Vec<_>>();
        ids.sort();

        let mut result = true;
        for id in ids {
            let seq = self.instructions.get(&id)
                .expect("Key obtained from the hashmap.");
            let elems = seq.iter().filter(|elem| elem.bound(End) >= initial_time)
                .cloned().collect::<Vec<_>>();

            for elem in elems {
                result &= self.cache_elem(id, elem)?;
            }
        }

        /*
        let mut seq_elements = self.instructions.iter()
            .map(|(id, seq)| seq.iter().map(|elem| (*id, elem.clone())))
            .flatten()
            .filter(|(_, elem)| elem.bound(Start) >= initial_time)
            .collect::<Vec<_>>();

        seq_elements.sort_by_key(|&(id, elem)| (id, elem.bound(Start)));

        for (id, elem) in seq_elements.clone() {
            println!("{id:?} {:?}", elem.bound(Start));
        }

        let mut result = true;
        for (id, elem) in seq_elements {
            result &= self.cache_elem(id, elem)?
        };
        */

        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use std::fs::write;
    use std::io::stderr;
    use crate::logic::{GeoTime, Instruction, PlateId, SeqElement};
    use crate::logic::BoundType::Exclusive;
    use super::Controller;
    use crate::logic::tests::sample_paras;

    #[test]
    fn test_insert_para() {
        let mut controller = Controller::new();

        let results = sample_paras().map(|p| 
            controller.insert_para(p));
        
        assert_eq!(results, [true, true, true, false]);
    }
    
    #[test]
    fn test_insert_inst() {
        let mut controller = Controller::new();
        for para in sample_paras() { controller.insert_para(para); }

        let tests = [
            (100, "0300 0400 r +0.11 013 +165", true),    
            (100, "0600 0700 r +0.11 013 +165", false),     // creates a gap in the timeline
            (200, "0400 0600 f 0100", true),
            (300, "0300 0400 f 0300", false),               // follows an equal id
            (300, "0300 0400 f 0400", false),               // follows a higher id
            (300, "0200 0400 f 0100", true),              
            (400, "0100 0200 f 0100", false),               // overlaps with existing instruction
            (400, "0000 0100 f 0100", false),               // precedes existing instruction
            (400, "0200 0300 f 0100", true),              
        ];

        _ = tests.map(|(id, str, expected)| {
            let inst = str.parse().expect("These should be parseable!");

            let result =controller.insert_instruction(PlateId(id), inst);
            if result != expected {
                panic!("\n\
                Failed test!\n\
                Expected: {expected}, got: {result}.\n\
                id = {id}\n\
                str = {str}\n\
                ");
            }
        });
    }
    
    #[test]
    fn test_cache() {
        let mut controller = Controller::new();
        for para in sample_paras() { controller.insert_para(para); }

        let result = controller.cache_many_instructions(GeoTime::zero());

        assert_eq!(result, Some(true));
        
        let tests = [
            (100, 000_000, true),
            (100, 149_803, true),
            (100, 299_999, true),
            (100, 300_000, false),      // exclusive upper bound
            (100, 792_150, false),      // after instructions end
            (200, 000_000, true),
            (200, 399_999, true),
            (200, 400_000, false),      // exclusive upper bound
            (300, 000_000, false),      // no instructions 
            (300, 823_741, false),      // no instructions 
            (400, 000_000, false),      // before instructions start
            (400, 099_999, false),      // before instructions start
            (400, 100_000, true),
            (400, 199_999, true),
            (400, 200_000, false),      // exclusive upper bound
            (500, 000_000, false),      // no instructions 
            (500, 238_906, false),      // no instructions 
        ];
        
        _ = tests.map(|(id, kyr, expected)| {
            let time = GeoTime::from_kyr(kyr);
            
            let result = controller.is_cached(Exclusive, PlateId(id), time);
            if result != expected {
                panic!("\n\
                Failed test!\n\
                Expected: {expected}, got: {result}.\n\
                id = {id}\n\
                kyr = {kyr}\n\
                ");
            }
        });
    }
}
