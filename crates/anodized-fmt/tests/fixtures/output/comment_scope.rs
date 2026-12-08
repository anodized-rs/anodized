#[spec(requires: true /* first attribute */)]
fn first() {}
#[spec(
    // Matches "//".
    requires: s == "//",
) /* outside the payload */]
fn second(s: &str) {}
