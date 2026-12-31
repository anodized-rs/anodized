	#[spec(
		ensures: move |(
			first_component,
			second_component,
			third_component,
		)| [
			first_component
				== r#"first
	  second"#,
			check::<A, B>(third_component),
		],
	)]
