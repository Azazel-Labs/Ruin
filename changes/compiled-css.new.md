**Style sheets compile with your program.** `css!` puts a sheet's parsed rules into the program, not only its text, so a
page reads them rather than parse them, in about a quarter of the time. `include_css!("app.css")` does the same for a
file, with a compile error where Ruin wouldn't read it. Ruin's own component themes are compiled too. The first
compiled sheet, or the `components` feature, adds about 84 KB to a program for the code that reads them.
