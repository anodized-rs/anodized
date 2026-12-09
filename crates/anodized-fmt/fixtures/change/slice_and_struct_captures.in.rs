#[spec(
    captures: [[first,
                second,
                third] = values,
               State { active, count } = state.clone()],
    requires: active,
    ensures: first + second + third == count
)]
