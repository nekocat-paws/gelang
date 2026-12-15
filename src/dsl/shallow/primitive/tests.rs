use super::*;

fn increment(value: i32) -> i32 {
    value + 1
}

// =========================================================================
// 1. 構築
// =========================================================================

mod construction {
    use super::*;

    #[test]
    fn can_be_created_via_from_and_into() {
        let adapter_from = Adapter::from(increment);
        let adapter_into: Adapter<_> = increment.into();

        assert_eq!(adapter_from.call(10), 11);
        assert_eq!(adapter_into.call(10), 11);
    }

    #[test]
    fn can_be_created_with_new() {
        let adapter = Adapter::new(increment);

        assert_eq!(adapter.call(10), 11);
    }
}

// =========================================================================
// 2. クロージャ
// =========================================================================

mod closures {
    use super::*;

    #[test]
    fn stateless_closure_can_be_adapted() {
        let adapter = Adapter::new(|value: i32| value + 1);

        assert_eq!(adapter.call(10), 11);
    }

    #[test]
    fn captured_closure_can_be_adapted() {
        let offset = 5;
        let adapter = Adapter::new(move |value: i32| value + offset);

        assert_eq!(adapter.call(10), 15);
    }

    #[test]
    fn zero_argument_closure_can_be_adapted() {
        let adapter = Adapter::new(|()| 42);

        assert_eq!(adapter.call(()), 42);
    }

    #[test]
    fn reference_input_and_output_can_be_adapted() {
        let function: for<'a> fn(&'a str) -> &'a str = |text| text.trim();

        let adapter = Adapter::new(function);

        let input = String::from("  rust  ");

        assert_eq!(adapter.call(input.as_str()), "rust");
    }

    fn trim_text(text: &str) -> &str {
        text.trim()
    }

    #[test]
    fn function_item_with_reference_input_and_output_can_be_adapted() {
        let adapter = Adapter::new(trim_text);

        let input = String::from("  rust  ");

        assert_eq!(adapter.call(input.as_str()), "rust");
    }
}

// =========================================================================
// 3. 関数項目と関数ポインタ
// =========================================================================

mod functions {
    use super::*;

    #[test]
    fn function_item_can_be_adapted() {
        let adapter = Adapter::new(increment);

        assert_eq!(adapter.call(10), 11);
    }

    #[test]
    fn function_pointer_can_be_adapted() {
        let function: fn(i32) -> i32 = increment;
        let adapter = Adapter::new(function);

        assert_eq!(adapter.call(10), 11);
    }

    #[test]
    fn unit_returning_function_can_be_adapted() {
        let adapter = Adapter::new(|value: i32| {
            assert_eq!(value, 10);
        });

        assert_eq!(adapter.call(10), ());
    }
}

// =========================================================================
//
// 6. TypedAdapter
// =========================================================================

mod typed_adapter {
    use super::super::super::Primitive;
    use super::*;

    struct StringSignature;

    impl Signature for StringSignature {
        type Input = String;
        type Output = String;
    }

    struct AddTenSignature;

    impl Signature for AddTenSignature {
        type Input = i32;
        type Output = i32;
    }

    fn normalize(input: String) -> String {
        input.trim().to_string()
    }

    fn add_ten(input: i32) -> i32 {
        input + 10
    }

    #[test]
    fn accepts_matching_function_item() {
        let adapter = TypedAdapter::<StringSignature, _>::new(normalize);

        assert_eq!(adapter.execute(String::from("  hello  ")), "hello");
    }

    #[test]
    fn accepts_matching_function_pointer() {
        let function: fn(i32) -> i32 = add_ten;

        let adapter = TypedAdapter::<AddTenSignature, _>::new(function);

        assert_eq!(adapter.execute(5), 15);
    }

    #[test]
    fn accepts_matching_closure() {
        let adapter = TypedAdapter::<AddTenSignature, _>::new(|value| value + 10);

        assert_eq!(adapter.execute(5), 15);
    }

    #[test]
    fn accepts_captured_closure() {
        let offset = 10;

        let adapter = TypedAdapter::<AddTenSignature, _>::new(move |value| value + offset);

        assert_eq!(adapter.execute(5), 15);
    }

    #[test]
    fn works_through_primitive() {
        let primitive = Primitive::new(TypedAdapter::<AddTenSignature, _>::new(add_ten));

        assert_eq!(primitive.kernel.execute(5), 15);
    }
}
