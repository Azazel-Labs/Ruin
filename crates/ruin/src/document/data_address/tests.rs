
use super::*;

fn text(address: &str) -> Result<String, String> {
    let bytes = data_address(address).expect("a data address");
    bytes.map(|b| String::from_utf8(b).expect("text"))
}

#[test]
fn data_is_read_as_the_web_reads_it() {
    for (address, held) in [
        ("data:,", ""),
        ("data:text/plain,a%20b", "a b"),
        (" DATA:,100%,%zz%2", "100%,%zz%2"),
        ("data:,a\n b\t#c", "a b"),
        ("data:x;base64,aGk=", "hi"),
        ("data:x;base64,aGk", "hi"),
        ("data:x; BASE64,a%47%6B%3D", "hi"),
        ("data:;base64,aG kh\n", "hi!"),
        ("data:base64,aGk=", "aGk="),
        ("data:x;notbase64,aGk=", "aGk="),
    ] {
        assert_eq!(text(address).as_deref(), Ok(held), "{address:?}");
    }
    for bad in [
        "data:",
        "data:text/plain",
        "data:;base64,a",
        "data:;base64,a*",
        "data:;base64,aGk==",
        "data:;base64,a-k=",
    ] {
        assert!(text(bad).is_err(), "{bad}");
    }
    for other in ["", "data", "date:,a", "/data:,a", "é:a,b", "https://x.org/data:,a"] {
        assert_eq!(data_address(other), None, "{other}");
    }
}

#[test]
fn a_message_has_its_start_alone() {
    let long = format!("data:image/png;base64,{}", "é".repeat(100));
    assert_eq!(short(&long).chars().count(), 41);
    assert_eq!(short("data:,a"), "data:,a");
    let file = "ui/".repeat(50);
    assert_eq!(short(&file), file);
}
