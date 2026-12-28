use crate::logic::{GeoTime, Instruction, PlateId, SeqElement, Sequence};
use crate::maths::AxisAngle;
use std::ops::Neg;
use std::str::{FromStr, Lines};

pub struct SpinParagraph { id: PlateId, seq: Sequence<Instruction> }
impl SpinParagraph {
    pub fn new(id: PlateId, seq: Sequence<Instruction>) -> Option<SpinParagraph> {
        if !seq.valid_with_id(id) { return None; }

        SpinParagraph { id, seq }.into()
    }
    pub fn id(&self) -> PlateId { self.id }
    pub fn seq(&self) -> &Sequence<Instruction> { &self.seq }
    pub fn into_seq(self) -> Sequence<Instruction> { self.seq }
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

    SpinParagraph::new(id, seq)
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

#[cfg(test)]
mod tests {
    use crate::logic::{Instruction, Sequence};
    use crate::logic::parsing::SpinParagraph;
    use crate::logic::tests::sample_para_strs;

    #[test]
    fn test_seq_parsing() {
        let seqs = sample_para_strs()
            .map(str::parse::<SpinParagraph>);

        let results = seqs.each_ref()
            .map(Result::is_ok);

        assert_eq!(results, [true, true, false, true, false, false, true]);
    }
}