use anodized::spec;

#[spec(    ensures: |result|
        result % 2 == 0,
)]
fn calculate_odd_result(output: i32) -> i32 {
    if output % 2 == 0 {
        output + 1
    } else {
        output + 2
    }
}
