pub(crate) mod maths;
pub(crate) mod logic;

#[cfg(test)]
mod testing;

fn main() {
    #[cfg(feature = "benchmarking")]
    { benchmarking::benchmark_rotation_algos(); return; }

    // Program stuff
}

#[cfg(feature = "benchmarking")]
mod benchmarking {
    use crate::maths::quaternions::Quaternion;
    use crate::maths::QVector;
    use rand_core::{Rng, SeedableRng};
    use rand_xorshift::XorShiftRng;
    use std::array;
    use std::time::Instant;

    fn rng_f64(rng: &mut XorShiftRng) -> f64 {
        let x = rng.next_u32() as f64;
        x / 1_000_000_000.0
    }
    fn rng_qvector(rng: &mut XorShiftRng) -> QVector {
        let i = rng_f64(rng);
        let j = rng_f64(rng);
        let k = rng_f64(rng);
        QVector::new(i, j, k)
    }

    fn empty<T: Default, const N: usize>() -> [T; N] { array::from_fn(|_| Default::default()) }
    pub fn benchmark_rotation_algos() {
        const P: usize = 100;
        const V: usize = 5;

        let mut points = empty::<QVector, P>();
        let mut vecs = empty::<QVector, V>();

        let mut results1 = empty::<QVector, P>();
        let mut results2 = empty::<QVector, P>();
        let mut results3 = empty::<QVector, P>();

        let mut rng = XorShiftRng::seed_from_u64(165201);

        for i in 0..V { vecs[i] = rng_qvector(&mut rng); }
        for j in 0..P { points[j] = rng_qvector(&mut rng); }

        let i1 = Instant::now();
        for i in 0..P {
            let mut p = points[i];
            for j in 0..V {
                let v = vecs[j];
                p = v._conjugation(&p);
            }
            results1[i] = p;
        }
        let d1 = i1.elapsed();

        let i2 = Instant::now();
        let mut q = Quaternion::pair(1.0, QVector::default());
        for j in 0..V {
            q = vecs[j].exp() * q;
        }
        for i in 0..P {
            let p = points[i].to_quaternion();
            results2[i] = (q * p * q.inverse()).v
        }
        let d2 = i2.elapsed();

        let i3 = Instant::now();
        let mut q = Quaternion::pair(1.0, QVector::default());
        for j in 0..V {
            q = vecs[j].exp() * q;
        }
        for i in 0..P {
            results3[i] = points[i].rotate_by(q);
        }
        let d3 = i3.elapsed();

        println!("Vecs:");
        for i in 0..V {
            println!("V[{i}] = {:20}", vecs[i]);
        }
        println!("\n");
        println!("Points:");
        for i in 0..P {
            println!("P[{i}] = {:20}", points[i]);
        }
        println!("\n");
        println!("Method 1:");
        for i in 0..P {
            println!(" => {:20}", results1[i]);
        }
        println!("\n");
        println!("Method 2:");
        for i in 0..P {
            println!(" => {:20}", results2[i]);
        }
        println!("\n");
        println!("Method 3:");
        for i in 0..P {
            println!(" => {:20}", results3[i]);
        }
        println!("\n");
        println!("Method 1: {}ns", d1.as_nanos());
        println!("Direct QVector computation\n");
        println!("Method 2: {}ns", d2.as_nanos());
        println!("Basic Quaternion computation\n");
        println!("Method 3: {}ns", d3.as_nanos());
        println!("Optimised Quaternion computation\n");
    }
}
