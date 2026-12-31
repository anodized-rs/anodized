#[spec(
    requires: [
        ready,
    ],
    ensures: |x| {
        check(
            // ordinary call
            x,
        )
    },
    ensures: |x| [
        matches!(x, Some(_)),
        tag::<A, B>(x) == "}, ensures: [_, // list",
    ],
)]
