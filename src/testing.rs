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


    //noinspection RsAssertEqual
    #[test]
    fn test_controller() {
        let mut controller = Controller::new();

        let seq1 = "\
        0000 0100 r -0.15 043 +025
        0100 0200 r -0.21 055 +019
        0200 0300 r +0.04 010 -177
        ".parse::<Sequence<Instruction>>();
        let seq2 = "\
        0000 0200 f 100
        0200 0300 r +0.13 085 -062
        ".parse::<Sequence<Instruction>>();
        let seq3 = "\
        0000 0200 f 100
        0100 0300 r +0.13 085 -062
        ".parse::<Sequence<Instruction>>();
        let seq4 = "\
        0000 0100 r -0.20 063 +125
        0100 0300 f 200
        ".parse::<Sequence<Instruction>>();
        let seq5 = "\
        0000 0100 r -0.20 063 +125
        0100 0300 f 500
        ".parse::<Sequence<Instruction>>();
        let seq6 = seq2.clone();

        assert!(seq1.is_ok());
        assert!(seq2.is_ok());
        assert!(seq3.is_err());
        assert!(seq4.is_ok());
        assert!(seq5.is_ok());

        let r1 = controller.insert_seq(PlateId::force(100), seq1.unwrap());
        let r2 = controller.insert_seq(PlateId::force(200), seq2.unwrap());
        let r4 = controller.insert_seq(PlateId::force(400), seq4.unwrap());
        let r5 = controller.insert_seq(PlateId::force(500), seq5.unwrap());
        let r6 = controller.insert_seq(PlateId::force(200), seq6.unwrap());

        assert!(r1 == true);
        assert!(r2 == true);
        assert!(r4 == true);
        assert!(r5 == false);
        assert!(r6 == false);
    }
}
