//! Turns, as app/tumbling.py has them: a quaternion is x, y, z, w.

/// The quaternion of a turn by *angle* about the unit way *axis*.
pub fn about(axis: &[f64; 3], angle: f64) -> [f64; 4] {
    let half = (0.5 * angle).sin();
    [half * axis[0], half * axis[1], half * axis[2], (0.5 * angle).cos()]
}

/// How far *point*, where it is at home, goes when it turns by *angle* about *axis* at *pivot*.
pub fn shift(axis: &[f64; 3], angle: f64, pivot: &[f64; 3], point: &[f64; 3]) -> [f64; 3] {
    let arm: [f64; 3] = std::array::from_fn(|at| point[at] - pivot[at]);
    let [x, y, z] = *axis;
    let along = (1.0 - angle.cos()) * (x * arm[0] + y * arm[1] + z * arm[2]);
    let cross = [y * arm[2] - z * arm[1], z * arm[0] - x * arm[2], x * arm[1] - y * arm[0]];
    std::array::from_fn(|at| {
        (angle.cos() - 1.0) * arm[at] + angle.sin() * cross[at] + along * axis[at]
    })
}

/// *turn* with the length 1.
pub fn even(turn: [f64; 4]) -> [f64; 4] {
    let long = turn.iter().map(|value| value * value).sum::<f64>().sqrt();
    if long == 0.0 { turn } else { turn.map(|value| value / long) }
}
