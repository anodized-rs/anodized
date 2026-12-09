mod outer {
    mod inner {
        #[spec(
            ensures: |_| [
                // No conditions here.
            ],
        )]
        fn f() {}
    }
}
