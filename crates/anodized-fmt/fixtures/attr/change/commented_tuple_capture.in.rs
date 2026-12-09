#[spec(
    // Capture the point coordinates
    captures: (x , y , z) = point,
    // All coordinates must be less than 100
    ensures: x < 100 && y < 100 && z < 100,
)]
