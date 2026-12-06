use introscope::simulate_constant_predictor;

#[test]
fn skewed_items_make_constant_beat_self() {
    let r = simulate_constant_predictor(0.80, 0.75, 0.60, 400, 100, 7);
    assert!(r.mean_self_minus_cross > 0.10);
    assert!(r.mean_margin_over_constant < 0.0);
    assert!((r.constant_accuracy - 0.80).abs() < 0.02);
}

#[test]
fn balanced_items_let_self_beat_constant() {
    let r = simulate_constant_predictor(0.50, 0.75, 0.60, 400, 100, 7);
    assert!(r.mean_margin_over_constant > 0.2);
}

#[test]
fn deterministic_for_a_seed() {
    let a = simulate_constant_predictor(0.80, 0.75, 0.60, 100, 20, 7);
    let b = simulate_constant_predictor(0.80, 0.75, 0.60, 100, 20, 7);
    assert_eq!(a, b);
}
