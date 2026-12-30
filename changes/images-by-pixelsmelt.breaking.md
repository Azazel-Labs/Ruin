Breaking: `ruin::image::Error::Unsupported` and `Malformed` hold a `Cow<'static, str>`, where they held a `&'static str`, so that they can say what's wrong with the very file. Code that makes one adds `.into()`: `Error::Malformed("no pixels".into())`.

<!-- upgrade: none, a compiler finds it -->
