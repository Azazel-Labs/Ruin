//! Makes the files to send to the calculator.
//!
//! `elements-pack ti89 LAUNCH.bin TABLE.elf OUT` makes `elements.89z`, the program that's started, and `elemdata.89y`,
//! what it unpacks.
//!
//! `elements-pack hide IN.ll OUT.ll` and `elements-pack older IN.s OUT.s` work around mistakes in the compiler, before
//! that.
mod hidden;
mod lz;
mod older;
mod ti89;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["ti89", launch, table, out] => ti89::pack(launch, table, out),
        ["hide", from, to] => {
            let (text, [lists, numbers]) = hidden::hide(&std::fs::read_to_string(from).expect(from));
            std::fs::write(to, text).expect(to);
            println!("{from}: hid {lists} lists and {numbers} numbers");
        }
        ["older", from, to] => {
            let (text, count) = older::older(&std::fs::read_to_string(from).expect(from));
            std::fs::write(to, text).expect(to);
            println!("{from}: {count} copies were in the way of a comparison");
        }
        _ => panic!("elements-pack ti89 LAUNCH.bin TABLE.elf OUT, or hide IN.ll OUT.ll, or older IN.s OUT.s"),
    }
}
