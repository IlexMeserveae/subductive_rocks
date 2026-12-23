use crate::logic::PlateId;
use crate::maths::quaternions::Quaternion;
use crate::maths::QVector;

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
