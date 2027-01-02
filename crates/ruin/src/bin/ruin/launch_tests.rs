//! `ruin view` listens for nobody unless it's told to: Windows would ask about its firewall as the window opens.

use std::path::Path;

use ruin::cast::Listen;
use ruin::window::Options;

fn view(more: &[&str]) -> Options {
    let words = ["view", "page.html"].iter().chain(more).map(ToString::to_string);
    crate::view_options(crate::parse_args(words).unwrap(), Path::new("page.html")).unwrap()
}

#[test]
fn nothing_listens_until_its_asked_for() {
    let options = view(&[]);
    assert_eq!(options.cast, None);
    #[cfg(feature = "remote")]
    assert_eq!(options.remote, None);
}

#[test]
fn what_listens_is_heard_on_this_computer_alone_unless_a_network_is_named() {
    assert_eq!(view(&["--cast"]).cast, Some(Listen::Here(ruin::cast::PORT)));
    let network = view(&["--cast-network", "correct-horse"]).cast;
    assert!(matches!(network, Some(Listen::Network { .. })));
    #[cfg(feature = "remote")]
    {
        use ruin::remote::{Listen, PORT};
        assert_eq!(view(&["--remote"]).remote, Some(Listen::Here(PORT)));
        assert_eq!(view(&["--remote-network"]).remote, Some(Listen::Network(PORT)));
    }
}
