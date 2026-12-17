//! Deterministic retrieval toy. Positive, bounded integer ages only.
fn retrieve(candidates: &[(&[u32], u32)], threshold: f64) -> Option<(usize, f64)> {
    let mut best = f64::NEG_INFINITY;
    let mut winner = None;
    for (i, &(ages, mismatches)) in candidates.iter().enumerate() {
        let base: f64 = ages.iter().map(|&a| 1.0 / f64::from(a).sqrt()).sum();
        let score = base.ln() - f64::from(mismatches) * 0.5;
        if score > best {
            best = score;
            winner = Some(i);
        }
    }
    winner.filter(|_| best >= threshold).map(|i| (i, (-best).exp()))
}

fn test() {
    let mut n = 0;
    for a in 1..=8 {
        for b in 1..=8 {
            for m in 0..4 {
                for t in [-3.0_f64, -1.0, 0.0, 1.0] {
                    let result = retrieve(&[(&[a, a], m), (&[b, b], 0)], t);
                    let weights = [2.0 * f64::from(a).powf(-0.5) * (-0.5 * f64::from(m)).exp(),
                                   2.0 * f64::from(b).powf(-0.5)];
                    let i = usize::from(weights[1] > weights[0]);
                    if weights[i] < t.exp() {
                        assert!(result.is_none());
                    } else {
                        let (j, latency) = result.unwrap();
                        assert_eq!(j, i);
                        assert!((latency * weights[i] - 1.0).abs() < 1e-12);
                    }
                    n += 1;
                }
            }
        }
    }
    assert!(retrieve(&[], 0.0).is_none());
    assert_eq!(retrieve(&[(&[1], 0)], 0.0), Some((0, 1.0)));
    println!("passed {n} oracle cases + 2 edge cases");
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {
            let (i, latency) = retrieve(&[(&[1, 4], 1), (&[4, 9], 0)], -1.0).unwrap();
            println!("winner={i} relative_latency={latency:.6}");
        }
        [arg] if arg == "--test" => test(),
        _ => {
            eprintln!("usage: activation [--test]");
            std::process::exit(2);
        }
    }
}
