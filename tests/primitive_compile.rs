#[test]
fn primitive_compile_tests() {
    let tests = trybuild::TestCases::new();

    // Kernel の署名と関数の入出力型を一致させる。
    tests.compile_fail("tests/ui/primitive_rejects_mismatched_raw_function.rs");
    // TypedAdapter の署名と関数の入力型を一致させる。
    tests.compile_fail("tests/ui/typed_adapter_rejects_mismatched_input.rs");
    // TypedAdapter の署名と関数の出力型を一致させる。
    tests.compile_fail("tests/ui/typed_adapter_rejects_mismatched_output.rs");
    // 明示した署名と関数の入出力型を一致させる。
    tests.compile_fail("tests/ui/primitive_rejects_signature_mismatch.rs");
    // newtype と内部型や、異なる newtype を混同できない。
    tests.compile_fail("tests/ui/primitive_rejects_newtype_confusion.rs");
    // クロージャの基本射は入出力型が一致するときだけ評価できる。
    tests.compile_fail("tests/ui/primitive_rejects_closure_mismatch.rs");
    // 合成では隣接する射の入出力型を一致させる。
    tests.compile_fail("tests/ui/primitive_rejects_compose_mismatch.rs");
    // 合成では内部表現が同じでも異なる newtype を区別する。
    tests.compile_fail("tests/ui/primitive_rejects_compose_newtype.rs");
    // テンソル射の入出力では因子の順序と newtype を検査する。
    tests.compile_fail("tests/ui/primitive_rejects_tensor_mismatch.rs");
    // 余積の入射・分岐では入力型と newtype を検査する。
    tests.compile_fail("tests/ui/primitive_rejects_coproduct_mismatch.rs");
    // 終射の出力は単位であり、合成後の出力型も検査する。
    tests.compile_fail("tests/ui/primitive_rejects_terminal_unit_mismatch.rs");
    // カリー化・適用・非カリー化で引数の型を検査する。
    tests.compile_fail("tests/ui/primitive_rejects_closed_mismatch.rs");
    // 中身が Copy でなければ基本射やカリー化された関数も Copy にならない。
    tests.compile_fail("tests/ui/copy_requires_copy_contents.rs");
}
