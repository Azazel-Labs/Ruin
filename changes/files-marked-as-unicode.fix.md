A page or style sheet whose file starts with a byte order mark, as Notepad and PowerShell write them, is read whole: the mark
was taken for part of the sheet's first rule, which then did nothing, and for a line of text at the page's top. Files in UTF-16
that say so with one are read too.
