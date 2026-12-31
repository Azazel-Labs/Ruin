
use super::*;

#[test]
fn steam_says_whose_gamepad_is_behind_its_own() {
    let text = "[slot 0]\r\nname=Steam Deck\r\nVID=0x28de\r\nPID=0x1205\r\ntype=steamdeck\r\nhandle=1\r\n\r\n\
                    [slot 1]\nname=DualSense Wireless Controller\nVID=0x054c\nPID=0x0ce6\n[slot 2]\n";
    assert_eq!(listed_kind(text, 0), Some(PadKind::SteamDeck));
    assert_eq!(listed_kind(text, 1), Some(PadKind::PlayStation));
    assert_eq!(listed_kind(text, 2), None);
    assert_eq!(listed_kind(text, 3), None);
    assert_eq!(slot("Microsoft X-Box 360 pad 12"), Some(12));
    assert_eq!(slot("Xbox 360 Controller for Windows"), None);
    let steam = |deck| Steam { info: None, deck };
    assert_eq!(steam(true).kind("Microsoft X-Box 360 pad 0", 0), PadKind::SteamDeck);
    assert_eq!(steam(false).kind("Microsoft X-Box 360 pad 0", 0), PadKind::Xbox);
}
