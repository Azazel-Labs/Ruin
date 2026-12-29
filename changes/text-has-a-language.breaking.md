`TextRun` and `TextSpacing` have a `language`, which the text's nearest `lang` sets. If you make either yourself, add `language: Language::UNKNOWN`. `TextSpacing::chinese_or_japanese` is now `language.chinese_or_japanese()`, and `Spacing::ChineseOrJapanese` is `Spacing::Language`.

<!-- upgrade: none, a compiler finds it -->
