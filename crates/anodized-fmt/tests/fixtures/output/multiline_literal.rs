mod demo {
    #[spec(
        requires: r"first
      second"
            .is_empty(),
        pure,
    )]
    fn f() {}
}
