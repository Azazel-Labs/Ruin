
use super::*;

#[test]
fn a_pad_is_known_by_its_ids_or_its_name() {
    use PadKind::*;
    for (vendor, product, name, kind) in [
        (0x045e, 0x02ea, "Microsoft X-Box One S pad", Xbox),
        (0x054c, 0x0ce6, "Wireless Controller", PlayStation),
        (0x057e, 0x2009, "Nintendo Switch Pro Controller", Switch),
        (0x28de, 0x1205, "Valve Software Steam Deck Controller", SteamDeck),
        (0x28de, 0x11ff, "Microsoft X-Box 360 pad 0", Xbox),
        (0x2dc8, 0x3106, "8BitDo Ultimate Wireless", Generic),
        (0, 0, "Xbox 360 Controller for Windows", Xbox),
        (0, 0, "DualSense Wireless Controller", PlayStation),
        (0, 0, "Joy-Con (L)", Switch),
        (
            0,
            0,
            "Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 09cc)",
            PlayStation,
        ),
        (0, 0, "57e-2009-Pro Controller", Switch),
        (0, 0, "045e-028e-Microsoft X-Box 360 pad", Xbox),
        (0, 0, "", Generic),
        (0, 0, "a-b", Generic),
        (0, 0, "vendor: é", Generic),
    ] {
        assert_eq!(
            PadKind::identify(vendor, product, name),
            kind,
            "{vendor:04x}:{product:04x} {name}"
        );
    }
}
