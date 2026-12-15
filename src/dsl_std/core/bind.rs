use crate::dsl::ir::*;

/// 入力値を束縛する構文。
pub trait SyntaxBind<'a, Input: ?Sized + 'a>:
    Eval<Input = &'a Input> + MorphismFactor<InputObject = Atom<&'a Input>> + Sized
{
    /// 値を束縛して、入力を必要としない処理に変換する。
    ///
    /// 射 f: &A → B と大域要素 x: I → &A を合成する。
    ///
    /// f ∘ x: I → B.
    ///
    /// xが入力として扱われる。
    ///
    /// ```
    /// use conlang_generator::dsl::ir::*;
    /// use conlang_generator::dsl_std::core::SyntaxBind;
    ///
    /// let increment = fn_(|x: &i32| *x + 1);
    /// let bound = increment.bind(&41);
    ///
    /// assert_eq!(bound.ev(unit()), 42);
    /// ```
    #[inline]
    fn bind(
        &'a self,
        value: &'a Input,
    ) -> impl SyntaxExecute<Input = Unit, Output = <Self as Eval>::Output>
    + MorphismFactor<InputObject = Unit, OutputObject = Self::OutputObject>
    + 'a {
        comp(self, pt(value))
    }
}

impl<'a, F, Input: ?Sized + 'a> SyntaxBind<'a, Input> for F where
    F: Eval<Input = &'a Input> + MorphismFactor<InputObject = Atom<&'a Input>>
{
}

#[cfg(test)]
mod tests;
