//! What the formatter writes. Each is formatted again, and has to stay as it is. The sample game's files are looked at by its
//! own tests, in `examples/rune`.

use super::{WIDTH, format};

fn formatted(text: &str, width: usize) -> String {
    let new = format("main.rnx", text, width).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(format("main.rnx", &new, width).as_ref(), Ok(&new), "it's stable");
    new
}

/// `text` comes out as `expected`, whose first line break and own indentation don't count.
#[track_caller]
fn becomes_in(width: usize, text: &str, expected: &str) {
    let expected = expected.trim_start_matches('\n');
    let indent = expected.len() - expected.trim_start().len();
    let lines = expected.lines().map(|l| l.get(indent..).unwrap_or_default());
    let expected = lines.collect::<Vec<_>>().join("\n").trim_end().to_owned() + "\n";
    let new = formatted(text, width);
    assert_eq!(new, expected, "\n{new}");
}

#[track_caller]
fn becomes(text: &str, expected: &str) {
    becomes_in(WIDTH, text, expected);
}

/// What's in a component is, in one.
#[track_caller]
fn stays(text: &str) {
    becomes(text, text);
}

#[test]
fn spaces_in_code() {
    becomes(
        "use  a::{B,C};const N=[1,2];#[test]\nfn f(a,b){let c=a+b*-1;let d= !c&&a<b;g(a)?.h[0]=Some(#{x:1,y:a.0.1});c+=1.5;1..=3}",
        "
        use a::{B, C};
        const N = [1, 2];
        #[test]
        fn f(a, b) { let c = a + b * -1; let d = !c && a < b; g(a)?.h[0] = Some(#{ x: 1, y: a.0.1 }); c += 1.5; 1..=3 }
        ",
    );
    becomes(
        "type Row=Vec<Vec<i64>>; pub  async fn g({a:Vec<Row>,b=1,c?:String,..d}){v.map(|a|a*2).collect::<Vec>();h!(1,'x')}",
        "
        type Row = Vec<Vec<i64>>;
        pub async fn g({ a: Vec<Row>, b = 1, c?: String, ..d }) { v.map(|a| a * 2).collect::<Vec>(); h!(1, 'x') }
        ",
    );
}

#[test]
fn the_lines_of_code_stay() {
    becomes(
        "fn f() {\n\n\nlet a = b\n.c(1)\n   .d(|e| {\ne });\n\n\n\nif a ||\nb { c() }\nelse\n{\nd()\n}\nmatch a { 1 => 2,\n_ => 3 }\n}",
        "
        fn f() {
            let a = b
                .c(1)
                .d(|e| {
                    e
                });

            if a ||
                b
            {
                c()
            } else {
                d()
            }
            match a {
                1 => 2,
                _ => 3
            }
        }
        ",
    );
}

#[test]
fn code_that_is_too_long() {
    becomes_in(
        40,
        "fn f() { let a = #{ one: 1, two: [2, 3], three: 4 }; if a { b() } else { c() } }",
        "
        fn f() {
            let a = #{
                one: 1,
                two: [2, 3],
                three: 4
            };
            if a { b() } else { c() }
        }
        ",
    );
}

#[test]
fn comments_among_attributes_stay() {
    stays(
        "
        fn f() {
            <p
                // one
                id=\"a\" // its name
                /* class=\"b\" */
                {..rest}
            >
                text
            </p>
        }
        ",
    );
    becomes("<A b  /* c */   d\n/>", "<A b /* c */ d />");
    becomes("<A //b\n/>", "<A\n    //b\n/>");
}

#[test]
fn comments_stay() {
    stays(
        "
        //! The file's.

        /// Its doc.
        fn f() {
            // alone
            a(
                1, // one
                2 /* two */
            ); // after

            /* more
               of it */
            if a {
                b()
            } // between
            else {
                c()
            }
        }
        ",
    );
}

#[test]
fn elements() {
    becomes(
        "fn A(){<div  class='a'   {..rest}><br><p></p>\n\n\n<b/></div>}",
        "
        fn A() {
            <div class=\"a\" {..rest}>
                <br />
                <p></p>

                <b />
            </div>
        }
        ",
    );
    becomes_in(
        40,
        "fn A() { <input name=\"first\" value={first} disabled /> }",
        "
        fn A() {
            <input
                name=\"first\"
                value={first}
                disabled
            />
        }
        ",
    );
    // A function that's alone in a tag starts on its line.
    becomes(
        "fn A() { <button onclick={|| {\na();\n}}>Go</button> }",
        "
        fn A() {
            <button onclick={|| {
                a();
            }}>Go</button>
        }
        ",
    );
    becomes(
        "fn A() { <ul>\n{for a in b{<li key={a}>{a}</li>}}\n{if c{<b/>}else{\n<i/>}}\n</ul> }",
        "
        fn A() {
            <ul>
                {for a in b { <li key={a}>{a}</li> }}
                {if c {
                    <b />
                } else {
                    <i />
                }}
            </ul>
        }
        ",
    );
}

/// A space on the page stays on it, and none comes to it.
#[test]
fn words() {
    becomes_in(
        30,
        "fn A() { <p>Some words, <b>bold</b>, and {more}. Then http://a b</p> }",
        "
        fn A() {
            <p>
                Some
                words, <b>bold</b>,
                and {more}. Then
                http://a b
            </p>
        }
        ",
    );
    stays("fn A() { <p> a  b <i></i> </p> }");
    stays("fn A() { <p>{a}{b} {c}</p> }");
}

#[test]
fn styles() {
    becomes(
        "fn A(){<style>a,b>i{color:red;background:url(a  b)}\n\n\n@media (width>1px){b{c:d}}/* e */\np{transition:a 1s,\nb 2s;--x:{a:b}}</style>}",
        "
        fn A() {
            <style>
                a, b>i { color: red; background: url(a  b) }

                @media (width>1px) { b { c: d } } /* e */
                p {
                    transition: a 1s,
                        b 2s;
                    --x: { a: b }
                }
            </style>
        }
        ",
    );
    // When a line of declarations is too long, all of those with it are laid out again.
    becomes_in(
        40,
        "<style>p {\ncolor: red; background: blue; margin: 0 auto;\npadding: 1px;\n\ntop: 0;\n}</style>",
        "
        <style>
            p {
                color: red; background: blue;
                margin: 0 auto; padding: 1px;

                top: 0;
            }
        </style>
        ",
    );
}

#[test]
fn what_says_so_is_skipped() {
    let text = "// fmt: skip\nconst GRID = [1,0,\n              0,1];\n";
    assert_eq!(formatted(text, WIDTH), text);
    becomes(
        "fn A() { <p>\n<!-- fmt: skip -->\n<b   id='a'>x</b>\n<i  /></p> }",
        "
        fn A() {
            <p>
                <!-- fmt: skip -->
                <b   id='a'>x</b>
                <i />
            </p>
        }
        ",
    );
}

#[test]
fn a_file_keeps_its_line_breaks_and_its_mark() {
    let text = "\u{feff}fn f( ) {\r\na()\r\n}\r\n\r\n";
    assert_eq!(formatted(text, WIDTH), "\u{feff}fn f() {\r\n    a()\r\n}\r\n");
    assert_eq!(formatted("", WIDTH), "");
}

#[test]
fn a_file_with_a_mistake_is_not_formatted() {
    let e = format("main.rnx", "fn A() {\n  <p>Hi\n}", WIDTH).unwrap_err();
    assert!(e.contains("main.rnx:") && e.contains("<p>"), "{e}");
}

/// Files with none of their indentation, and with comments all over.
#[test]
fn a_file_does_the_same_whatever_it_looked_like() {
    let text = include_str!("sample.rnx").replace("\r\n", "\n");
    assert_eq!(formatted(&text, WIDTH), text);
    let flat: Vec<_> = text.lines().map(str::trim).collect();
    assert_eq!(formatted(&flat.join("\n"), WIDTH), text);
    let mut tried = 0;
    for (i, c) in text.char_indices().filter(|(_, c)| "(){},;= ".contains(*c)).step_by(3) {
        for what in [" /* c */ ", "\n", "\n\n// c\n"] {
            let mut odd = text.clone();
            odd.insert_str(i + c.len_utf8(), what);
            // One that would be on the page, or in a tag, isn't Ruin's to put right.
            match format("main.rnx", &odd, 60) {
                Ok(new) => {
                    tried += 1;
                    assert_eq!(format("main.rnx", &new, 60).as_ref(), Ok(&new), "\n{odd}");
                }
                Err(e) => assert!(!e.contains("stays as it was"), "{e}\n{odd}"),
            }
        }
    }
    assert!(tried > 100, "{tried}");
}
