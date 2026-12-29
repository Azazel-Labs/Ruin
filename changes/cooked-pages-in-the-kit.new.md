**The C++ kit for Unreal opens a page without parsing it.** `Page->Cook()` gives a page as bytes to keep, which
`FRuinPage::FromMemory(Html, Files, Cooked)` opens it from. Bytes that another version of Ruin made, or another page, aren't used:
the page is parsed then.
