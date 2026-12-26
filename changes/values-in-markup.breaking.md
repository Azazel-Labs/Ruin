Breaking: `ruin::script::Cx` is no longer `Send`, as it has the page's values. It's only ever lent to a runtime while a
block runs, so this matters only to code that hands it to another thread.
