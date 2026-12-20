mod test_maths {
    pub use crate::maths::*;

    fn eq_f64(dp: usize, a: f64, b: f64) -> bool {
        (a - b).abs() < 10_f64.powi(-(dp as i32))
    }
    fn assert_f64(dp: usize, a: f64, b: f64) {
        if eq_f64(dp, a, b) { return; }

        panic!("Assertion failed: {a:.dp$} != {b:.dp$}");
    }
    fn eq_vec(dp: usize, u: QVector, v: QVector) -> bool {
        eq_f64(dp, u.i, v.i) && eq_f64(dp, u.j, v.j) && eq_f64(dp, u.k, v.k)
    }
    fn assert_vec(dp: usize, u: QVector, v: QVector) {
        if eq_vec(dp, u, v) { return; }

        panic!("Assertion failed: {u:.dp$} != {v:.dp$}");
    }


    mod test_radians {
        use super::*;
        use crate::maths::radians::normalise;

        #[test]
        fn test_normalise() {
            const TAU6: f64 = std::f64::consts::TAU * 6_f64.recip();

            let tests = vec![
                (-6.0 * TAU6,  0.0 * TAU6),
                (-5.0 * TAU6,  1.0 * TAU6),
                (-4.0 * TAU6,  2.0 * TAU6),
                (-3.0 * TAU6,  3.0 * TAU6),
                (-2.0 * TAU6, -2.0 * TAU6),
                (-1.0 * TAU6, -1.0 * TAU6),
                ( 0.0 * TAU6,  0.0 * TAU6),
                ( 1.0 * TAU6,  1.0 * TAU6),
                ( 2.0 * TAU6,  2.0 * TAU6),
                ( 3.0 * TAU6,  3.0 * TAU6),
                ( 4.0 * TAU6, -2.0 * TAU6),
                ( 5.0 * TAU6, -1.0 * TAU6),
                ( 6.0 * TAU6,  0.0 * TAU6),

                (2.234, 2.234),
                (1241094225.0, -1.5610263347626)
            ];

            for (value, target) in tests.into_iter() {
                assert_f64(6, normalise(value), target)
            }
        }
    }
    mod test_axis_angle {
        use super::*;
        use std::f64::consts::SQRT_2;

        #[test]
        fn test_to_vector() {
            let inc = Radians::from_degrees(90.0);
            let azi = Radians::from_degrees(-90.0);
            let rot = Radians::from_degrees(45.0);
            let aa = AxisAngle::new(inc, azi, rot);

            let vec = aa.to_vector();
            let point = QVector::new(10.4, -33.2, 5.5);
            const FACTOR: f64 = 0.5 * SQRT_2;
            let target = QVector::new(
                FACTOR * 10.4 - FACTOR * 5.5,
                -33.2,
                FACTOR * 5.5 + FACTOR * 10.4);

            assert_vec(6, vec._conjugation(&point), target);
        }
    }
    mod test_quaternions {
        use super::*;

        #[test]
        fn test_unit() {
            let vecs = vec![
                QVector::new(1.0, 2.0, 3.0),
                QVector::new(-3.5, 21.0, 10.5),
                QVector::new(239.14, -0.1, -47.9),
                QVector::new(0.0, 0.0, -0.3),
            ];

            let norms = vec![
                14.0,
                563.5,
                59482.3596,
                0.09,
            ];

            for (vec, norm) in vecs.into_iter().zip(norms.into_iter()) {
                let len = f64::sqrt(norm);
                let (r, u) = vec.unit();

                assert_f64(6, r, len);
                assert_vec(6, u, vec / len);
            }
        }
    }
}

mod test_logic {
    use std::collections::HashMap;
    pub use crate::logic::*;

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

        let r1 = controller.insert_seq(PlateId::force(100), seq[0].clone());
        let r2 = controller.insert_seq(PlateId::force(200), seq[1].clone());
        let r3 = controller.insert_seq(PlateId::force(300), seq[2].clone());
        let r4 = controller.insert_seq(PlateId::force(400), seq[3].clone());
        let r5 = controller.insert_seq(PlateId::force(200), seq[1].clone());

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

        let r1 = controller.insert_instruction(PlateId::force(100), i1.unwrap());
        let r2 = controller.insert_instruction(PlateId::force(200), i2.unwrap());
        let r3 = controller.insert_instruction(PlateId::force(300), i3.unwrap());

        assert_eq!(r1, true);
        assert_eq!(r2, true);
        assert_eq!(r3, false);

        controller
    }

    #[test]
    fn test_cache() {
        let mut controller = test_insert_inst();

        let result = controller.cache_many(GeoTime::zero());

        assert_eq!(result, Some(true));
    }
}
