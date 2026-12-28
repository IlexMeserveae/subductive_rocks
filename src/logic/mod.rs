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
    use crate::logic::parsing::SpinParagraph;
    use super::*;

    pub(super) fn sample_para_strs() -> [&'static str; 7] {
        [
            "100:
                0000 0100 r -0.15 043 +025
                0100 0200 r -0.21 055 +019
                0200 0300 r +0.04 010 -177",
            "200:
                0000 0200 follow 100
                0200 0400 rotate +0.13 085 -062",
            "300:
                0000 0200 f 100
                0100 0300 r +0.13 085 -062",
            "400:
                0100 to 0200 r -0.20 063 +125",
            "500:
                0000 to 0100 rotate -0.20 about 063 +125
                0100 to 0300 follow 500 ",
            "600:
                0000 to 0300 follow 900",
            "200:
                0500 0600 follow 100",
        ]
    }

    pub(super) fn sample_paras() -> [SpinParagraph; 4] {
        const ERR_MSG: &'static str = "Should be tested in parsing.rs!";
        let strs = sample_para_strs();

        [0, 1, 3, 6]
            .map(|idx| strs[idx].parse().expect(ERR_MSG))
    }
}