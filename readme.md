# Conlang Generator

人工言語の生成・解析を行うための生成システムです！

## Overview

人工言語を構成する語や構造、人工言語そのものを、定義された生成規則に基づいて生成します！

生成は、候補の生成・評価・選択・状態更新などの処理を組み合わせて構成します！

## Example

重み付きで子音と母音を選び、人工言語の語を生成できます。

```rust
use conlang_generator::dsl_std::common::{
    ChaCha8, WeightedChoice, on_random, on_weighted,
};

fn main() {
    let generation = on_random::<ChaCha8>()
        .seed(42)
        .sample(on_weighted([('p', 5), ('t', 4), ('k', 3)]), WeightedChoice)
        .choose_next(['a', 'i', 'u'])
        .join_next();

    let (word, _next_state) = generation.ev(());
    println!("weighted onset: {word}");
}
```

出力結果:

```text
weighted onset: pi
```

## Development

現在は設計・実装を進めている段階です。

実装では Rust を使用しています。

## Status

開発中です。API・データ構造・生成機構は今後変更される可能性があります。
ぜひ、安定版開発にご協力ください！
