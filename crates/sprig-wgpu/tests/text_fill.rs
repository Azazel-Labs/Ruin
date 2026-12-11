use sprig_document::{Document, Viewport};
mod common;
use common::*;

#[test]
fn fill_tracks_match_cpu_for_masks_fields_shadows_and_ellipses() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<style>body {margin:8px;background:white}
        #p {font-size:20px;color:blue;-webkit-text-fill-color:transparent;transition:-webkit-text-fill-color 1s linear}
        #p.on {-webkit-text-fill-color:red} #large {font-size:64px}
        #shadow {text-shadow:0 24px black} #own {-webkit-text-fill-color:green}
        #cut {width:85px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
        </style><body><div id='p'><span id='shadow'>Small text</span><span id='own'>Own</span>
        <div id='large'>Aa</div><div id='cut'>Truncated text</div></div></body>"#;
    let vp = Viewport {
        width: 260.0,
        height: 180.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("text fill", html);
    doc.update(vp);
    doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
    doc.update(vp);
    for t in [0.0, 0.25, 0.5, 1.0] {
        doc.set_time(t);
        doc.update(vp);
        for scale in [1.0, 2.0] {
            compare(&format!("text-fill-{t}"), &mut doc, &mut gpu, vp, scale);
        }
    }
}
