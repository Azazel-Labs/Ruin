// Adapted from the stylesheet in W3C Ready-made Counter Styles, excluding the styles in data.rs.
// https://w3c.github.io/predefined-counter-styles/ — see LICENSE-counter-styles.
// A space separates symbols, including those made up of more than one code point.
use super::{
    Preset,
    PresetSystem::{Additive, Sequence},
    SymbolsSystem,
};
pub(super) const DATA: &[Preset] = &[
    Preset {
        name: "adlam",
        system: Sequence(SymbolsSystem::Numeric, 1, "𞥐 𞥑 𞥒 𞥓 𞥔 𞥕 𞥖 𞥗 𞥘 𞥙"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "afar",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ ሐ መ ረ ሰ በ ተ ነ አ ከ ወ ዐ የ ደ ዸ ገ ጸ ፈ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "agaw",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ረ ሰ ሸ ቀ ቐ በ ቨ ተ ቸ ነ ኘ ጀ ገ ጘ ጠ ጨ ጰ ጸ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "ancient-tamil",
        system: Additive(&[
            (9000, "௯௲"),
            (8000, "௮௲"),
            (7000, "௭௲"),
            (6000, "௬௲"),
            (5000, "௫௲"),
            (4000, "௪௲"),
            (3000, "௩௲"),
            (2000, "௨௲"),
            (1000, "௲"),
            (900, "௯௱"),
            (800, "௮௱"),
            (700, "௭௱"),
            (600, "௬௱"),
            (500, "௫௱"),
            (400, "௪௱"),
            (300, "௩௱"),
            (200, "௨௱"),
            (100, "௱"),
            (90, "௯௰"),
            (80, "௮௰"),
            (70, "௭௰"),
            (60, "௬௰"),
            (50, "௫௰"),
            (40, "௪௰"),
            (30, "௩௰"),
            (20, "௨௰"),
            (10, "௰"),
            (9, "௯"),
            (8, "௮"),
            (7, "௭"),
            (6, "௬"),
            (5, "௫"),
            (4, "௪"),
            (3, "௩"),
            (2, "௨"),
            (1, "௧"),
        ]),
        range: Some((1, 9999)),
        ..Preset::DEFAULT
    },
    Preset {
        name: "arabic-abjad",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "ا ب ج د ه\u{200d} و ز ح ط ي ك ل م ن س ع ف ص ق ر ش ت ث خ ذ ض ظ غ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "ari",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ በ ቨ ተ ቸ ነ ጀ ገ ጨ ፀ ፐ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "balinese",
        system: Sequence(SymbolsSystem::Numeric, 1, "᭐ ᭑ ᭒ ᭓ ᭔ ᭕ ᭖ ᭗ ᭘ ᭙"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "bamum",
        system: Sequence(SymbolsSystem::Numeric, 1, "ꛯ ꛦ ꛧ ꛨ ꛩ ꛪ ꛫ ꛬ ꛭ ꛮ"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "bangla",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ক খ গ ঘ ঙ চ ছ জ ঝ ঞ ট ঠ ড ড় ঢ ঢ় ণ ত ৎ থ দ ধ ন প ফ ব ভ ম য য় র ল শ ষ স হ",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "binary",
        system: Sequence(SymbolsSystem::Numeric, 1, "0 1"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "blin",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ሰ ሸ ረ ቀ ቐ በ ተ ነ ጀ ገ ጘ ጠ ጨ ፈ ቸ ኘ ጸ ጰ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "bodo",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "circled-decimal",
        system: Sequence(
            SymbolsSystem::Fixed,
            0,
            "⓪ ① ② ③ ④ ⑤ ⑥ ⑦ ⑧ ⑨ ⑩ ⑪ ⑫ ⑬ ⑭ ⑮ ⑯ ⑰ ⑱ ⑲ ⑳ ㉑ ㉒ ㉓ ㉔ ㉕ ㉖ ㉗ ㉘ ㉙ ㉚ ㉛ ㉜ ㉝ ㉞ ㉟ ㊱ ㊲ ㊳ ㊴ ㊵ ㊶ ㊷ ㊸ ㊹ ㊺ ㊻ ㊼ ㊽ ㊾ ㊿",
        ),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "circled-ideograph",
        system: Sequence(SymbolsSystem::Fixed, 1, "㊀ ㊁ ㊂ ㊃ ㊄ ㊅ ㊆ ㊇ ㊈ ㊉"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "circled-katakana",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "㋐ ㋑ ㋒ ㋓ ㋔ ㋕ ㋖ ㋗ ㋘ ㋙ ㋚ ㋛ ㋜ ㋝ ㋞ ㋟ ㋠ ㋡ ㋢ ㋣ ㋤ ㋥ ㋦ ㋧ ㋨ ㋩ ㋪ ㋫ ㋬ ㋭ ㋮ ㋯ ㋰ ㋱ ㋲ ㋳ ㋴ ㋵ ㋶ ㋷ ㋸ ㋹ ㋺ ㋻ ㋼ ㋽ ㋾",
        ),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "circled-korean-consonant",
        system: Sequence(SymbolsSystem::Fixed, 1, "㉠ ㉡ ㉢ ㉣ ㉤ ㉥ ㉦ ㉧ ㉨ ㉩ ㉪ ㉫ ㉬ ㉭"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "circled-korean-syllable",
        system: Sequence(SymbolsSystem::Fixed, 1, "㉮ ㉯ ㉰ ㉱ ㉲ ㉳ ㉴ ㉵ ㉶ ㉷ ㉸ ㉹ ㉺ ㉻"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "circled-lower-latin",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "ⓐ ⓑ ⓒ ⓓ ⓔ ⓕ ⓖ ⓗ ⓘ ⓙ ⓚ ⓛ ⓜ ⓝ ⓞ ⓟ ⓠ ⓡ ⓢ ⓣ ⓤ ⓥ ⓦ ⓧ ⓨ ⓩ",
        ),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "circled-upper-latin",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "Ⓐ Ⓑ Ⓒ Ⓓ Ⓔ Ⓕ Ⓖ Ⓗ Ⓘ Ⓙ Ⓚ Ⓛ Ⓜ Ⓝ Ⓞ Ⓟ Ⓠ Ⓡ Ⓢ Ⓣ Ⓤ Ⓥ Ⓦ Ⓧ Ⓨ Ⓩ",
        ),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "cjk-stem-branch",
        system: Sequence(
            SymbolsSystem::Cyclic,
            1,
            "甲子 乙丑 丙寅 丁卯 戊辰 己巳 庚午 辛未 壬申 癸酉 甲戌 乙亥 丙子 丁丑 戊寅 己卯 庚辰 辛巳 壬午 癸未 甲申 乙酉 丙戌 丁亥 戊子 己丑 庚寅 辛卯 壬辰 癸巳 甲午 乙未 丙申 丁酉 戊戌 己亥 庚子 辛丑 壬寅 癸卯 甲辰 乙巳 丙午 丁未 戊申 己酉 庚戌 辛亥 壬子 癸丑 甲寅 乙卯 丙辰 丁巳 戊午 己未 庚申 辛酉 壬戌 癸亥",
        ),
        suffix: "、",
        ..Preset::DEFAULT
    },
    Preset {
        name: "cjk-tally-mark",
        system: Additive(&[(5, "𝍶"), (4, "𝍵"), (3, "𝍴"), (2, "𝍳"), (1, "𝍲")]),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "dizi",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ኘ ጀ ገ ጠ ጨ ጸ ፀ ፈ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "dogri",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "dotted-decimal",
        system: Sequence(SymbolsSystem::Fixed, 1, "⒈ ⒉ ⒊ ⒋ ⒌ ⒍ ⒎ ⒏ ⒐ ⒑ ⒒ ⒓ ⒔ ⒕ ⒖ ⒗ ⒘ ⒙ ⒚ ⒛"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "double-circled-decimal",
        system: Sequence(SymbolsSystem::Fixed, 1, "⓵ ⓶ ⓷ ⓸ ⓹ ⓺ ⓻ ⓼ ⓽ ⓾"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "ethiopic-halehame",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ሠ ረ ሰ ቀ በ ተ ኀ ነ አ ከ ወ ዐ ዘ የ ደ ገ ጠ ጰ ጸ ፀ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "ethiopic-halehame-am",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ሠ ረ ሰ ሸ ቀ በ ተ ቸ ኀ ነ ኘ አ ከ ኸ ወ ዐ ዘ ዠ የ ደ ጀ ገ ጠ ጨ ጰ ጸ ፀ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "ethiopic-halehame-ti-er",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ረ ሰ ሸ ቀ ቐ በ ተ ቸ ነ ኘ አ ከ ኸ ወ ዐ ዘ ዠ የ ደ ጀ ገ ጠ ጨ ጰ ጸ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "ethiopic-halehame-ti-et",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ሠ ረ ሰ ሸ ቀ ቐ በ ተ ቸ ኀ ነ ኘ አ ከ ኸ ወ ዐ ዘ ዠ የ ደ ጀ ገ ጠ ጨ ጰ ጸ ፀ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "filled-circled-decimal",
        system: Sequence(SymbolsSystem::Fixed, 1, "❶ ❷ ❸ ❹ ❺ ❻ ❼ ❽ ❾ ❿ ⓫ ⓬ ⓭ ⓮ ⓯ ⓰ ⓱ ⓲ ⓳ ⓴"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "fullwidth-decimal",
        system: Sequence(SymbolsSystem::Numeric, 1, "０ １ ２ ３ ４ ５ ６ ７ ８ ９"),
        suffix: "．",
        ..Preset::DEFAULT
    },
    Preset {
        name: "fullwidth-lower-alpha",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ａ ｂ ｃ ｄ ｅ ｆ ｇ ｈ ｉ ｊ ｋ ｌ ｍ ｎ ｏ ｐ ｑ ｒ ｓ ｔ ｕ ｖ ｗ ｘ ｙ ｚ",
        ),
        suffix: "．",
        ..Preset::DEFAULT
    },
    Preset {
        name: "fullwidth-lower-roman",
        system: Sequence(SymbolsSystem::Fixed, 1, "ⅰ ⅱ ⅲ ⅳ ⅴ ⅵ ⅶ ⅷ ⅸ ⅹ ⅺ ⅻ"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "fullwidth-upper-alpha",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "Ａ Ｂ Ｃ Ｄ Ｅ Ｆ Ｇ Ｈ Ｉ Ｊ Ｋ Ｌ Ｍ Ｎ Ｏ Ｐ Ｑ Ｒ Ｓ Ｔ Ｕ Ｖ Ｗ Ｘ Ｙ Ｚ",
        ),
        suffix: "．",
        ..Preset::DEFAULT
    },
    Preset {
        name: "fullwidth-upper-roman",
        system: Sequence(SymbolsSystem::Fixed, 1, "Ⅰ Ⅱ Ⅲ Ⅳ Ⅴ Ⅵ Ⅶ Ⅷ Ⅸ Ⅹ Ⅺ Ⅻ"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "gedeo",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ጀ ገ ጠ ጨ ጰ ጸ ፈ ፐ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "greek-lower-ancient",
        system: Additive(&[
            (900, "ϡ"),
            (800, "ω"),
            (700, "ψ"),
            (600, "χ"),
            (500, "φ"),
            (400, "υ"),
            (300, "τ"),
            (200, "σ"),
            (100, "ρ"),
            (90, "ϟ"),
            (80, "π"),
            (70, "ο"),
            (60, "ξ"),
            (50, "ν"),
            (40, "μ"),
            (30, "λ"),
            (20, "κ"),
            (10, "ι"),
            (9, "θ"),
            (8, "η"),
            (7, "ζ"),
            (6, "ϛ"),
            (5, "ε"),
            (4, "δ"),
            (3, "γ"),
            (2, "β"),
            (1, "α"),
        ]),
        range: Some((1, 999)),
        ..Preset::DEFAULT
    },
    Preset {
        name: "greek-lower-modern",
        system: Additive(&[
            (900, "ϡ"),
            (800, "ω"),
            (700, "ψ"),
            (600, "χ"),
            (500, "φ"),
            (400, "υ"),
            (300, "τ"),
            (200, "σ"),
            (100, "ρ"),
            (90, "ϟ"),
            (80, "π"),
            (70, "ο"),
            (60, "ξ"),
            (50, "ν"),
            (40, "μ"),
            (30, "λ"),
            (20, "κ"),
            (10, "ι"),
            (9, "θ"),
            (8, "η"),
            (7, "ζ"),
            (6, "στ"),
            (5, "ε"),
            (4, "δ"),
            (3, "γ"),
            (2, "β"),
            (1, "α"),
        ]),
        range: Some((1, 999)),
        ..Preset::DEFAULT
    },
    Preset {
        name: "greek-upper-ancient",
        system: Additive(&[
            (900, "Ϡ"),
            (800, "Ω"),
            (700, "Ψ"),
            (600, "Χ"),
            (500, "Φ"),
            (400, "Υ"),
            (300, "Τ"),
            (200, "Σ"),
            (100, "Ρ"),
            (90, "Ϟ"),
            (80, "Π"),
            (70, "Ο"),
            (60, "Ξ"),
            (50, "Ν"),
            (40, "Μ"),
            (30, "Λ"),
            (20, "Κ"),
            (10, "Ι"),
            (9, "Θ"),
            (8, "Η"),
            (7, "Ζ"),
            (6, "Ϛ"),
            (5, "Ε"),
            (4, "Δ"),
            (3, "Γ"),
            (2, "Β"),
            (1, "Α"),
        ]),
        range: Some((1, 999)),
        ..Preset::DEFAULT
    },
    Preset {
        name: "greek-upper-modern",
        system: Additive(&[
            (900, "Ϡ"),
            (800, "Ω"),
            (700, "Ψ"),
            (600, "Χ"),
            (500, "Φ"),
            (400, "Υ"),
            (300, "Τ"),
            (200, "Σ"),
            (100, "Ρ"),
            (90, "Ϟ"),
            (80, "Π"),
            (70, "Ο"),
            (60, "Ξ"),
            (50, "Ν"),
            (40, "Μ"),
            (30, "Λ"),
            (20, "Κ"),
            (10, "Ι"),
            (9, "Θ"),
            (8, "Η"),
            (7, "Ζ"),
            (6, "ΣΤ"),
            (5, "Ε"),
            (4, "Δ"),
            (3, "Γ"),
            (2, "Β"),
            (1, "Α"),
        ]),
        range: Some((1, 999)),
        ..Preset::DEFAULT
    },
    Preset {
        name: "gujarati-alpha",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ક ખ ગ ઘ ઙ ચ છ જ ઝ ઞ ટ ઠ ડ ઢ ણ ત થ દ ધ ન પ ફ બ ભ મ ય ર લ વ શ ષ સ હ ળ",
        ),
        prefix: "( ",
        suffix: " ) ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "gumuz",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ሐ ለ ሐ መ ረ ሰ ሸ ቀ በ ቨ ተ ቸ ነ ኘ ገ ጨ ጰ ፀ ፐ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "hadiyya",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ጀ ገ ጠ ጨ ጰ ፈ ፐ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "hangul",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "가 나 다 라 마 바 사 아 자 차 카 타 파 하",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "hangul-consonant",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ㄱ ㄴ ㄷ ㄹ ㅁ ㅂ ㅅ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "hanifi-rohingya",
        system: Sequence(SymbolsSystem::Numeric, 1, "𐴰 𐴱 𐴲 𐴳 𐴴 𐴵 𐴶 𐴷 𐴸 𐴹"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "harari",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሐ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ኘ ጀ ገ ጠ ጨ ፈ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "hindi",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "javanese",
        system: Sequence(SymbolsSystem::Numeric, 1, "꧐ ꧑ ꧒ ꧓ ꧔ ꧕ ꧖ ꧗ ꧘ ꧙"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "kaffa",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ሠ ረ ሰ ሸ ቀ በ ተ ቸ ኀ ነ ጀ ገ ጠ ጨ ጰ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "kannada-alpha",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ಅ ಆ ಇ ಈ ಉ ಊ ಋ ಎ ಏ ಐ ಒ ಓ ಔ ಕ ಖ ಗ ಘ ಙ"),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "kashmiri",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ا آ ب پ ت ٹ ث ج چ ح خ د ڈ ذ ر ڑ ز ژ س ش ص ض ط ظ ع غ ف ق ک گ ل م ن ں و ہ ھ ء ی ے ۄ ؠ",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "kayah-li",
        system: Sequence(SymbolsSystem::Numeric, 1, "꤁ ꤂ ꤃ ꤄ ꤅ ꤆ ꤇ ꤈ ꤉ ꤀"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "kebena",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ጀ ገ ጠ ጨ ጰ ፈ ፐ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "kembata",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ቨ ተ ቸ ነ ጀ ገ ጠ ጨ ጰ ፈ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "khmer-consonant",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ក ខ គ ឃ ង ច ឆ ជ ឈ ញ ដ ឋ ឌ ឍ ណ ត ថ ទ ធ ន ប ផ ព ភ ម យ រ ល វ ស ហ ឡ អ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "konkani",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह ळ",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "konso",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ኘ ጀ ፈ ፐ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "korean-consonant",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ㄱ ㄴ ㄷ ㄹ ㅁ ㅂ ㅅ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "korean-syllable",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "가 나 다 라 마 바 사 아 자 차 카 타 파 하",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "kunama",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ በ ተ ቸ ነ ኘ ጀ ገ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lanna-hora",
        system: Sequence(SymbolsSystem::Numeric, 1, "᪀ ᪁ ᪂ ᪃ ᪄ ᪅ ᪆ ᪇ ᪈ ᪉"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "lanna-tham",
        system: Sequence(SymbolsSystem::Numeric, 1, "᪐ ᪑ ᪒ ᪓ ᪔ ᪕ ᪖ ᪗ ᪘ ᪙"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "lepcha",
        system: Sequence(SymbolsSystem::Numeric, 1, "᱀ ᱁ ᱂ ᱃ ᱄ ᱅ ᱆ ᱇ ᱈ ᱉"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "limbu",
        system: Sequence(SymbolsSystem::Numeric, 1, "᥆ ᥇ ᥈ ᥉ ᥊ ᥋ ᥌ ᥍ ᥎ ᥏"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-alpha-symbolic",
        system: Sequence(
            SymbolsSystem::Symbolic,
            1,
            "a b c d e f g h i j k l m n o p q r s t u v w x y z",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-belorussian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г д е ё ж з і й к л м н о п р с т у ў ф х ц ч ш ы ь э ю я",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-bulgarian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г д е ж з и й к л м н о п р с т у ф х ц ч ш щ ъ ь ю я",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-hexadecimal",
        system: Sequence(SymbolsSystem::Numeric, 1, "0 1 2 3 4 5 6 7 8 9 a b c d e f"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-macedonian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г д ѓ е ж з ѕ и ј к л љ м н њ о п р с т ќ у ф х ц ч џ ш",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-oromo-qubee",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "a aa b c d e ee f g h i ii j k l m n o oo p q r s t u uu v w x y z ch dh kh ny ph sh",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-russian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г д е ж з и к л м н о п р с т у ф х ц ч ш щ э ю я",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-russian-full",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г д е ё ж з и й к л м н о п р с т у ф х ц ч ш щ ъ ы ь э ю я",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-serbian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г д ђ е ж з и ј к л љ м н њ о п р с т ћ у ф х ц ч џ ш",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-ukrainian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г д е є ж з и і к л м н о п р с т у ф х ц ч ш ю я",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "lower-ukrainian-full",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "а б в г ґ д е є ж з и і ї й к л м н о п р с т у ф х ц ч ш щ ь ю я",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "maghrebi-abjad",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "ا ب ج د ه\u{200d} و ز ح ط ي ك ل م ن ض ع ف ص ق ر س ت ث خ ذ ظ غ ش",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "maithili",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "malayalam-alpha",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ക ൿ ഖ ഗ ഘ ങ ച ഛ ജ ഝ ഞ ട ഠ ഡ ഢ ണ ൺ ത ഥ ദ ധ ന ൻ പ ഫ ബ ഭ മ യ ര ർ ല ൽ വ ശ ഷ സ ഹ ള ൾ ഴ റ",
        ),
        prefix: "(",
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "manipuri",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ꯀ ꯁ ꯂ ꯃ ꯄ ꯅ ꯆ ꯇ ꯈ ꯉ ꯊ ꯋ ꯌ ꯍ ꯎ ꯏ ꯐ ꯑ ꯒ ꯓ ꯔ ꯕ ꯖ ꯗ ꯘ ꯙ ꯚ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "marathi",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह ळ",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "meen",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ኀ ነ ኘ ጀ ገ ጠ ጨ ጰ ፐ ፀ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "meetei",
        system: Sequence(SymbolsSystem::Numeric, 1, "꯰ ꯱ ꯲ ꯳ ꯴ ꯵ ꯶ ꯷ ꯸ ꯹"),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "mro",
        system: Sequence(SymbolsSystem::Numeric, 1, "𖩠 𖩡 𖩢 𖩣 𖩤 𖩥 𖩦 𖩧 𖩨 𖩩"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "nag-mundari",
        system: Sequence(SymbolsSystem::Numeric, 1, "𞓰 𞓱 𞓲 𞓳 𞓴 𞓵 𞓶 𞓷 𞓸 𞓹"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "new-base-60",
        system: Sequence(
            SymbolsSystem::Numeric,
            1,
            "0 1 2 3 4 5 6 7 8 9 A B C D E F G H J K L M N P Q R S T U V W X Y Z _ a b c d e f g h i j k m n o p q r s t u v w x y z",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "newa",
        system: Sequence(SymbolsSystem::Numeric, 1, "𑑐 𑑑 𑑒 𑑓 𑑔 𑑕 𑑖 𑑗 𑑘 𑑙"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "nko-cardinal",
        system: Sequence(SymbolsSystem::Numeric, 1, "߁ ߂ ߃ ߄ ߅ ߆ ߇ ߈ ߉ ߀"),
        suffix: " - ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "octal",
        system: Sequence(SymbolsSystem::Numeric, 1, "0 1 2 3 4 5 6 7"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "odia",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "କ ଖ ଗ ଘ ଙ ଚ ଛ ଜ ଝ ଞ ଟ ଠ ଡ ଡ଼ ଢ ଢ଼ ଣ ତ ଥ ଦ ଧ ନ ପ ଫ ବ ଭ ମ ଯ ୟ ର ଲ ଳ ୱ ଶ ଷ ସ ହ",
        ),
        prefix: "(",
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "ol-chiki",
        system: Sequence(SymbolsSystem::Numeric, 1, "᱐ ᱑ ᱒ ᱓ ᱔ ᱕ ᱖ ᱗ ᱘ ᱙"),
        suffix: ". ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "oromo",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ኘ አ ከ ወ የ ደ ዸ ጀ ገ ጠ ጨ ጰ ጸ ፈ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "parenthesized-decimal",
        system: Sequence(SymbolsSystem::Fixed, 1, "⑴ ⑵ ⑶ ⑷ ⑸ ⑹ ⑺ ⑻ ⑼ ⑽ ⑾ ⑿ ⒀ ⒁ ⒂ ⒃ ⒄ ⒅ ⒆ ⒇"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "parenthesized-hangul-consonant",
        system: Sequence(SymbolsSystem::Fixed, 1, "㈀ ㈁ ㈂ ㈃ ㈄ ㈅ ㈆ ㈇ ㈈ ㈉ ㈊ ㈋ ㈌ ㈍"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "parenthesized-hangul-syllable",
        system: Sequence(SymbolsSystem::Fixed, 1, "㈎ ㈏ ㈐ ㈑ ㈒ ㈓ ㈔ ㈕ ㈖ ㈗ ㈘ ㈙ ㈚"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "parenthesized-ideograph",
        system: Sequence(SymbolsSystem::Fixed, 1, "㈠ ㈡ ㈢ ㈣ ㈤ ㈥ ㈦ ㈧ ㈨ ㈩"),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "parenthesized-lower-latin",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "⒜ ⒝ ⒞ ⒟ ⒠ ⒡ ⒢ ⒣ ⒤ ⒥ ⒦ ⒧ ⒨ ⒩ ⒪ ⒫ ⒬ ⒭ ⒮ ⒯ ⒰ ⒱ ⒲ ⒳ ⒴ ⒵",
        ),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "persian-abjad",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "ا ب ج د ه\u{200d} و ز ح ط ی ک ل م ن س ع ف ص ق ر ش ت ث خ ذ ض ظ غ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "persian-alphabetic",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "ا ب پ ت ث ج چ ح خ د ذ ر ز ژ س ش ص ض ط ظ ع غ ف ق ک گ ل م ن و ه\u{200d} ی",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "punjabi",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ੳ ਅ ੲ ਸ ਹ ਕ ਖ ਗ ਘ ਙ ਚ ਛ ਜ ਝ ਞ ਟ ਠ ਡ ਢ ਣ ਤ ਥ ਦ ਧ ਨ ਪ ਫ ਬ ਭ ਮ ਯ ਰ ਲ ਵ ੜ",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "saho",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ ሐ መ ረ ሰ ቀ በ ተ ነ ገ ጠ ጨ ጰ ጸ ፈ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "sanskrit",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व श ष स ह",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "santali",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ᱚ ᱛ ᱜ ᱝ ᱞ ᱟ ᱠ ᱡ ᱢ ᱣ ᱤ ᱥ ᱦ ᱧ ᱨ ᱩ ᱪ ᱫ ᱬ ᱭ ᱮ ᱯ ᱰ ᱱ ᱲ ᱳ ᱴ ᱵ ᱶ ᱷ",
        ),
        prefix: "(",
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "shan",
        system: Sequence(SymbolsSystem::Numeric, 1, "႐ ႑ ႒ ႓ ႔ ႕ ႖ ႗ ႘ ႙"),
        prefix: "(",
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "sidama",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ኘ አ ከ ወ የ ደ ዸ ጀ ገ ጠ ጨ ጰ ጸ ፈ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "silti",
        system: Sequence(SymbolsSystem::Alphabetic, 1, "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ኘ ጀ ገ ጠ ጨ ጰ ፈ"),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "simple-lower-roman",
        system: Additive(&[
            (1000, "m"),
            (500, "d"),
            (100, "c"),
            (50, "l"),
            (10, "x"),
            (5, "v"),
            (1, "i"),
        ]),
        range: Some((1, 4999)),
        ..Preset::DEFAULT
    },
    Preset {
        name: "simple-upper-roman",
        system: Additive(&[
            (1000, "M"),
            (500, "D"),
            (100, "C"),
            (50, "L"),
            (10, "X"),
            (5, "V"),
            (1, "I"),
        ]),
        range: Some((1, 4999)),
        ..Preset::DEFAULT
    },
    Preset {
        name: "sindhi",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "क ख ख़ ग ॻ ग़ घ ङ च छ ज ॼ ज़ झ ञ ट ठ ड ॾ ड़ ढ ढ़ ण त थ द ध न प फ फ़ ब ॿ भ म य र ल व श ष स ह",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "sundanese",
        system: Sequence(SymbolsSystem::Numeric, 1, "᮰ ᮱ ᮲ ᮳ ᮴ ᮵ ᮶ ᮷ ᮸ ᮹"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "super-decimal",
        system: Sequence(SymbolsSystem::Numeric, 1, "⁰ ¹ ² ³ ⁴ ⁵ ⁶ ⁷ ⁸ ⁹"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "tai-lue",
        system: Sequence(SymbolsSystem::Numeric, 1, "᧐ ᧑ ᧒ ᧓ ᧔ ᧕ ᧖ ᧗ ᧘ ᧙"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "tally-mark",
        system: Additive(&[(5, "𝍸"), (1, "𝍷")]),
        suffix: " ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "telugu-alpha",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "క ఖ గ ఘ ఙ చ ౘ ఛ జ ఝ ఞ ట ఠ డ ఢ ణ త థ ద ధ న ప ఫ బ భ మ య ర ఱ ల ళ ఴ వ శ ష స హ",
        ),
        suffix: ") ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "thai-alpha",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ก ข ค ง จ ฉ ช ซ ฌ ญ ฎ ฏ ฐ ฑ ฒ ณ ด ต ถ ท ธ น บ ป ผ ฝ พ ฟ ภ ม ย ร ล ว ศ ษ ส ห ฬ อ ฮ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "tigre",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ ሐ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ አ ከ ወ ዐ ዘ የ ደ ጀ ገ ጠ ጨ ጰ ጸ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-alpha-symbolic",
        system: Sequence(
            SymbolsSystem::Symbolic,
            1,
            "A B C D E F G H I J K L M N O P Q R S T U V W X Y Z",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-belorussian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Д Е Ё Ж З І Й К Л М Н О П Р С Т У Ў Ф Х Ц Ч Ш Ы Ь Э Ю Я",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-bulgarian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Д Е Ж З И Й К Л М Н О П Р С Т У Ф Х Ц Ч Ш Щ Ъ Ь Ю Я",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-hexadecimal",
        system: Sequence(SymbolsSystem::Numeric, 1, "0 1 2 3 4 5 6 7 8 9 A B C D E F"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-macedonian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Д Ѓ Е Ж З Ѕ И Ј К Л Љ М Н Њ О П Р С Т Ќ У Ф Х Ц Ч Џ Ш",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-oromo-qubee",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "A AA B C D E EE F G H I II J K L M N O OO P Q R S T U UU V W X Y Z CH DH KH NY PH SH",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-russian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Д Е Ж З И К Л М Н О П Р С Т У Ф Х Ц Ч Ш Щ Э Ю Я",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-russian-full",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Д Е Ё Ж З И Й К Л М Н О П Р С Т У Ф Х Ц Ч Ш Щ Ъ Ы Ь Э Ю Я",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-serbian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Д Ђ Е Ж З И Ј К Л Љ М Н Њ О П Р С Т Ћ У Ф Х Ц Ч Џ Ш",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-ukrainian",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Д Е Є Ж З И І К Л М Н О П Р С Т У Ф Х Ц Ч Ш Ю Я",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "upper-ukrainian-full",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "А Б В Г Ґ Д Е Є Ж З И І Ї Й К Л М Н О П Р С Т У Ф Х Ц Ч Ш Щ Ь Ю Я",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "urdu",
        system: Sequence(SymbolsSystem::Numeric, 1, "۰ ۱ ۲ ۳ ۴ ۵ ۶ ۷ ۸ ۹"),
        suffix: "۔ ",
        ..Preset::DEFAULT
    },
    Preset {
        name: "urdu-abjad",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "ا ب ج د ہ و ز ح ط ی ک ل م ن س ع ف ص ق ر ش ت ث خ ذ ض ظ غ",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "urdu-alphabetic",
        system: Sequence(
            SymbolsSystem::Fixed,
            1,
            "ا ب پ ت ٹ ث ج چ ح خ د ڈ ذ ر ڑ ز ژ س ش ص ض ط ظ ع غ ف ق ک گ ل م ن ں و ہ ھ ء ی",
        ),
        ..Preset::DEFAULT
    },
    Preset {
        name: "warang-citi",
        system: Sequence(SymbolsSystem::Numeric, 1, "𑣠 𑣡 𑣢 𑣣 𑣤 𑣥 𑣦 𑣧 𑣨 𑣩"),
        ..Preset::DEFAULT
    },
    Preset {
        name: "wolaita",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ መ ረ ሰ ሸ ቀ በ ተ ቸ ነ ኘ ሰ ገ ጠ ጨ ጰ ጸ ፀ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "yemsa",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ሀ ለ መ ረ ሰ ሸ ቀ በ ቨ ተ ቸ ነ ኘ ጀ ገ ጘ ጠ ጨ ጰ ፈ ፐ",
        ),
        suffix: "፦",
        ..Preset::DEFAULT
    },
    Preset {
        name: "zhuyin",
        system: Sequence(
            SymbolsSystem::Alphabetic,
            1,
            "ㄅ ㄆ ㄇ ㄈ ㄉ ㄊ ㄋ ㄌ ㄍ ㄎ ㄏ ㄐ ㄑ ㄒ ㄓ ㄔ ㄕ ㄖ ㄗ ㄘ ㄙ ㄚ ㄛ ㄜ ㄝ ㄞ ㄟ ㄠ ㄡ ㄢ ㄣ ㄤ ㄥ ㄦ ㄧ ㄨ ㄩ",
        ),
        suffix: "、",
        ..Preset::DEFAULT
    },
];
