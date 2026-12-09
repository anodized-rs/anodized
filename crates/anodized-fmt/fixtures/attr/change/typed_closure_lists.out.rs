#[spec(
    ensures: async move |(a, b): (i32, i32)| [
        a > b,
    ],
    ensures: move |bytes: [u8; 2]| [
        bytes[0] > 0,
    ],
    ensures: |result: Result<A, B>| [
        result.is_ok(),
    ],
)]
