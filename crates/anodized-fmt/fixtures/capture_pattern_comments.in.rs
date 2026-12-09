#[spec(
        // Comment on requires clause
    requires: active,
           // Comment on captures clause array
    captures: [
               // Capture 1st
        [first , second , third] = values,
    // Capture 2nd
        State { active , count } = state.clone(),
    ],
    ensures: first + second + third == count,
)]
