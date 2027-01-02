- A text with no translation shows the page's own words, and not its key: `{{t('title', 'Settings')}}` says "Settings"
  until a translator has something better. `{{t('hold', 'Hold {used} of {size}', used: used, size: size)}}` puts the values
  where their names are, and `{{t('items', '{count} item', plural: '{count} items', count: n)}}` has both forms for a language
  like English, while a translator gives as many as theirs needs.
- `ruin messages folder -o messages.pot` lists all the text that pages ask a translator for, with their own words, the values in
  them and the lines they're on, for Poedit, Weblate, Crowdin or Godot. `Model::messages` and `ruin_model_find_messages`
  give a program the same list, and `Translation::source` and `ruin_translation_source` tell a translator the page's words.
