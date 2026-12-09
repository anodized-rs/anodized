#[spec(
    ensures: |y| mask | [y],
    ensures: |z| [z][0],
    ensures: |(Ok(x) | Err(x))| [
        x > 0,
    ],
)]
