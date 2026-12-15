use crate::dsl::ir::{Atom, MorphismFactor, fn_};

/// 正規表現に一致しない値を許可する射を作る。
///
/// 出力は元の値と、禁止されない場合に `true` となる判定の組。
#[allow(clippy::type_complexity)]
pub fn regex_ban<T>(
    pattern: &str,
) -> Result<
    impl MorphismFactor<
        InputObject = Atom<T>,
        OutputObject = Atom<(T, bool)>,
        Input = T,
        Output = (T, bool),
    >,
    regex::Error,
>
where
    T: AsRef<str>,
{
    let regex = regex::Regex::new(pattern)?;
    Ok(fn_(move |value: T| {
        let allowed = !regex.is_match(value.as_ref());
        (value, allowed)
    }))
}
