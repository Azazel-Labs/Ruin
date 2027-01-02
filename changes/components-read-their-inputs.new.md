A component reads what its tag gives it, and no other value of the page, so it works the same wherever it's used.
Pass what it needs, as in `<shop-sign gold="{{gold}}" />`. A value left out gets a `missing-component-input`
warning at the tag. Functions and handlers can be called from any component.
