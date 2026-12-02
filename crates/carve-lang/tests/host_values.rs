use carve_lang::{
    BindingValue, CompiledExpression, CompiledHostFunction, HostExpressionAst, HostMatchPattern,
    HostType, HostValue, evaluate_compiled_binding_expression_with_functions,
    evaluate_compiled_host_expression, evaluate_compiled_host_expression_with_functions,
};
use std::{cell::Cell, collections::BTreeMap};

fn evaluate_bytes(
    source: &str,
    ty: &HostType,
    fuel: usize,
) -> Result<HostValue, carve_lang::CarveError> {
    evaluate_compiled_host_expression_with_functions(
        &CompiledExpression::compile(source).unwrap(),
        &BTreeMap::new(),
        ty,
        &BTreeMap::new(),
        &Cell::new(fuel),
    )
}

#[test]
fn recipe_byte_helpers_read_and_encode_leb128_fields() {
    let data = "bytes_leb128(data: <aa e5 8e 26 bb>, at: 1, end: 4)";
    assert_eq!(
        evaluate_bytes(data, &HostType::Bytes, 100).unwrap(),
        HostValue::Bytes(vec![0xe5, 0x8e, 0x26])
    );
    for (data, bits, signed, expected) in [
        (data, 32, false, 624_485),
        ("<9b f1 59>", 32, true, -624_485),
        ("<81 80 80 80 00>", 32, false, 1),
        ("<ff 7f>", 8, true, -1),
        (
            "<ff ff ff ff ff ff ff ff ff 01>",
            64,
            false,
            i128::from(u64::MAX),
        ),
        (
            "<80 80 80 80 80 80 80 80 80 7f>",
            64,
            true,
            i128::from(i64::MIN),
        ),
    ] {
        let source = format!("leb128_decode(data: {data}, bits: {bits}, signed: {signed})");
        assert_eq!(
            evaluate_bytes(&source, &HostType::Int, 100).unwrap(),
            HostValue::Int(expected)
        );
    }
    for (value, bits, signed, expected) in [
        (624_485, 32, false, vec![0xe5, 0x8e, 0x26]),
        (-624_485, 32, true, vec![0x9b, 0xf1, 0x59]),
        (
            i128::from(u64::MAX),
            64,
            false,
            [vec![0xff; 9], vec![1]].concat(),
        ),
        (
            i128::from(i64::MIN),
            64,
            true,
            [vec![0x80; 9], vec![0x7f]].concat(),
        ),
    ] {
        let source = format!("leb128_encode(value: {value}, bits: {bits}, signed: {signed})");
        assert_eq!(
            evaluate_bytes(&source, &HostType::Bytes, 100).unwrap(),
            HostValue::Bytes(expected)
        );
    }
}

#[test]
fn recipe_byte_helpers_reject_invalid_or_out_of_range_leb128() {
    for (source, ty, message) in [
        (
            "bytes_leb128(data: <aa e5 8e 26>, at: 1, end: 3)",
            HostType::Bytes,
            "no terminator",
        ),
        (
            "bytes_leb128(data: <80 80 80 80 80 80 80 80 80 80 00>, at: 0, end: 11)",
            HostType::Bytes,
            "no terminator",
        ),
        (
            "leb128_decode(data: <80>, bits: 64, signed: false)",
            HostType::Int,
            "truncated",
        ),
        (
            "leb128_decode(data: <01 00>, bits: 32, signed: false)",
            HostType::Int,
            "trailing bytes",
        ),
        (
            "leb128_decode(data: <80 00>, bits: 7, signed: false)",
            HostType::Int,
            "longer",
        ),
        (
            "leb128_decode(data: <80 80 80 80 10>, bits: 32, signed: false)",
            HostType::Int,
            "does not fit",
        ),
        (
            "leb128_decode(data: <80 80 80 80 08>, bits: 32, signed: true)",
            HostType::Int,
            "does not fit",
        ),
        (
            "leb128_decode(data: <ff ff ff ff ff ff ff ff ff 02>, bits: 64, signed: false)",
            HostType::Int,
            "invalid",
        ),
        (
            "leb128_encode(value: -1, bits: 32, signed: false)",
            HostType::Bytes,
            "does not fit",
        ),
        (
            "leb128_encode(value: 64, bits: 7, signed: true)",
            HostType::Bytes,
            "does not fit",
        ),
        (
            "leb128_encode(value: 1, bits: 65, signed: true)",
            HostType::Bytes,
            "bit width",
        ),
    ] {
        let error = evaluate_bytes(source, &ty, 100).unwrap_err();
        assert!(error.to_string().contains(message), "{source}: {error}");
    }
}

#[test]
fn recipe_byte_helpers_preserve_wide_fields_and_convert_text_strictly() {
    assert_eq!(
        evaluate_bytes(
            "bytes_cstr16(data: <ff 41 00 00 01 00 00 55>, at: 1, end: 7)",
            &HostType::Bytes,
            100
        )
        .unwrap(),
        HostValue::Bytes(vec![0x41, 0, 0, 1, 0, 0])
    );
    for (order, encoded) in [
        ("big", vec![0, 65, 0, 233, 0xd8, 0x3d, 0xde, 0]),
        ("little", vec![65, 0, 233, 0, 0x3d, 0xd8, 0, 0xde]),
    ] {
        let encode = format!(r#"utf16_encode(text: "Aé😀", order: {order})"#);
        assert_eq!(
            evaluate_bytes(&encode, &HostType::Bytes, 100).unwrap(),
            HostValue::Bytes(encoded)
        );
        let convert = format!("utf8_encode(text: utf16_decode(data: {encode}, order: {order}))");
        assert_eq!(
            evaluate_bytes(&convert, &HostType::Bytes, 100).unwrap(),
            HostValue::Bytes("Aé😀".as_bytes().to_vec())
        );
        let decode = format!("utf8_decode(data: {convert})");
        assert_eq!(
            evaluate_bytes(&decode, &HostType::String, 100).unwrap(),
            HostValue::String("Aé😀".into())
        );
    }
    for (source, ty, message) in [
        (
            "bytes_cstr16(data: <41 00 00>, at: 0, end: 3)",
            HostType::Bytes,
            "unterminated",
        ),
        (
            "utf8_decode(data: <c0 80>)",
            HostType::String,
            "invalid UTF-8",
        ),
        (
            "utf16_decode(data: <00>, order: big)",
            HostType::String,
            "whole number",
        ),
        (
            "utf16_decode(data: <d8 00 00 41>, order: big)",
            HostType::String,
            "surrogate pair",
        ),
    ] {
        let error = evaluate_bytes(source, &ty, 100).unwrap_err();
        assert!(error.to_string().contains(message), "{source}: {error}");
    }
}

#[test]
fn recipe_byte_helpers_read_and_encode_signed_fields() {
    for (source, expected) in [
        (
            "bytes_read_signed(data: <11 00 80>, at: 1, width: 2, order: little)",
            -32768,
        ),
        (
            "bytes_read_signed(data: <80 00>, at: 0, width: 2, order: big)",
            -32768,
        ),
        (
            "bytes_read_signed(data: <7f ff ff>, at: 0, width: 3, order: big)",
            8388607,
        ),
        (
            "bytes_read_signed(data: <ff ff ff ff ff ff ff ff>, at: 0, width: 8, order: little)",
            -1,
        ),
        (
            "bytes_read(data: <00 80>, at: 0, width: 2, order: little)",
            32768,
        ),
    ] {
        assert_eq!(
            evaluate_bytes(source, &HostType::Int, 100).unwrap(),
            HostValue::Int(expected)
        );
    }
    for (source, expected) in [
        (
            "bytes_encode_signed(value: -32768, width: 2, order: little)",
            &[0, 128][..],
        ),
        (
            "bytes_encode_signed(value: -32768, width: 2, order: big)",
            &[128, 0][..],
        ),
        (
            "bytes_encode_signed(value: -9223372036854775808, width: 8, order: big)",
            &[128, 0, 0, 0, 0, 0, 0, 0][..],
        ),
        (
            "bytes_encode(value: 255, width: 1, order: little)",
            &[255][..],
        ),
    ] {
        assert_eq!(
            evaluate_bytes(source, &HostType::Bytes, 100).unwrap(),
            HostValue::Bytes(expected.to_vec())
        );
    }
    for source in [
        "bytes_encode_signed(value: 128, width: 1, order: little)",
        "bytes_encode_signed(value: -129, width: 1, order: little)",
    ] {
        assert!(
            evaluate_bytes(source, &HostType::Bytes, 100).is_err(),
            "{source}"
        );
    }
    assert!(
        evaluate_bytes(
            "bytes_read_signed(data: <ff>, at: 1, width: 1, order: little)",
            &HostType::Int,
            100
        )
        .is_err()
    );
}

#[test]
fn recipe_byte_helpers_search_fixed_and_masked_fields_in_bounded_ranges() {
    for (source, expected) in [
        (
            "bytes_find_masked(data: <00 a7 08 39 af 01 3a>, needle: <a0 00 30>, mask: <f0 00 f0>, start: 1, end: 7)",
            1,
        ),
        (
            "bytes_find_masked(data: <00 a7 08 39 af 01 3a>, needle: <a0 00 30>, mask: <f0 00 f0>, start: 2, end: 7)",
            4,
        ),
        (
            "bytes_find_masked(data: <00 a7 08 39 af 01 3a>, needle: <a0 00 30>, mask: <f0 00 f0>, start: 2, end: 6)",
            -1,
        ),
        (
            "bytes_find_masked(data: bytes_write(data: bytes_zero(size: 1026), at: 1023, value: <a7 08 39>), needle: <a0 00 30>, mask: <f0 00 f0>, start: 1022, end: 1026)",
            1023,
        ),
    ] {
        assert_eq!(
            evaluate_bytes(source, &HostType::Int, 1000).unwrap(),
            HostValue::Int(expected)
        );
    }
    for (source, message) in [
        (
            "bytes_find_masked(data: <01 02>, needle: <01 02>, mask: <ff>, start: 0, end: 2)",
            "equal lengths",
        ),
        (
            "bytes_find_masked(data: bytes_zero(size: 4096), needle: <01 02>, mask: <ff ff>, start: 0, end: 4096)",
            "evaluation budget",
        ),
    ] {
        let error = evaluate_bytes(source, &HostType::Int, 100).unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn recipe_byte_helpers_extract_join_and_align_binary_fields() {
    let source = "bytes_concat(left: bytes_cstr(data: <00 41 ff 00 42>, at: 1, end: 4), right: bytes_zero(size: align_up(value: 4, alignment: 3) - 4))";
    assert_eq!(
        evaluate_bytes(source, &HostType::Bytes, 100).unwrap(),
        HostValue::Bytes(vec![65, 255, 0, 0, 0])
    );
    assert_eq!(
        evaluate_bytes(
            "bytes_cstr(data: <00>, at: 0, end: 1)",
            &HostType::Bytes,
            100
        )
        .unwrap(),
        HostValue::Bytes(vec![0])
    );
    for (source, ty, message) in [
        (
            "bytes_cstr(data: <41 00>, at: 0, end: 1)",
            HostType::Bytes,
            "unterminated",
        ),
        (
            "bytes_concat(left: bytes_zero(size: 67108864), right: <00>)",
            HostType::Bytes,
            "64 MiB",
        ),
        (
            "align_up(value: -1, alignment: 2)",
            HostType::Int,
            "nonnegative",
        ),
        (
            "align_up(value: 1, alignment: 0)",
            HostType::Int,
            "positive",
        ),
        (
            "align_up(value: 170141183460469231731687303715884105727, alignment: 2)",
            HostType::Int,
            "outside the Int range",
        ),
    ] {
        let error = evaluate_bytes(source, &ty, 100).unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn retained_owned_control_selects_one_arm_with_lexical_payloads_and_shared_fuel() {
    use HostExpressionAst as Ast;
    let ty = HostType::Variant {
        name: "Option".into(),
        variants: BTreeMap::from([
            ("none".into(), Vec::new()),
            ("some".into(), vec![("value".into(), HostType::Int)]),
        ]),
    };
    let expression = CompiledExpression::from_host_ast(
        "owned control".into(),
        Ast::Conditional {
            condition: Box::new(Ast::Bool(true)),
            then_value: Box::new(Ast::Match {
                value: Box::new(Ast::Variant {
                    value_type: Box::new(ty),
                    variant: "some".into(),
                    fields: vec![("value".into(), Ast::Int(42))],
                }),
                arms: vec![
                    (
                        HostMatchPattern::Variant {
                            owner: "Option".into(),
                            variant: "none".into(),
                            fields: Vec::new(),
                        },
                        Ast::Call {
                            callee: Box::new(Ast::Name("never".into())),
                            arguments: Vec::new(),
                        },
                    ),
                    (
                        HostMatchPattern::Variant {
                            owner: "Option".into(),
                            variant: "some".into(),
                            fields: vec![(Some("value".into()), "payload".into())],
                        },
                        Ast::Let {
                            binding: "copy".into(),
                            value: Box::new(Ast::Name("payload".into())),
                            body: Box::new(Ast::Name("copy".into())),
                        },
                    ),
                ],
            }),
            else_value: Box::new(Ast::Binary {
                operator: "/".into(),
                left: Box::new(Ast::Int(1)),
                right: Box::new(Ast::Int(0)),
            }),
        },
    )
    .unwrap();
    assert!(expression.host_function_names().contains("never"));
    let bindings = BTreeMap::from([
        ("payload".into(), HostValue::Int(999)),
        ("copy".into(), HostValue::Int(999)),
    ]);
    let fuel = std::cell::Cell::new(100);
    assert_eq!(
        evaluate_compiled_host_expression_with_functions(
            &expression,
            &bindings,
            &HostType::Int,
            &BTreeMap::new(),
            &fuel
        )
        .unwrap(),
        HostValue::Int(42)
    );
    assert!(fuel.get() < 100);
    assert!(
        evaluate_compiled_host_expression_with_functions(
            &expression,
            &bindings,
            &HostType::Int,
            &BTreeMap::new(),
            &std::cell::Cell::new(1)
        )
        .is_err()
    );
}

#[test]
fn retained_owned_variants_check_payloads_and_keep_helper_fuel() {
    let value_type = HostType::Variant {
        name: "Option".into(),
        variants: BTreeMap::from([
            ("none".into(), Vec::new()),
            ("some".into(), vec![("value".into(), HostType::Int)]),
        ]),
    };
    let build = |fields| {
        CompiledExpression::from_host_ast(
            "retained constructor".into(),
            HostExpressionAst::Variant {
                value_type: Box::new(value_type.clone()),
                variant: "some".into(),
                fields,
            },
        )
        .unwrap()
    };
    let expression = build(vec![(
        "value".into(),
        HostExpressionAst::Call {
            callee: Box::new(HostExpressionAst::Name("answer".into())),
            arguments: Vec::new(),
        },
    )]);
    assert!(expression.host_function_names().contains("answer"));
    let functions = BTreeMap::from([(
        "answer".into(),
        CompiledHostFunction {
            parameters: Vec::new(),
            result: HostType::Int,
            body: CompiledExpression::compile("40 + 2").unwrap(),
        },
    )]);
    let fuel = std::cell::Cell::new(100);
    let value = evaluate_compiled_host_expression_with_functions(
        &expression,
        &BTreeMap::new(),
        &value_type,
        &functions,
        &fuel,
    )
    .unwrap();
    assert_eq!(
        value,
        HostValue::Variant {
            value_type: Box::new(value_type.clone()),
            variant: "some".into(),
            fields: BTreeMap::from([("value".into(), HostValue::Int(42))]),
        }
    );
    assert!(fuel.get() < 100);
    let read = CompiledExpression::compile("owned.value").unwrap();
    assert_eq!(
        evaluate_compiled_host_expression(
            &read,
            &BTreeMap::from([("owned".into(), value)]),
            &HostType::Int
        )
        .unwrap(),
        HostValue::Int(42)
    );
    for fields in [
        Vec::new(),
        vec![("value".into(), HostExpressionAst::Bool(true))],
        vec![("wrong".into(), HostExpressionAst::Int(42))],
        vec![
            ("value".into(), HostExpressionAst::Int(1)),
            ("value".into(), HostExpressionAst::Int(2)),
        ],
    ] {
        assert!(
            evaluate_compiled_host_expression(&build(fields), &BTreeMap::new(), &value_type)
                .is_err()
        );
    }
    let malformed = HostValue::Variant {
        value_type: Box::new(value_type.clone()),
        variant: "some".into(),
        fields: BTreeMap::from([
            ("value".into(), HostValue::Int(42)),
            ("extra".into(), HostValue::Bool(true)),
        ]),
    };
    assert!(
        evaluate_compiled_host_expression(
            &read,
            &BTreeMap::from([("owned".into(), malformed)]),
            &HostType::Int
        )
        .is_err()
    );
    let short_fuel = std::cell::Cell::new(1);
    assert!(
        evaluate_compiled_host_expression_with_functions(
            &expression,
            &BTreeMap::new(),
            &value_type,
            &functions,
            &short_fuel,
        )
        .is_err()
    );
}

#[test]
fn retained_host_values_support_owned_lists_without_changing_the_expression() {
    let expression = CompiledExpression::from_host_ast(
        "values".into(),
        HostExpressionAst::Name("values".into()),
    )
    .unwrap();
    let original = expression.clone();
    let expected = HostType::List(Box::new(HostType::Int));
    for values in [vec![HostValue::Int(1), HostValue::Int(2)], vec![]] {
        let value = HostValue::List {
            element_type: HostType::Int,
            values,
        };
        let bindings = BTreeMap::from([("values".into(), value.clone())]);
        assert_eq!(
            evaluate_compiled_host_expression(&expression, &bindings, &expected).unwrap(),
            value
        );
        assert!(
            evaluate_compiled_host_expression(&expression, &bindings, &HostType::Bool).is_err()
        );
        assert!(
            evaluate_compiled_host_expression(
                &expression,
                &bindings,
                &HostType::List(Box::new(HostType::Bool))
            )
            .is_err()
        );
        assert_eq!(expression, original);
    }
}

#[test]
fn pure_helpers_share_fuel_and_do_not_inherit_the_callers_locals() {
    let compile = |source: &str| CompiledExpression::compile(source).unwrap();
    let mut functions = BTreeMap::from([(
        "add_one".into(),
        CompiledHostFunction {
            parameters: vec![("value".into(), HostType::Int)],
            result: HostType::Int,
            body: compile("value + 1"),
        },
    )]);
    let expression = compile("add_one(value: add_one(value: start))");
    assert_eq!(
        expression.host_function_names(),
        std::collections::BTreeSet::from(["add_one".into()])
    );
    let scope = BTreeMap::from([("start".into(), HostValue::Int(3))]);
    let fuel = std::cell::Cell::new(100);
    assert_eq!(
        evaluate_compiled_host_expression_with_functions(
            &expression,
            &scope,
            &HostType::Int,
            &functions,
            &fuel
        )
        .unwrap(),
        HostValue::Int(5)
    );
    assert!(fuel.get() < 100);
    assert_eq!(
        evaluate_compiled_binding_expression_with_functions(
            &expression,
            &BTreeMap::from([("start".into(), BindingValue::Int(5))]),
            &functions,
            &fuel,
        )
        .unwrap(),
        BindingValue::Int(7)
    );
    let fuel = std::cell::Cell::new(1);
    assert!(
        evaluate_compiled_host_expression_with_functions(
            &expression,
            &scope,
            &HostType::Int,
            &functions,
            &fuel
        )
        .is_err()
    );
    assert_eq!(fuel.get(), 0);
    functions.get_mut("add_one").unwrap().body = compile("start");
    assert!(
        evaluate_compiled_host_expression_with_functions(
            &expression,
            &scope,
            &HostType::Int,
            &functions,
            &std::cell::Cell::new(100)
        )
        .is_err()
    );
}

#[test]
fn pure_helpers_validate_labels_and_bound_recursive_external_libraries() {
    let mut functions = BTreeMap::from([(
        "f".into(),
        CompiledHostFunction {
            parameters: vec![("value".into(), HostType::Int)],
            result: HostType::Int,
            body: CompiledExpression::compile("value").unwrap(),
        },
    )]);
    for source in [
        "f(other: 1)",
        "f(value: true)",
        "f(value: 1, value: 2)",
        "f()",
    ] {
        let result = CompiledExpression::compile(source).and_then(|expression| {
            evaluate_compiled_host_expression_with_functions(
                &expression,
                &BTreeMap::new(),
                &HostType::Int,
                &functions,
                &std::cell::Cell::new(100),
            )
        });
        assert!(result.is_err(), "{source}");
    }
    let expression = CompiledExpression::compile("f(value: 1)").unwrap();
    functions.get_mut("f").unwrap().body = expression.clone();
    let error = evaluate_compiled_host_expression_with_functions(
        &expression,
        &BTreeMap::new(),
        &HostType::Int,
        &functions,
        &std::cell::Cell::new(10_000),
    )
    .unwrap_err();
    assert!(error.to_string().contains("call-depth"), "{error}");
}

#[test]
fn host_binding_preserves_scalar_semantics_and_checks_each_list_element() {
    let expression = CompiledExpression::from_host_ast(
        "offset + 1".into(),
        HostExpressionAst::Binary {
            operator: "+".into(),
            left: Box::new(HostExpressionAst::Name("offset".into())),
            right: Box::new(HostExpressionAst::Int(1)),
        },
    )
    .unwrap();
    let bound = expression
        .bind_host_values(&BTreeMap::from([("offset".into(), HostValue::Int(4))]))
        .unwrap();
    assert_eq!(
        evaluate_compiled_host_expression(&bound, &BTreeMap::new(), &HostType::Int).unwrap(),
        HostValue::Int(5)
    );
    let mixed = CompiledExpression::from_host_ast(
        "mixed".into(),
        HostExpressionAst::List(vec![
            HostExpressionAst::Int(1),
            HostExpressionAst::Bool(true),
        ]),
    )
    .unwrap();
    assert!(
        evaluate_compiled_host_expression(
            &mixed,
            &BTreeMap::new(),
            &HostType::List(Box::new(HostType::Int))
        )
        .is_err()
    );
    let empty = HostValue::List {
        element_type: HostType::Int,
        values: vec![],
    };
    let literal = CompiledExpression::from_host_value("empty".into(), &empty).unwrap();
    assert_eq!(
        evaluate_compiled_host_expression(
            &literal,
            &BTreeMap::new(),
            &HostType::List(Box::new(HostType::Int))
        )
        .unwrap(),
        empty
    );
}

#[test]
fn owned_floats_preserve_width_bits_and_use_ieee_expression_semantics() {
    let evaluate = |source: &str, expected: &HostType, values: &BTreeMap<String, HostValue>| {
        evaluate_compiled_host_expression(
            &CompiledExpression::compile(source).unwrap(),
            values,
            expected,
        )
    };
    let empty = BTreeMap::from([("integer".into(), HostValue::Int(2))]);
    assert_eq!(
        evaluate("(1.25f32 + 2.5f32) * 2f32", &HostType::F32, &empty).unwrap(),
        HostValue::F32(7.5_f32.to_bits())
    );
    assert_eq!(
        evaluate("1e-3f64 / 2f64", &HostType::F64, &empty).unwrap(),
        HostValue::F64(0.0005_f64.to_bits())
    );
    assert_eq!(
        evaluate("-0f32", &HostType::F32, &empty).unwrap(),
        HostValue::F32(0x80000000)
    );
    assert_eq!(
        evaluate("0f64 == -0f64", &HostType::Bool, &empty).unwrap(),
        HostValue::Bool(true)
    );
    assert_eq!(
        evaluate("16777216", &HostType::F32, &empty).unwrap(),
        HostValue::F32(16_777_216_f32.to_bits())
    );
    assert!(evaluate("16777217", &HostType::F32, &empty).is_err());
    assert!(evaluate("integer", &HostType::F32, &empty).is_err());
    assert_eq!(
        evaluate("1f32 / 0f32", &HostType::F32, &empty).unwrap(),
        HostValue::F32(f32::INFINITY.to_bits())
    );
    let values = BTreeMap::from([("nan".into(), HostValue::F64(0xfff8000000001234))]);
    assert_eq!(
        evaluate("nan", &HostType::F64, &values).unwrap(),
        values["nan"]
    );
    assert_eq!(
        evaluate("-nan", &HostType::F64, &values).unwrap(),
        HostValue::F64(0x7ff8000000001234)
    );
    for (source, result) in [
        ("nan == nan", false),
        ("nan != nan", true),
        ("nan < 1f64", false),
    ] {
        assert_eq!(
            evaluate(source, &HostType::Bool, &values).unwrap(),
            HostValue::Bool(result)
        );
    }
    for source in ["1f32 + 2f64", "1f32 + integer", "1f64 & 2f64", "~1f32"] {
        assert!(
            evaluate(source, &HostType::F32, &empty).is_err(),
            "{source}"
        );
    }
    assert!(CompiledExpression::compile("1e999f32").is_err());
    let record = HostType::Variant {
        name: "Sample".into(),
        variants: BTreeMap::from([("record".into(), vec![("value".into(), HostType::F64)])]),
    };
    let owned = HostValue::Variant {
        value_type: Box::new(record),
        variant: "record".into(),
        fields: BTreeMap::from([("value".into(), values["nan"].clone())]),
    };
    let values = BTreeMap::from([("owned".into(), owned)]);
    assert_eq!(
        evaluate("owned.value", &HostType::F64, &values).unwrap(),
        HostValue::F64(0xfff8000000001234)
    );
    assert_eq!(
        evaluate("owned == owned", &HostType::Bool, &values).unwrap(),
        HostValue::Bool(false)
    );
}

#[test]
fn owned_pointers_keep_shape_process_identity_and_never_coerce_to_integers() {
    let shape = carve_lang::OwnedPointerShape {
        pointee: "U8".into(),
        type_graph: b"scalar:u8".to_vec(),
    };
    let ty = HostType::Pointer(shape.clone());
    let pointer = carve_lang::OwnedPointer {
        address: (1_u64 << 60) + 3,
        process_generation: "process:one".into(),
        shape: shape.clone(),
    };
    let values = BTreeMap::from([("pointer".into(), HostValue::Pointer(pointer.clone()))]);
    let evaluate = |source: &str, expected: &HostType| {
        evaluate_compiled_host_expression(
            &CompiledExpression::compile(source).unwrap(),
            &values,
            expected,
        )
    };
    assert_eq!(
        evaluate("pointer", &ty).unwrap(),
        HostValue::Pointer(pointer)
    );
    assert_eq!(
        evaluate("null", &ty).unwrap(),
        HostValue::NullPointer(shape)
    );
    assert_eq!(
        evaluate("pointer == null", &HostType::Bool).unwrap(),
        HostValue::Bool(false)
    );
    for (source, expected) in [
        ("0", &ty),
        ("pointer", &HostType::Int),
        ("pointer + 1", &ty),
        ("pointer.address", &HostType::Int),
        ("pointer.read()", &ty),
    ] {
        assert!(evaluate(source, expected).is_err(), "{source}");
    }
    let mut foreign = match values["pointer"].clone() {
        HostValue::Pointer(value) => value,
        _ => unreachable!(),
    };
    foreign.process_generation = "process:two".into();
    let values = BTreeMap::from([
        ("one".into(), values["pointer"].clone()),
        ("two".into(), HostValue::Pointer(foreign)),
    ]);
    assert_eq!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("one == two").unwrap(),
            &values,
            &HostType::Bool
        )
        .unwrap(),
        HostValue::Bool(false)
    );
    let record_type = HostType::Variant {
        name: "PointerRecord".into(),
        variants: BTreeMap::from([("record".into(), vec![("pointer".into(), ty.clone())])]),
    };
    let record = HostValue::Variant {
        value_type: Box::new(record_type),
        variant: "record".into(),
        fields: BTreeMap::from([("pointer".into(), values["one"].clone())]),
    };
    assert_eq!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("record.pointer").unwrap(),
            &BTreeMap::from([("record".into(), record)]),
            &ty,
        )
        .unwrap(),
        values["one"]
    );
    let mut zero = match values["one"].clone() {
        HostValue::Pointer(value) => value,
        _ => unreachable!(),
    };
    zero.address = 0;
    assert_eq!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("zero == null").unwrap(),
            &BTreeMap::from([("zero".into(), HostValue::Pointer(zero))]),
            &HostType::Bool
        )
        .unwrap(),
        HostValue::Bool(true)
    );
}

#[test]
fn owned_pointer_codec_preserves_full_width_and_rejects_invalid_brands() {
    let value = carve_lang::OwnedPointer {
        address: u64::MAX,
        process_generation: "process:exact-generation".into(),
        shape: carve_lang::OwnedPointerShape {
            pointee: "Node".into(),
            type_graph: b"opaque recursive Node layout".to_vec(),
        },
    };
    value.validate().unwrap();
    let encoded = serde_json::to_vec(&value).unwrap();
    let decoded: carve_lang::OwnedPointer = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(value, decoded);
    let mut invalid = value.clone();
    invalid.process_generation.clear();
    assert!(invalid.validate().is_err());
    let mut invalid = value;
    invalid.shape.type_graph.clear();
    assert!(invalid.validate().is_err());
}

#[test]
fn owned_integers_check_every_operation_before_a_later_in_range_result() {
    use carve_lang::IntegerType;
    let i8 = IntegerType {
        signed: true,
        bits: 8,
    };
    let evaluate = |source: &str, ty: &HostType, values: &BTreeMap<String, HostValue>| {
        evaluate_compiled_host_expression(&CompiledExpression::compile(source).unwrap(), values, ty)
    };
    // The ordinary Int carrier reproduces the former loss of ABI bounds.
    assert_eq!(
        evaluate(
            "(value + 1) - 1",
            &HostType::Int,
            &BTreeMap::from([("value".into(), HostValue::Int(127))])
        )
        .unwrap(),
        HostValue::Int(127)
    );
    let values = BTreeMap::from([("value".into(), HostValue::Integer(i8.value(127).unwrap()))]);
    let failure = evaluate("(value + 1) - 1", &HostType::Integer(i8), &values).unwrap_err();
    assert!(
        failure.to_string().contains("exceeds its declared width"),
        "{failure}"
    );
    assert!(evaluate("(value * 2) / 2", &HostType::Integer(i8), &values).is_err());
    assert_eq!(
        evaluate("value - 1", &HostType::Integer(i8), &values).unwrap(),
        HostValue::Integer(i8.value(126).unwrap())
    );
    for signed in [false, true] {
        for bits in [8, 16, 32, 64] {
            let ty = IntegerType { signed, bits };
            let max = (1_i128 << if signed { bits - 1 } else { bits }) - 1;
            let min = if signed { -(1_i128 << (bits - 1)) } else { 0 };
            let values = BTreeMap::from([
                ("top".into(), HostValue::Integer(ty.value(max).unwrap())),
                ("bottom".into(), HostValue::Integer(ty.value(min).unwrap())),
            ]);
            for source in ["top + 1", "bottom - 1", "top << 1", "top / 0", "top % 0"] {
                assert!(
                    evaluate(source, &HostType::Integer(ty), &values).is_err(),
                    "{ty:?}: {source}"
                );
            }
            assert!(evaluate(&format!("top >> {bits}"), &HostType::Integer(ty), &values).is_err());
            assert!(evaluate("top << -1", &HostType::Integer(ty), &values).is_err());
            assert_eq!(
                evaluate("top >> 1", &HostType::Integer(ty), &values).unwrap(),
                HostValue::Integer(ty.value(max >> 1).unwrap())
            );
            if signed {
                assert!(evaluate("bottom / -1", &HostType::Integer(ty), &values).is_err());
                assert!(evaluate("bottom % -1", &HostType::Integer(ty), &values).is_err());
                assert!(evaluate("-bottom", &HostType::Integer(ty), &values).is_err());
            } else {
                assert_eq!(
                    evaluate("~bottom", &HostType::Integer(ty), &values).unwrap(),
                    HostValue::Integer(ty.value(max).unwrap())
                );
                assert!(evaluate("-top", &HostType::Integer(ty), &values).is_err());
            }
        }
    }
}

#[test]
fn owned_integer_widths_signedness_literals_and_retained_contexts_stay_distinct() {
    use carve_lang::{HostExpressionAst as A, IntegerType};
    let i8 = IntegerType {
        signed: true,
        bits: 8,
    };
    let u8 = IntegerType {
        signed: false,
        bits: 8,
    };
    let i16 = IntegerType {
        signed: true,
        bits: 16,
    };
    let u64 = IntegerType {
        signed: false,
        bits: 64,
    };
    let values = BTreeMap::from([
        ("small".into(), HostValue::Integer(i8.value(7).unwrap())),
        ("unsigned".into(), HostValue::Integer(u8.value(7).unwrap())),
        ("wide".into(), HostValue::Integer(i16.value(7).unwrap())),
        (
            "maximum".into(),
            HostValue::Integer(u64.value(i128::from(u64::MAX)).unwrap()),
        ),
        ("ordinary".into(), HostValue::Int(7)),
    ]);
    for source in [
        "small + unsigned",
        "small == unsigned",
        "small + wide",
        "small + ordinary",
    ] {
        assert!(
            evaluate_compiled_host_expression(
                &CompiledExpression::compile(source).unwrap(),
                &values,
                &HostType::Integer(i8)
            )
            .is_err(),
            "{source}"
        );
    }
    assert_eq!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("maximum").unwrap(),
            &values,
            &HostType::Integer(u64)
        )
        .unwrap(),
        values["maximum"]
    );
    assert_eq!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("maximum > 9007199254740992").unwrap(),
            &values,
            &HostType::Bool
        )
        .unwrap(),
        HostValue::Bool(true)
    );
    assert!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("small").unwrap(),
            &values,
            &HostType::Int
        )
        .is_err()
    );
    assert_eq!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("-128").unwrap(),
            &values,
            &HostType::Integer(i8)
        )
        .unwrap(),
        HostValue::Integer(i8.value(-128).unwrap())
    );
    assert!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("128").unwrap(),
            &values,
            &HostType::Integer(i8)
        )
        .is_err()
    );
    // A retained typed local must keep its width, rather than materialize Int.
    let ast = A::Let {
        binding: "n".into(),
        value: Box::new(A::IntegerContext {
            ty: i8,
            value: Box::new(A::Int(127)),
        }),
        body: Box::new(A::Binary {
            operator: "+".into(),
            left: Box::new(A::Name("n".into())),
            right: Box::new(A::Int(1)),
        }),
    };
    let expression = CompiledExpression::from_host_ast("retained typed local".into(), ast).unwrap();
    assert!(
        evaluate_compiled_host_expression(&expression, &BTreeMap::new(), &HostType::Integer(i8))
            .is_err()
    );
    let record_type = HostType::Variant {
        name: "Sample".into(),
        variants: BTreeMap::from([(
            "record".into(),
            vec![
                ("value".into(), HostType::Integer(i8)),
                ("maximum".into(), HostType::Integer(u64)),
            ],
        )]),
    };
    let record = HostValue::Variant {
        value_type: Box::new(record_type),
        variant: "record".into(),
        fields: BTreeMap::from([
            ("value".into(), HostValue::Integer(i8.value(127).unwrap())),
            ("maximum".into(), values["maximum"].clone()),
        ]),
    };
    assert!(
        evaluate_compiled_host_expression(
            &CompiledExpression::compile("(sample.value + 1) - 1").unwrap(),
            &BTreeMap::from([("sample".into(), record)]),
            &HostType::Integer(i8)
        )
        .is_err()
    );
}

#[test]
fn list_views_keep_exact_elements_across_helper_boundaries() {
    let list_type = HostType::List(Box::new(HostType::Int));
    let functions = BTreeMap::from([(
        "identity".into(),
        CompiledHostFunction {
            parameters: vec![("items".into(), list_type.clone())],
            result: list_type.clone(),
            body: CompiledExpression::compile("items").unwrap(),
        },
    )]);
    let list = |values| HostValue::List {
        element_type: HostType::Int,
        values,
    };
    let items = list((0..5).map(HostValue::Int).collect());
    let evaluate = |source: &str, input: HostValue| {
        let expression = CompiledExpression::compile(source).unwrap();
        evaluate_compiled_host_expression_with_functions(
            &expression,
            &BTreeMap::from([("items".into(), input)]),
            &list_type,
            &functions,
            &Cell::new(100),
        )
    };
    let sliced = evaluate(
        "identity(items: identity(items: items)[1..<4])[1..<2]",
        items.clone(),
    )
    .unwrap();
    assert_eq!(sliced, list(vec![HostValue::Int(2)]));
    assert_eq!(
        evaluate("identity(items: items)[5..<5]", items.clone()).unwrap(),
        list(Vec::new()),
    );
    assert!(
        evaluate("identity(items: items)[1..<3][0..<3]", items)
            .unwrap_err()
            .to_string()
            .contains("List slice is out of range"),
    );
    assert!(
        evaluate(
            "identity(items: items)[0..<0]",
            list(vec![HostValue::Bool(true)]),
        )
        .is_err(),
        "the first helper boundary must still check each supplied element",
    );
}

#[test]
fn repeated_host_bindings_keep_lexical_shadowing_and_validate_only_free_names() {
    use HostExpressionAst as Ast;
    use carve_lang::ProgramStatement;

    let name = |name: &str| Box::new(Ast::Name(name.into()));
    let add = |left: Box<Ast>, right: Box<Ast>| Ast::Binary {
        operator: "+".into(),
        left,
        right,
    };
    let source = Ast::Program {
        statements: vec![
            ProgramStatement::Bind {
                name: "seen".into(),
                value: Ast::Int(0),
            },
            ProgramStatement::If {
                condition: Ast::Bool(true),
                then_body: vec![
                    ProgramStatement::Bind {
                        name: "input".into(),
                        value: add(name("input"), Box::new(Ast::Int(1))),
                    },
                    ProgramStatement::Assign {
                        name: "seen".into(),
                        value: Ast::Let {
                            binding: "input".into(),
                            value: Box::new(add(name("input"), Box::new(Ast::Int(1)))),
                            body: name("input"),
                        },
                    },
                ],
                else_body: vec![ProgramStatement::Assign {
                    name: "seen".into(),
                    value: Ast::Name("input".into()),
                }],
            },
        ],
        result: Box::new(add(name("seen"), name("input"))),
    };
    let inputs = BTreeMap::from([
        ("input".into(), HostValue::Int(7)),
        (
            "unused".into(),
            HostValue::Variant {
                value_type: Box::new(HostType::Int),
                variant: "invalid".into(),
                fields: BTreeMap::new(),
            },
        ),
    ]);
    let source = CompiledExpression::from_host_ast("scope".into(), source).unwrap();
    let bound = source.bind_host_values(&inputs).unwrap();
    let evaluate = |expression, bindings| {
        evaluate_compiled_host_expression_with_functions(
            expression,
            bindings,
            &HostType::Int,
            &BTreeMap::new(),
            &Cell::new(100),
        )
    };
    assert_eq!(evaluate(&source, &inputs).unwrap(), HostValue::Int(16));
    assert_eq!(
        evaluate(&bound, &BTreeMap::new()).unwrap(),
        HostValue::Int(16)
    );
    assert!(
        CompiledExpression::compile("unused")
            .unwrap()
            .bind_host_values(&inputs)
            .is_err()
    );
}
