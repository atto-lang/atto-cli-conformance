//! Bounded model of Rust-only CLI release evidence, not an executable inspector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict { Pass, NotExecuted, Nonconforming, Unsupported }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Evidence { Missing, Positive, Negative }

fn decide(supported: bool, evidence: &[Evidence; 7]) -> Verdict {
    if !supported { return Verdict::Unsupported; }
    if evidence.contains(&Evidence::Negative) { return Verdict::Nonconforming; }
    if evidence.contains(&Evidence::Missing) { return Verdict::NotExecuted; }
    Verdict::Pass
}

#[test]
fn exhaustive_release_evidence_model() {
    // Gates: Rust implementation, interpreter-free helper closure, exact artifact,
    // direct operation, launcher operation, clean install/offline, negative control.
    let values = [Evidence::Missing, Evidence::Positive, Evidence::Negative];
    let mut counts = [0; 4];
    let mut mutants = [0; 3];
    for supported in [false, true] {
        for mut n in 0..3usize.pow(7) {
            let mut e = [Evidence::Missing; 7];
            for item in &mut e { *item = values[n % 3]; n /= 3; }
            let positive = e.iter().filter(|x| **x == Evidence::Positive).count();
            let negative = e.iter().filter(|x| **x == Evidence::Negative).count();
            let oracle = match (supported, negative, positive) {
                (false, _, _) => Verdict::Unsupported,
                (true, 0, 7) => Verdict::Pass,
                (true, 0, _) => Verdict::NotExecuted,
                _ => Verdict::Nonconforming,
            };
            let got = decide(supported, &e);
            assert_eq!(got, oracle);
            counts[match got { Verdict::Pass=>0, Verdict::NotExecuted=>1, Verdict::Nonconforming=>2, Verdict::Unsupported=>3 }] += 1;
            if supported {
                let mut missing_closure = e;
                missing_closure[1] = Evidence::Positive;
                if decide(true, &missing_closure) != oracle { mutants[0]+=1; }
                let mut missing_execution = e;
                missing_execution[4] = Evidence::Positive;
                if decide(true, &missing_execution) != oracle { mutants[1]+=1; }
                let mut missing_negative_control = e;
                missing_negative_control[6] = Evidence::Positive;
                if decide(true, &missing_negative_control) != oracle { mutants[2]+=1; }
            }
        }
    }
    assert_eq!(counts, [1, 127, 2059, 2187]);
    assert!(mutants.iter().all(|&n| n > 0));
    println!("4374 states; verdicts={counts:?}; mutant counterexamples={mutants:?}");
}
