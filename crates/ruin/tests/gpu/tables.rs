//! Tables on the GPU: the backgrounds of rows, columns and groups under their cells, and the lines that cells share,
//! as the CPU reference draws them.

use ruin::document::{Document, Viewport};

use crate::common::*;

const TABLES: &str = r#"<html><head><style>
body { margin: 0; padding: 12px; background: #f4f1ea; color: #223; font: 13px/1.4 inter }
.pages { display: flex; flex-wrap: wrap; gap: 14px; align-items: flex-start }
table { background: #fffb } td, th { padding: 4px 9px }
caption { background: #dde6; padding: 3px } .under { caption-side: bottom }
.shared { border-collapse: collapse; border: 3px solid #246 }
.shared td { border: 1px solid #89a } .shared .wide { border: 5px double #c43 } .shared .none { border-style: hidden }
.shared tr.bold { border: 2px dashed #393 } .shared .dots { border: 4px dotted #75a } .shared .ridge { border: 6px ridge #c96 }
.apart { border-spacing: 7px 4px; border: 2px solid #456; border-radius: 12px }
.apart td { border: 1px solid #89a; border-radius: 6px } .hide { empty-cells: hide }
.rows tr:nth-child(odd) { background: linear-gradient(90deg, #fc8, #8cf) } .rows tbody { background: #0f02 }
.rows col.lit { background: #f802 } .rows td.own { background: #fff8 }
.half { margin-left: 0.4px; font-size: 12.3px }
</style></head><body><div class="pages">
<table class="shared"><caption>Shared lines</caption>
<tr><td>one</td><td class="wide">two</td><td>three</td></tr>
<tr class="bold"><td rowspan="2">four</td><td>five</td><td class="none">six</td></tr>
<tr><td class="dots" colspan="2">seven</td></tr><tr><td class="ridge">eight</td><td></td><td>nine</td></tr></table>
<table class="apart"><caption class="under">Apart</caption>
<tr><td>one</td><td></td><td>three</td></tr><tr><td colspan="2">four</td><td class="hide"></td></tr></table>
<table class="rows"><colgroup><col><col class="lit"><col></colgroup><tbody>
<tr><td>one</td><td>two</td><td class="own">three</td></tr><tr><td>four</td><td rowspan="2">five</td><td>six</td></tr>
<tr><td>seven</td><td class="own">eight</td></tr></tbody></table>
<table class="shared rows" dir="rtl"><tr><td class="wide">one</td><td>two</td></tr><tr><td>three</td><td class="dots">four</td></tr></table>
<table class="shared half"><tr><td>one</td><td class="ridge">two</td></tr><tr><td>three</td><td>four</td></tr></table>
<table class="shared rows" style="writing-mode: vertical-rl"><tr><td>one</td><td class="wide">two</td></tr>
<tr><td>three</td><td>four</td></tr></table>
<table class="shared" style="transform: rotate(4deg); opacity: 0.7"><tr><td>one</td><td class="wide">two</td></tr>
<tr><td class="dots">three</td><td>four</td></tr></table>
</div></body></html>"#;

#[test]
fn tables_match_the_cpu_reference() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("tables", TABLES);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let viewport = Viewport {
        width: 760.0,
        height: 600.0,
        auto_height: true,
    };
    for scale in [1.0, 1.5, 2.0] {
        compare("tables", &mut doc, &mut gpu, viewport, scale);
    }
}
