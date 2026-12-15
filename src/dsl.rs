//! 関数型のようなDSL。.

//AST形式の他、DAG形式など様々な具体的実現を用意してなるべく軽量に動かしたい目標がある.

pub mod ir;
pub mod shallow;

pub use ir::{
    Atom, CoproductObject, Eval, FunctionPrimitive, FunctionSignature, HomObject, SyntaxClosed,
    SyntaxCompose, SyntaxExecute, SyntaxTensor, TensorObject, TypedPrimitive, TypedValue,
    ValueRepresentation, apply, apply_object, atom, comp, copair, cswp, fn_, fn_object, id,
    id_object, inl, inl_object, inr, inr_object, linj, rinj, split_tensor, tens, tensor_value,
    term, term_object, tswp, tswp_object, unit,
};
