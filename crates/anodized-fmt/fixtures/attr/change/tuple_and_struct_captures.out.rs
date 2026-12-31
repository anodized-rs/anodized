#[spec(
    captures: [
        (x, y) = position,
        (vx, vy) = velocity,
        PhysicsState { mass, friction } = state.clone(),
    ],
    ensures: x >= 0 && y >= 0,
)]
