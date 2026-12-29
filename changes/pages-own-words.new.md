- A text with no translation shows the page's own words, and not its key: `<h1 data-t="title">Settings</h1>` says "Settings"
  until a translator has something better. `<p data-t="hold">Hold {{used}} of {{size}}</p>` gives the translator the values by
  name, `t('items', '{count} items', count: n)` has its words after the key, and a bound attribute has those it's written with.
  `t('items', '{count} item', plural: '{count} items', count: n)` has both for a language like English, and a translator
  gives as many as theirs needs.
- `ruin messages folder -o messages.pot` lists all the text that pages ask a translator for, with their own words, the values in
  them and the lines they're on, for Poedit, Weblate, Crowdin or Godot. `Model::messages` and `ruin_model_find_messages`
  give a program the same list, and `Translation::source` and `ruin_translation_source` tell a translator the page's words.
