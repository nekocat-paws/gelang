//! DSLでコアとなる構造。
//!
//! 所有権システムは、変数を排他的に利用したり、消費することがあるため、
//! 複製を許すカルテシアン閉圏を採用しない。
//!
//! 余直積を持つ、アフィン対称モノイダル閉圏の構造による、
//! 浅い埋め込み(shallow embedding)とする。

pub mod category;
pub mod closed;
pub mod coproduct;
pub mod eval;
pub mod monoid;
pub mod primitive;

mod algebra;
mod private;

#[cfg(test)]
mod tests;

pub use category::{BoundedIterate, Compose, Identity, ObjectIdentity};
pub use closed::{
    Apply, ApplyObject, Callable, Curried, Curry, CurryInput, CurryObject, CurryPrefix, Function,
    Hom, HomObject,
};
pub use coproduct::{Copair, Coproduct, CoproductObject, Inl, Inr};
pub use eval::Eval;
pub use monoid::{
    Atom, IntoTensor, MorphismAppend, MorphismColumn, MorphismFactor, Nil, Normalized,
    ObjectAppend, ObjectColumn, ObjectSplit, ObjectSymmetry, ObjectTerminal, ObjectValue, Point,
    SameObject, Single, Snoc, Symmetry, TensorMap, TensorMorphisms, TensorObject, TensorObjects,
    TensorOperand, TensorValue, Terminal, TerminalMap, TypedValue, Unit, ValueAppend, ValueColumn,
    ValueRepresentation, ValueTensor, atom, split_tensor, tensor_value,
};
pub use primitive::{Adapter, Kernel, ObjectPrimitive, Primitive, Signature, TypedAdapter};
