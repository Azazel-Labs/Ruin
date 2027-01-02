//! The books. They're made up, and short.

pub struct Book {
    pub name: &'static str,
    pub by: &'static str,
    pub cover: &'static str,
    pub text: &'static str,
}

macro_rules! book {
    ($name:literal, $by:literal, $file:literal, $cover:literal) => {
        Book {
            name: $name,
            by: $by,
            cover: include_str!(concat!("../covers/", $cover, ".svg")),
            text: include_str!(concat!("../books/", $file, ".html")),
        }
    };
}

pub const BOOKS: [Book; 4] = [
    book!("The Last Keeper", "Ines Aldermoor", "keeper", "lamp"),
    book!("A Minute Too Many", "Per Halloran", "clock", "clock"),
    book!("The Fox Who Borrowed Winter", "Oona Tveit", "fox", "fox"),
    book!("Return to Sender", "Marguerite Osei", "letter", "letter"),
];
