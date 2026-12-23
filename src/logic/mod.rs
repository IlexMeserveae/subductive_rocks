use crate::maths::quaternions::Quaternion;
use SeqBound::Start;

pub mod units;
pub use units::{GeoTime, PlateId};

pub mod instruction;
pub use instruction::{Cached, Instruction};

pub mod sequence;
pub use sequence::{BoundType, SeqBound, SeqElement, Sequence};

pub mod controller;
pub use controller::Controller;

pub mod parsing;

#[cfg(test)]
mod tests {
    use crate::logic::*;

    fn test_seq_parsing() -> [Sequence<Instruction>; 4] {
        let seq1 = "\
    0000 0100 r -0.15 043 +025
    0100 0200 r -0.21 055 +019
    0200 0300 r +0.04 010 -177
    ".parse::<Sequence<Instruction>>();
        let seq2 = "\
    0000 0200 follow 100
    0200 0300 rotate +0.13 085 -062
    ".parse::<Sequence<Instruction>>();
        let seq3 = "\
    0000 0200 f 100
    0100 0300 r +0.13 085 -062
    ".parse::<Sequence<Instruction>>();
        let seq4 = "\
    0100 to 0200 r -0.20 063 +125
    0200 to 0300 f 200
    ".parse::<Sequence<Instruction>>();
        let seq5 = "\
    0000 to 0100 rotate -0.20 about 063 +125
    0100 to 0300 follow 400
    ".parse::<Sequence<Instruction>>();

        assert!(seq1.is_ok());
        assert!(seq2.is_ok());
        assert!(seq3.is_err());
        assert!(seq4.is_ok());
        assert!(seq5.is_ok());

        [seq1, seq2, seq4, seq5].map(|x| x.unwrap())
    }


    fn test_insert_seq() -> Controller {
        let mut controller = Controller::new();

        let seq = test_seq_parsing();

        let r1 = controller.insert_seq(PlateId(100), seq[0].clone());
        let r2 = controller.insert_seq(PlateId(200), seq[1].clone());
        let r3 = controller.insert_seq(PlateId(300), seq[2].clone());
        let r4 = controller.insert_seq(PlateId(400), seq[3].clone());
        let r5 = controller.insert_seq(PlateId(200), seq[1].clone());

        assert_eq!(r1, true);
        assert_eq!(r2, true);
        assert_eq!(r3, true);
        assert_eq!(r4, false);
        assert_eq!(r5, false);

        controller
    }


    fn test_insert_inst() -> Controller {
        let mut controller = test_insert_seq();

        let i1 = "0300 0400 r +0.11 013 +165"
            .parse::<SeqElement<Instruction>>();
        let i2 = "0300 0400 f 0100"
            .parse::<SeqElement<Instruction>>();
        let i3 = "0000 0100 f 0100".
            parse::<SeqElement<Instruction>>();

        assert!(i1.is_ok());
        assert!(i2.is_ok());
        assert!(i3.is_ok());

        let r1 = controller.insert_instruction(PlateId(100), i1.unwrap());
        let r2 = controller.insert_instruction(PlateId(200), i2.unwrap());
        let r3 = controller.insert_instruction(PlateId(300), i3.unwrap());

        assert_eq!(r1, true);
        assert_eq!(r2, true);
        assert_eq!(r3, false);

        controller
    }

    #[test]
    fn test_cache() {
        let mut controller = test_insert_inst();

        let result = controller.cache_many_instructions(GeoTime::zero());

        assert_eq!(result, Some(true));
    }
}