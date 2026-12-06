use anodized::spec;

struct FieldElement51;

#[spec]
impl FieldElement51 {
    /// Given 64-bit input limbs, reduce to enforce the bound 2^(51 + epsilon) for all
    /// limbs, where epsilon = 1e-10.
    #[inline(always)]
    #[spec(
        captures: input_limbs = limbs,
        ensures: |r| [
            value(&r) % specs::p() == specs::limbs(&input_limbs, 51) % specs::p(),
            limbs_lt(&r, 52),
            value(&r) < 2 * specs::p(),
        ],
    )]
    fn reduce(mut limbs: [u64; 5]) -> FieldElement51 {
        todo!()
    }
}

#[spec(
    // TODO: Use `seq.is_sorted()` once Aeneas has better iterator support.
    requires: slice_is_sorted(seq),
    ensures: |output| match output {
        Some(index) => index < seq.len() && seq[index] == *value,
        None => !seq.contains(value),
    },
)]
pub fn bin_search(seq: &[i32], value: &i32) -> Option<usize> {
    todo!()
}
