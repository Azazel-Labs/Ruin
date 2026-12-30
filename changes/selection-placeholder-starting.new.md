**Selected text, placeholders and things that appear take the page's style.** `::selection` colors the text a user selects,
on the page and in text fields (`::selection { color: #fff; background: #7a5cff }`), and `::placeholder` styles a field's
placeholder. `@starting-style` says what an element transitions from when it first shows, so a toast or a menu fades or
slides in with a transition alone: `.toast { transition: opacity 0.3s; @starting-style { opacity: 0 } }`.
