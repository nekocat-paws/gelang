#[test]
fn rejects_invalid_type_combinations() {
    let tests = trybuild::TestCases::new();

    // 構成の型検査をここにまとめ、基本射の構築は primitive_compile.rs で検証する。
    // 合成では前の射の出力と次の射の入力を一致させる。
    tests.compile_fail("tests/ui/compose.rs");
    // 生の値型が同じでも、Atom とテンソル対象は合成できない。
    tests.compile_fail("tests/ui/compose_atom_and_tensor.rs");
    // 生の値型が同じでも、Atom と余積対象は合成できない。
    tests.compile_fail("tests/ui/compose_atom_and_coproduct.rs");
    // テンソルの生値を包む Atom はカリー化のために分解できない。
    tests.compile_fail("tests/ui/curry_atomic_tensor.rs");
    // 対象列の要素として生の Rust 型を受け付けない。
    tests.compile_fail("tests/ui/object_column_rejects_raw_types.rs");
    // 余積の分岐の出力は、生値型だけでなく対象も一致させる。
    tests.compile_fail("tests/ui/copair_object_mismatch.rs");
    // 余積の分岐の出力型を一致させる。
    tests.compile_fail("tests/ui/copair.rs");
    // テンソル射の入力因子の型と順序を検査する。
    tests.compile_fail("tests/ui/tensor.rs");
    // テンソル射の入力因子の数を検査する。
    tests.compile_fail("tests/ui/tensor_rejects_factor_count_mismatch.rs");
    // 型付き値の結合に、Atom で包まない生値を渡せない。
    tests.compile_fail("tests/ui/vtens_rejects_unwrapped_value.rs");
    // テンソル射の型付き評価に、テンソル生値を包んだ Atom を渡せない。
    tests.compile_fail("tests/ui/typed_eval_rejects_atomic_tensor.rs");
    // テンソル生値を包んだ Atom を型付き分割で展開できない。
    tests.compile_fail("tests/ui/typed_pattern_rejects_atomic_tensor.rs");
    // 分割先の対象が元の因子と一致しなければ分割できない。
    tests.compile_fail("tests/ui/split_tensor_rejects_wrong_object.rs");
    // 関数ポインタの入力型と出力型は指定した基本射の型に一致させる。
    tests.compile_fail("tests/ui/function_primitive_rejects_mismatched_function_pointer.rs");
}
