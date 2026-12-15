//! DSLの中間表現。

// この表現をもとにshallow依存を切り離し、将来的にASTやJITなどのバックエンドを実装したい。

use crate::dsl::shallow::*;

use std::marker::PhantomData;

pub use crate::dsl::shallow::Eval;
pub use crate::dsl::shallow::Unit;
pub use crate::dsl::shallow::monoid::AtomicFactor;
pub use crate::dsl::shallow::{
    Atom, CoproductObject, HomObject, MorphismFactor, TensorObject, TypedValue,
    ValueRepresentation, atom, split_tensor, tensor_value,
};

/// 射の評価。
pub trait SyntaxExecute: Eval {
    /// 入力を与えて射を評価する。
    ///
    /// # 使用例
    ///
    /// ```
    /// use conlang_generator::dsl::ir::*;
    ///
    /// let primitive = fn_(|s| s);
    ///
    /// assert_eq!(primitive.ev("cat"), "cat");
    /// ```
    #[inline]
    fn ev(&self, input: Self::Input) -> Self::Output {
        self.eval(input)
    }

    /// 対象を検査し、結果にも対象情報を保持して評価する。
    ///
    /// ```
    /// use conlang_generator::dsl::ir::*;
    ///
    /// let arrow = tens(fn_(|n: i32| n + 1), fn_(|b: bool| !b));
    /// let input = vtens!(atom(41), atom(true));
    /// let output = arrow.ev_typed(input);
    /// let ptens!(number, flag) = output.into_inner();
    /// assert_eq!((number, flag), (42, false));
    /// ```
    fn ev_typed(
        &self,
        input: TypedValue<<Self as MorphismFactor>::InputObject>,
    ) -> TypedValue<<Self as MorphismFactor>::OutputObject>
    where
        Self: MorphismFactor,
    {
        TypedValue::new(self.eval(input.into_inner()))
    }
}

impl<T: Eval> SyntaxExecute for T {}

/// 関数の入出力型を表す。
pub struct FunctionSignature<I, O>(PhantomData<fn(I) -> O>);

impl<I, O> Signature for FunctionSignature<I, O> {
    type Input = I;
    type Output = O;
}

/// 任意の入出力型を持つ`Primitive`。
///
/// `S`が入出力型、`F`が実行する関数型。
pub type TypedPrimitive<S, F = fn(<S as Signature>::Input) -> <S as Signature>::Output> =
    Primitive<TypedAdapter<S, F>>;

/// 入出力型を持つ関数`Primitive`。
///
/// `I`は入力型、`O`は出力型、`F`は関数の型。
pub type FunctionPrimitive<I, O, F = fn(I) -> O> = TypedPrimitive<FunctionSignature<I, O>, F>;

/// 関数から`Primitive`を構築。
///
/// `Fn`を実装する関数を受け取る。
///
/// `I → O`に対応する射の構築。
///
/// # 使用例
///
/// クロージャから構築する。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let primitive = fn_(|neko| match neko {"neko" | "cat" => "meow".to_string(), _ =>
/// "……".to_string()});
///
/// assert_eq!(primitive.ev("neko"), "meow");
/// ```
///
/// 関数項目から構築する。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// fn function(n: i32) -> String {
///   let mut s = String::new();
///
///   if n % 3 == 0 {
///     s.push_str("Meow")
///   }
///
///   if n % 5 == 0 {
///     s.push_str("Woof")
///   }
///
///   match s.as_str() {"" => format!("{n}"), _ => s, }
///
/// }
///
/// let primitive = fn_(function);
///
/// assert_eq!(primitive.ev(15), "MeowWoof");
/// ```
///
/// 型を明示して構築する。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let primitive = fn_::<i32, String, _>(|n| n.to_string());
///
/// assert_eq!(primitive.ev(15), "15");
/// ```
pub const fn fn_<I, O, F>(function: F) -> FunctionPrimitive<I, O, F>
where
    F: Fn(I) -> O,
{
    Primitive::new(TypedAdapter::new(function))
}

/// 入出力の対象を明示して関数を射にする。
///
/// `fn_` と異なり、テンソルなどの構成対象を指定できる。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// type Pair = TensorObject<Atom<i32>, Atom<i32>>;
/// let sum = fn_object::<Pair, Atom<i32>, _>(|ptens!(a, b)| a + b);
/// let combined = tens(sum, id::<bool>());
///
/// assert_eq!(combined.ev(raw_vtens!(2, 3, true)), raw_vtens!(5, true));
/// ```
pub const fn fn_object<I, O, F>(function: F) -> ObjectPrimitive<I, O, F>
where
    I: ValueRepresentation,
    O: ValueRepresentation,
    F: Fn(I::Value) -> O::Value,
{
    ObjectPrimitive::new(function)
}

/// 既存の射をテンソルの一因子として扱う。
///
/// 包んだ射を保ち、評価を委譲する。テンソル射も因子に展開せず、
/// 全体を一因子として扱う。外部の関数は先に `fn_` などで射に変換する。
#[inline]
pub const fn factor<F: Eval>(morphism: F) -> AtomicFactor<F> {
    AtomicFactor::new(morphism)
}

/// `A`の恒等射。
///
/// id_A: A → A.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let identity = id::<i32>();
///
/// assert_eq!(identity.ev(22), 22);
/// ```
#[inline]
pub const fn id<A>() -> Identity<A> {
    Identity::new()
}

/// `State → State + Output` の射を、入力で与えた回数まで繰り返す。
///
/// 入力は `usize ⊗ State`。完了時は右側の値を、上限到達時は最後の状態を
/// 左側に返す。上限が0の場合は射を評価しない。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let step = fn_object::<Atom<u32>, CoproductObject<Atom<u32>, Atom<u32>>, _>(
///     |n| if n == 0 { rinj(n) } else { linj(n - 1) },
/// );
/// let repeat = bounded_iterate(step);
/// assert_eq!(repeat.ev(raw_vtens!(2, 2)), linj(0));
/// assert_eq!(repeat.ev(raw_vtens!(3, 2)), rinj(0));
/// ```
pub fn bounded_iterate<F, State, Output>(step: F) -> BoundedIterate<F, State, Output>
where
    State: ValueRepresentation,
    Output: ValueRepresentation,
    F: MorphismFactor<InputObject = State, OutputObject = CoproductObject<State, Output>>,
{
    BoundedIterate::new(step)
}

/// 構成された対象上の恒等射。
pub const fn id_object<O: ValueRepresentation>() -> ObjectIdentity<O> {
    ObjectIdentity::new()
}

/// 射の合成。
///
/// `then`は左から右への合成、`comp`は右から左への合成。
///
/// - `first.then(second)`は`second ∘ first`。
/// - `second.comp(first)`は`second ∘ first`。
///
/// 合成の型は`A → B`、`B → C`から`A → C`。
pub trait SyntaxCompose: MorphismFactor + Sized {
    /// 次の射を合成。
    ///
    /// `self`の出力型と`next`の入力型が一致する必要がある。
    ///
    /// 合成射は両方の射を所有する。
    ///
    /// self: A → B、next: B → Cについてnext ∘ self: A → C.
    ///
    /// # 使用例
    ///
    /// ```
    /// use conlang_generator::dsl::ir::*;
    ///
    /// let first = fn_(|c: char| c as u32);
    /// let second = fn_(|code: u32| code < 128);
    ///
    /// let pipeline = first.then(second);
    /// assert_eq!(pipeline.ev('猫'), false);
    /// ```
    #[inline]
    fn then<G>(self, next: G) -> Compose<Self, G>
    where
        G: MorphismFactor + Eval<Input = Self::Output>,
        Self::OutputObject: SameObject<G::InputObject>
            + Normalized<Output = <G::InputObject as Normalized>::Output>,
    {
        Compose {
            first: self,
            second: next,
        }
    }

    /// 前の射を合成。
    ///
    /// `previous`の出力型と`self`の入力型が一致する必要がある。
    ///
    /// 合成射は両方の射を所有する。
    ///
    /// previous: A → B、self: B → Cについてself ∘ previous: A → C.
    ///
    /// # 使用例
    ///
    /// ```
    /// use conlang_generator::dsl::ir::*;
    ///
    /// let previous = fn_(|c: char| c as u32);
    /// let next = fn_(|code: u32| code < 128);
    ///
    /// let pipeline = next.comp(previous);
    /// assert_eq!(pipeline.ev('猫'), false);
    /// ```
    #[inline]
    fn comp<G>(self, previous: G) -> Compose<G, Self>
    where
        G: MorphismFactor + Eval<Output = Self::Input>,
        G::OutputObject: SameObject<Self::InputObject>
            + Normalized<Output = <Self::InputObject as Normalized>::Output>,
    {
        Compose {
            first: previous,
            second: self,
        }
    }
}

impl<T: MorphismFactor> SyntaxCompose for T {}

/// 2つの射右から左の順序で合成。
///
/// `f`の出力型と、`g`の入力型が一致する必要がある。
///
/// `comp(g, f)`はg ∘ f: A → Cを表す。
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let first = fn_(|c: char| c as u32);
/// let second = fn_(|code: u32| code < 128);
///
/// let pipeline = comp(second, first);
/// assert_eq!(pipeline.ev('猫'), false);
/// ```
#[inline]
pub const fn comp<G, F>(second: G, first: F) -> Compose<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Input = F::Output>,
    F::OutputObject:
        SameObject<G::InputObject> + Normalized<Output = <G::InputObject as Normalized>::Output>,
{
    Compose { first, second }
}

/// 2つの射を左から右の順序で合成。
///
/// `f`の出力型と、`g`の入力型が一致する必要がある。
///
/// `pipe(f, g)`はg ∘ fに相当する。
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let first = fn_(|c: char| c as u32);
/// let second = fn_(|code: u32| code < 128);
///
/// let pipeline = pipe(first, second);
/// assert_eq!(pipeline.ev('猫'), false);
/// ```
#[inline]
pub const fn pipe<F, G>(first: F, second: G) -> Compose<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Input = F::Output>,
    F::OutputObject:
        SameObject<G::InputObject> + Normalized<Output = <G::InputObject as Normalized>::Output>,
{
    Compose { first, second }
}

/// `pipe!`の内部実装。
#[doc(hidden)]
#[macro_export]
macro_rules! __pipe_fold {
    (@fold $acc:expr;) => {
        $acc
    };

    (@fold $acc:expr; $next:expr $(, $rest:expr)*) => {
        $crate::dsl::ir::__pipe_fold!(
            @fold $crate::dsl::ir::pipe($acc, $next);
            $($rest),*
        )
    };
}

#[doc(hidden)]
pub use crate::__pipe_fold;

/// 複数の射を左から右の順序で合成。
///
/// `pipe!(f, g, h)`は`pipe(pipe(f, g), h)`に相当する。
///
/// f: A → B, g: B → C, h: C → D.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let first = fn_(|c: char| c as u32);
/// let second = fn_(|code: u32| code < 128);
/// let third = fn_(|is_ascii: bool| if is_ascii { "ASCII" } else { "Unicode" });
///
/// let pipeline = pipe!(first, second, third);
/// assert_eq!(pipeline.ev('猫'), "Unicode");
/// ```
#[macro_export]
macro_rules! pipe {
    ($first:expr $(, $rest:expr)* $(,)?) => {
        $crate::dsl::ir::__pipe_fold!(@fold $first; $($rest),*)
    };
}

pub use crate::pipe;

/// 射のテンソル。
///
/// f: A → B, g: C → Dについてf ⊗ g: A ⊗ C → B ⊗ D.
pub trait SyntaxTensor: IntoTensor + Sized {
    /// 射のテンソル。
    ///
    /// 各射の入力と出力は、それぞれテンソルとして纏められる。
    ///
    /// f: A → B, g: C → Dからf ⊗ g: A ⊗ C → B ⊗ D.
    #[inline]
    fn tens<R>(
        self,
        right: R,
    ) -> TensorMap<<Self::Morphisms as MorphismAppend<R::Morphisms>>::Output>
    where
        R: IntoTensor,
        Self::Morphisms: MorphismAppend<R::Morphisms>,
    {
        TensorMap::new(self, right)
    }
}

impl<F: IntoTensor> SyntaxTensor for F {}

/// 射のテンソル。
///
/// f: A → B、g: C → Dについてf ⊗ g: A ⊗ C → B ⊗ D.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let left = fn_(|x: i32| x + 1);
/// let right = fn_(|y: i32| y * 2);
/// let tensor = tens(left, right);
///
/// assert_eq!(tensor.ev(raw_vtens!(5, 3)), raw_vtens!(6, 6));
/// ```
#[inline]
#[allow(private_bounds)]
pub fn tens<L, R>(
    left: L,
    right: R,
) -> TensorMap<<L::Morphisms as MorphismAppend<R::Morphisms>>::Output>
where
    L: IntoTensor,
    R: IntoTensor,
    L::Morphisms: MorphismAppend<R::Morphisms>,
{
    TensorMap::new(left, right)
}

/// `raw_vtens!`の内部実装。
///
/// 直書きのネストした`raw_vtens!`を展開し、値を左結合に正規化する。
#[doc(hidden)]
#[macro_export]
macro_rules! __vtens_normalize {
    (@parse $acc:expr;) => {
        $acc
    };

    (@parse $acc:expr; , $($rest:tt)*) => {
        $crate::__vtens_normalize! {
            @parse $acc; $($rest)*
        }
    };

    (@parse $acc:expr; raw_vtens!($($inner:tt)*), $($rest:tt)*) => {
        $crate::__vtens_normalize! {
            @parse $acc; $($inner)*, $($rest)*
        }
    };

    (@parse $acc:expr; raw_vtens!($($inner:tt)*)) => {
        $crate::__vtens_normalize! {
            @parse $acc; $($inner)*
        }
    };

    (@parse $acc:expr; $head:expr, $($rest:tt)*) => {
        $crate::__vtens_normalize! {
            @parse $crate::dsl::shallow::Snoc($acc, $head);
            $($rest)*
        }
    };

    (@parse $acc:expr; $head:expr) => {
        $crate::dsl::shallow::Snoc($acc, $head)
    };
}

/// 射を左から順にテンソル。
///
/// 複数の射を指定すると、左から順にテンソル積を構築する。
///
/// f₁: A₁ → B₁, …, fₙ: Aₙ → Bₙについて
/// f₁ ⊗ ⋯ ⊗ fₙ: A₁ ⊗ ⋯ ⊗ Aₙ → B₁ ⊗ ⋯ ⊗ Bₙ.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let first = fn_(|x: i32| x + 1);
/// let second = fn_(|y: String| format!("{}_meow", y));
/// let tensor = tens!(first, second);
///
/// assert_eq!(tensor.ev(raw_vtens!(5, "neko".to_string())), raw_vtens!(6, "neko_meow".to_string()));
/// ```
#[macro_export]
macro_rules! tens {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        use $crate::dsl::shallow::{IntoTensor, MorphismAppend};

        let factors = ($x).into_tensor().into_inner();
        $(
            let factors = <_ as MorphismAppend<_>>::append(
                factors,
                ($rest).into_tensor().into_inner(),
            );
        )*
        $crate::dsl::shallow::TensorMap::from_morphisms(factors)
    }};
}

pub use crate::tens;

/// 対象を伴わない生のテンソル値を構築する。
///
/// 変数は一要素として扱う。対象情報を保つには [`vtens!`] を使う。
#[macro_export]
macro_rules! raw_vtens {
    () => {
        $crate::dsl::shallow::Nil
    };
    ($single:expr $(,)?) => {
        $single
    };
    ($($input:tt)*) => {
        $crate::__vtens_normalize! {
            @parse $crate::dsl::shallow::Nil;
            $($input)*
        }
    };
}

pub use crate::raw_vtens;

#[doc(hidden)]
pub fn __typed_tensor_value<V: TensorOperand>(value: V) -> TypedValue<V::Object> {
    value.into_typed()
}

/// 対象情報を保ってテンソル値を結合する。
///
/// 一葉には `atom` を使う。変数の構成も正規化され、単位は取り除かれる。
/// 射や `ptens!` に渡す生の値は `into_inner()` で取り出せる。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let pair = vtens!(atom(1), atom(true));
/// let triple = vtens!(pair, atom('x'));
/// let ptens!(number, flag, letter) = triple.into_inner();
/// assert_eq!((number, flag, letter), (1, true, 'x'));
/// ```
#[macro_export]
macro_rules! vtens {
    (@typed $($input:tt)*) => {
        $crate::vtens!($($input)*)
    };
    () => {
        $crate::dsl::ir::TypedValue::<$crate::dsl::ir::Unit>::new($crate::dsl::ir::unit())
    };
    ($single:expr $(,)?) => {
        $crate::dsl::ir::__typed_tensor_value($single)
    };
    ($first:expr, $second:expr $(, $rest:expr)* $(,)?) => {
        $crate::vtens!($crate::dsl::ir::tensor_value(
            $crate::dsl::ir::__typed_tensor_value($first),
            $crate::dsl::ir::__typed_tensor_value($second)
        ) $(, $rest)*)
    };
}

pub use crate::vtens;

/// テンソルの型表現。
///
/// 型は左結合で構築される。
///
/// A ⊗ B ⊗ Cに対応する型表現。
///
/// 空の指定`Tens!()`は`unit()`となる。
/// `Tens!(@object 対象)` は構成対象の正規化された値型を表す。
/// 通常の形式では、引数の型を各 Atom の値型として扱う。
/// `Tens!(@objects 対象, ...)` は対象をテンソル結合した正規化済み対象型を表す。
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// type Values = Tens!(i32, String, bool);
///
/// let values: Values = raw_vtens!(42, "hello".to_string(), true);
/// let ptens!(a, b, c) = values;
///
/// assert_eq!(a, 42);
/// assert_eq!(b, "hello");
/// assert_eq!(c, true);
/// ```
///
/// 対象を指定して結合する。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// type Pair = Tens!(@objects Atom<i32>, Atom<bool>);
/// type Triple = Tens!(@objects Pair, Atom<char>);
/// let values: TypedValue<Triple> = vtens!(atom(7), atom(true), atom('x'));
/// ptens!(@typed values; pair: Pair, letter: Atom<char>);
/// ptens!(@typed pair; number: Atom<i32>, flag: Atom<bool>);
/// assert_eq!((number.into_inner(), flag.into_inner(), letter.into_inner()), (7, true, 'x'));
/// ```
///
/// 対象の代わりに生の Rust 型を指定することはできない。
///
/// ```compile_fail
/// use conlang_generator::dsl::ir::*;
/// type Invalid = Tens!(@objects i32, Atom<bool>);
/// let _: Option<Invalid> = None;
/// ```
#[macro_export]
macro_rules! Tens {
    (@objects) => {
        $crate::dsl::ir::Unit
    };
    (@objects $first:ty $(, $rest:ty)* $(,)?) => {
        $crate::dsl::ir::TensorObject<$first, $crate::Tens!(@objects $($rest),*)>
    };
    (@object $object:ty) => {
        <$object as $crate::dsl::shallow::ObjectValue>::Value
    };
    () => {
        $crate::dsl::shallow::Nil
    };
    ($single:ty $(,)?) => {
        $single
    };
    ($first:ty $(, $rest:ty)* $(,)?) => {
        $crate::Tens!(@acc $crate::dsl::shallow::Snoc<$crate::dsl::shallow::Nil, $first> $(, $rest)*)
    };
    (@acc $acc:ty) => {
        $acc
    };
    (@acc $acc:ty, $next:ty $(, $rest:ty)*) => {
        $crate::Tens!(@acc $crate::dsl::shallow::Snoc<$acc, $next> $(, $rest)*)
    };
}

pub use Tens;

/// テンソル値を分解するためのパターンを構築。
///
/// `raw_vtens!`と同様左結合の構造に対応する。
/// 直書きの `ptens!` は展開される。パターン中の名前は新しい束縛であり、
/// 既存変数の構造から分割位置を推測しない。対象を指定した分割には
/// `ptens!(@typed 値; 名前: 対象, ...)` または [`split_tensor`] を使う。
/// 型付き形式の束縛はそれぞれ `TypedValue` である。
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let values = raw_vtens!(1, 2, 3);
/// let ptens!(a, b, c) = values;
///
/// assert_eq!(a, 1);
/// assert_eq!(b, 2);
/// assert_eq!(c, 3);
/// ```
///
/// 型付き形式は文として使い、分割後も対象情報を保持する。
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let values = vtens!(atom(1), atom(true), atom('x'));
/// ptens!(@typed values; number: Atom<i32>, flag: Atom<bool>, letter: Atom<char>);
/// assert_eq!((number.into_inner(), flag.into_inner(), letter.into_inner()), (1, true, 'x'));
/// ```
#[macro_export]
macro_rules! ptens {
    (@typed $value:expr;) => {
        let _: $crate::dsl::ir::TypedValue<$crate::dsl::ir::Unit> = $value;
    };
    (@typed $value:expr; $name:ident: $object:ty $(,)?) => {
        let $name: $crate::dsl::ir::TypedValue<$object> = $value;
    };
    (@typed $value:expr; $first:ident: $object:ty, $($rest:ident: $rest_object:ty),+ $(,)?) => {
        let ($first, __tensor_rest) = $crate::dsl::ir::split_tensor::<
            $object,
            $crate::Tens!(@objects $($rest_object),+),
        >($value);
        $crate::ptens!(@typed __tensor_rest; $($rest: $rest_object),+);
    };
    (@acc $acc:pat_param) => {
        $acc
    };
    (@acc $acc:pat_param, $next:pat_param $(, $rest:pat_param)*) => {
        $crate::dsl::ir::ptens! {
            @acc $crate::dsl::shallow::Snoc($acc, $next)
            $(, $rest)*
        }
    };
    ($single:pat_param $(,)?) => {
        $single
    };
    ($($input:tt)*) => {
        $crate::__ptens_normalize! {
            @parse [$crate::dsl::shallow::Nil];
            $($input)*
        }
    };
}

pub use crate::ptens;

#[macro_export]
macro_rules! __ptens_normalize {
    (@parse [$acc:pat_param];) => {
        $acc
    };

    (@parse [$acc:pat_param]; , $($rest:tt)*) => {
        $crate::__ptens_normalize! {
            @parse [$acc]; $($rest)*
        }
    };

    (@parse [$acc:pat_param]; ptens!($($inner:tt)*), $($rest:tt)*) => {
        $crate::__ptens_normalize! {
            @parse [$acc]; $($inner)*, $($rest)*
        }
    };

    (@parse [$acc:pat_param]; ptens!($($inner:tt)*)) => {
        $crate::__ptens_normalize! {
            @parse [$acc]; $($inner)*
        }
    };

    (@parse [$acc:pat_param]; $head:pat_param, $($rest:tt)*) => {
        $crate::__ptens_normalize! {
            @parse [$crate::dsl::shallow::Snoc($acc, $head)];
            $($rest)*
        }
    };

    (@parse [$acc:pat_param]; $head:pat_param) => {
        $crate::dsl::shallow::Snoc($acc, $head)
    };
}

/// A ⊗ BとB ⊗ Aを入れ替える対称射。
///
/// σ_{A,B}: A ⊗ B → B ⊗ A.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let swap = tswp::<i32, String>();
/// let values = raw_vtens!(42, "hello".to_string());
/// let swapped = swap.ev(values);
/// let ptens!(b, a) = swapped;
///
/// assert_eq!(a, 42);
/// assert_eq!(b, "hello".to_string());
/// ```
#[inline]
pub const fn tswp<A, B>() -> Symmetry<A, B> {
    Symmetry::new()
}

/// 構成された対象同士を入れ替える対称射。
pub const fn tswp_object<L, R>() -> ObjectSymmetry<L, R> {
    ObjectSymmetry::new()
}

/// 単位対象。
///
/// I.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let discard = term::<&str>();
///
/// assert_eq!(discard.ev("hello"), unit());
/// ```
#[inline]
pub const fn unit() -> Unit {
    Nil
}

/// 2つの射の余積。
///
/// f: A → B、g: C → Dについて
/// f + g: A + C → B + D.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let number = fn_(|n: i32| n * 2);
/// let text = fn_(|s: String| s.len());
///
/// let combined = coprod(number, text);
///
/// assert_eq!(
///     combined.ev(linj::<i32, String>(21)),
///     linj::<i32, usize>(42),
/// );
///
/// assert_eq!(
///     combined.ev(rinj::<i32, String>("meow".to_string())),
///     rinj::<i32, usize>(4),
/// );
/// ```
#[inline]
#[allow(clippy::type_complexity)]
pub fn coprod<F, G>(
    left: F,
    right: G,
) -> Copair<
    Compose<F, Inl<F::OutputObject, G::OutputObject>>,
    Compose<G, Inr<F::OutputObject, G::OutputObject>>,
>
where
    F: MorphismFactor,
    G: MorphismFactor,
{
    copair(pipe(left, Inl::new()), pipe(right, Inr::new()))
}

/// 余積の左側への注入射。
///
/// ι₁: L → L + R.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let number = fn_(|n: i32| n * 2);
/// let text = fn_(|s: String| s.parse::<i32>().unwrap());
/// let dispatch = copair(number, text);
///
/// let inject = inl::<i32, String>();
/// let composed = dispatch.comp(inject);
///
/// assert_eq!(composed.ev(21), 42);
/// ```
#[inline]
pub const fn inl<L, R>() -> Inl<Atom<L>, Atom<R>> {
    Inl::new()
}

/// 構成された対象を含めて、余積の左側への注入射を構築する。
pub const fn inl_object<L: ValueRepresentation, R: ValueRepresentation>() -> Inl<L, R> {
    Inl::new()
}

/// 余積の右側への注入射。
///
/// ι₂: R → L + R.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let number = fn_(|n: i32| n * 2);
/// let text = fn_(|s: String| s.parse::<i32>().unwrap());
/// let dispatch = copair(number, text);
///
/// let inject = inr::<i32, String>();
/// let composed = dispatch.comp(inject);
///
/// assert_eq!(composed.ev("21".to_string()), 21);
/// ```
#[inline]
pub const fn inr<L, R>() -> Inr<Atom<L>, Atom<R>> {
    Inr::new()
}

/// 構成された対象を含めて、余積の右側への注入射を構築する。
pub const fn inr_object<L: ValueRepresentation, R: ValueRepresentation>() -> Inr<L, R> {
    Inr::new()
}

/// 余積の普遍射。
///
/// f: A → C, g: B → Cについて[f, g]: A + B → C.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let number = fn_(|n: i32| n * 2);
/// let text = fn_(|s: String| s.parse::<i32>().unwrap());
/// let dispatch = copair(number, text);
///
/// let inject_l = inl::<i32, String>();
/// let composed_l = dispatch.comp(inject_l);
/// let inject_r = inr::<i32, String>();
/// let composed_r = dispatch.comp(inject_r);
///
/// assert_eq!(composed_l.ev(21), 42);
/// assert_eq!(composed_r.ev("21".to_string()), 21);
/// ```
#[inline]
pub const fn copair<F, G>(left: F, right: G) -> Copair<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Output = F::Output>,
    F::OutputObject:
        SameObject<G::OutputObject> + Normalized<Output = <G::OutputObject as Normalized>::Output>,
{
    Copair::new(left, right)
}

pub type CoproductSymmetry<A, B> = Copair<Inr<Atom<B>, Atom<A>>, Inl<Atom<B>, Atom<A>>>;

/// 余積の対称射。
///
/// σ⁺_{A,B}: A + B → B + A.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let swap = cswp::<i32, String>();
///
/// let left = swap.ev(linj::<i32, String>(42));
/// let right = swap.ev(rinj::<i32, String>("meow".to_string()));
///
/// assert_eq!(left, rinj::<String, i32>(42));
/// assert_eq!(right, linj::<String, i32>("meow".to_string()));
/// ```
#[inline]
pub const fn cswp<A, B>() -> CoproductSymmetry<A, B> {
    Copair::new(Inr::new(), Inl::new())
}

/// 余積の左側への値の注入。
///
/// x ↦ ι₁(x).
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let dispatch = copair(
///     fn_(|n: i32| n * 2),
///     fn_(|s: String| s.parse::<i32>().unwrap()),
/// );
/// let value = linj::<i32, String>(21);
///
/// assert_eq!(dispatch.ev(value), 42);
/// ```
#[inline]
pub const fn linj<L, R>(value: L) -> Coproduct<L, R> {
    Coproduct::Inl(value)
}

/// 余積の右側への値の注入。
///
/// y ↦ ι₂(y).
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let dispatch = copair(
///     fn_(|n: i32| n * 2),
///     fn_(|s: String| s.parse::<i32>().unwrap()),
/// );
/// let value = rinj::<i32, String>("21".to_string());
///
/// assert_eq!(dispatch.ev(value), 21);
/// ```
#[inline]
pub const fn rinj<L, R>(value: R) -> Coproduct<L, R> {
    Coproduct::Inr(value)
}

/// 終対象への唯一の射。
///
/// !_A: A → 1.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let discard = term::<i32>();
///
/// assert_eq!(discard.ev(22), unit());
/// ```
#[inline]
pub const fn term<A>() -> TerminalMap<A> {
    TerminalMap::new()
}

/// 構成された対象から単位対象への終射。
pub const fn term_object<O: ValueRepresentation>() -> ObjectTerminal<O> {
    ObjectTerminal::new()
}

/// 終対象からの射。
///
/// `B`の点を参照として返す。
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let value = 42;
/// let create = pt(&value);
///
/// assert_eq!(*create.ev(unit()), 42);
/// ```
#[inline]
pub const fn pt<B>(value: &B) -> Point<'_, B>
where
    B: ?Sized,
{
    Point::new(value)
}

/// モノイダル閉構造。
pub trait SyntaxClosed: MorphismFactor {
    /// 射のカリー化。
    ///
    /// f: A ⊗ B → CからΛ(f): A → (B ⊸ C)への変換。
    ///
    /// 元の射への参照を保持。
    ///
    /// # 使用例
    ///
    /// ```
    /// use conlang_generator::dsl::ir::*;
    ///
    /// let morphism = fn_object::<TensorObject<Atom<i32>, Atom<i32>>, Atom<i32>, _>(
    ///     |ptens!(x, y)| x - y,
    /// );
    /// let curried = morphism.curry::<i32>();
    ///
    /// let function = curried.ev(10);
    /// let applied = apply::<_, i32, i32>();
    ///
    /// assert_eq!(applied.ev(raw_vtens!(function, 3)), 7);
    /// ```
    fn curry<A>(&self) -> Curry<'_, Self, Atom<A>>
    where
        Self: Sized,
        Self::InputObject: CurryObject<Atom<A>>,
    {
        Curry::new(self)
    }

    /// 構成された対象を引数としてカリー化する。
    fn curry_object<A>(&self) -> Curry<'_, Self, A>
    where
        Self: Sized,
        A: ValueRepresentation,
        Self::InputObject: CurryObject<A>,
    {
        Curry::new(self)
    }

    /// 射の非カリー化。
    ///
    /// f: A → (B ⊸ C)からΛ⁻¹(f): A ⊗ B → Cへの変換。
    ///
    /// 元の射への参照を保持。
    ///
    /// # 使用例
    ///
    /// ```
    /// use conlang_generator::dsl::ir::*;
    ///
    /// let morphism = fn_object::<TensorObject<Atom<i32>, Atom<i32>>, Atom<i32>, _>(
    ///     |ptens!(x, y)| x - y,
    /// );
    /// let curried = morphism.curry::<i32>();
    /// let uncurried = curried.uncurry();
    ///
    /// assert_eq!(uncurried.ev(raw_vtens!(10, 3)), 7);
    /// ```
    #[allow(clippy::type_complexity)]
    fn uncurry<'a, A, B, Impl>(
        &'a self,
    ) -> Compose<
        TensorMap<
            <<&'a Self as IntoTensor>::Morphisms as MorphismAppend<Single<Identity<A>>>>::Output,
        >,
        Apply<Impl, A, B>,
    >
    where
        Self: Sized
            + MorphismFactor<OutputObject = HomObject<Atom<A>, Atom<B>, Impl>>
            + Eval<Output = Function<Hom<A, B>, Impl>>,
        Impl: Callable<A, Output = B>,
        &'a Self: IntoTensor,
        <&'a Self as IntoTensor>::Morphisms: MorphismAppend<Single<Identity<A>>>,
    {
        let morphisms = <_ as MorphismAppend<Single<Identity<A>>>>::append(
            <&Self as IntoTensor>::into_tensor(self).into_inner(),
            Identity::<A>::new().into_tensor().into_inner(),
        );

        Compose::new(
            TensorMap::from_morphisms(morphisms),
            Apply::<Impl, A, B>::new(),
        )
    }

    /// 構成された対象を持つ Hom の非カリー化。
    #[allow(clippy::type_complexity)]
    fn uncurry_object<'a, A, B, Impl>(
        &'a self,
    ) -> Compose<
        TensorMap<
            <<&'a Self as IntoTensor>::Morphisms as MorphismAppend<
                Single<ObjectIdentity<A>>,
            >>::Output,
        >,
        ApplyObject<Impl, A, B>,
    >
    where
        A: ValueRepresentation,
        B: ValueRepresentation,
        Self: Sized
            + MorphismFactor<OutputObject = HomObject<A, B, Impl>>
            + Eval<Output = Function<Hom<A::Value, B::Value>, Impl>>,
        Impl: Callable<A::Value, Output = B::Value>,
        &'a Self: IntoTensor,
        <&'a Self as IntoTensor>::Morphisms:
            MorphismAppend<Single<ObjectIdentity<A>>>,
{
        let morphisms = <_ as MorphismAppend<Single<ObjectIdentity<A>>>>::append(
            <&Self as IntoTensor>::into_tensor(self).into_inner(),
            id_object::<A>().into_tensor().into_inner(),
        );
        Compose::new(
            TensorMap::from_morphisms(morphisms),
            ApplyObject::<Impl, A, B>::new(),
        )
    }
}

impl<F: MorphismFactor> SyntaxClosed for F {}

/// 内部Hom対象の評価射。
///
/// ev_{A,B}: (A ⊸ B) ⊗ A → B.
///
/// # 使用例
///
/// ```
/// use conlang_generator::dsl::ir::*;
///
/// let morphism = fn_object::<TensorObject<Atom<i32>, Atom<i32>>, Atom<i32>, _>(
///     |ptens!(x, y)| x - y,
/// );
/// let function = morphism.curry::<i32>().ev(10);
/// let argument = 3;
/// let applied = apply::<_, i32, i32>();
/// let output = applied.ev(raw_vtens!(function, argument));
///
/// assert_eq!(output, 7);
/// ```
#[inline]
pub const fn apply<Impl, A, B>() -> Apply<Impl, A, B> {
    Apply::new()
}

/// 構成された入出力対象を持つ Hom を評価する。
#[inline]
pub const fn apply_object<Impl, A, B>() -> ApplyObject<Impl, A, B> {
    ApplyObject::new()
}

#[cfg(test)]
mod tests;
