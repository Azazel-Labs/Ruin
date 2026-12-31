use super::*;

#[test]
fn changing_only_gaps_uploads_the_extra_record() {
    let mut doc = Document::from_html(
        "gaps.html",
        "<style>body{margin:0}div{width:103px;height:79px;background:linear-gradient(red,blue) 0 0 / 30px 22px space}</style><div></div>",
    );
    doc.update(Viewport {
        width: 120.0,
        height: 100.0,
        auto_height: false,
    });
    let mut list = doc.current().unwrap().display_list.clone();
    let index = list
        .cmds
        .iter()
        .position(|cmd| {
            matches!(cmd,
                Cmd::Fill { paint: Paint::Linear { tile: Some(t), .. }, .. } if t.has_gaps()
            )
        })
        .unwrap();
    let mut core = RenderCore::new(4096);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "initial");
    let before = core.cpu_colds.clone();
    let Cmd::Fill {
        paint: Paint::Linear { tile: Some(tile), .. },
        ..
    } = &mut list.cmds[index]
    else {
        unreachable!()
    };
    Arc::make_mut(tile).gap = [3.25, 1.5];
    let changed = index..index + 1;
    assert!(core.patch(&list, std::slice::from_ref(&changed), doc.engine_mut()));
    assert_ne!(
        bytemuck::cast_slice::<_, u8>(&before),
        bytemuck::cast_slice::<_, u8>(&core.cpu_colds)
    );
    replay.apply(&mut core, "gap only");
    let mut fresh = RenderCore::new(4096);
    fresh.prepare(&list, doc.engine_mut());
    // Patches may append gradient stops, so their main record's stop offset can differ.
    // Resolve each extra record through its owning instance, as the vertex shader does.
    let gaps = |c: &RenderCore| {
        c.cpu_hot
            .iter()
            .filter_map(|hot| {
                let cold = c.cpu_colds.get(hot.more as usize)?;
                has_tile_gaps(hot.kind, cold).then(|| c.cpu_colds[hot.more as usize + 1].radii)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(gaps(&core), vec![[3.25, 1.5, 0.0, 0.0]]);
    assert_eq!(gaps(&core), gaps(&fresh));
}

#[test]
fn gap_records_patch_and_splice_without_overwriting_neighbors() {
    let mut doc = Document::from_html(
        "gaps.html",
        "<style>body{margin:0} .tile{width:103px;height:79px;background:linear-gradient(red,blue) 0 0 / 30px 22px space}</style><div id='a' class='tile'></div><div id='b' class='tile'></div>",
    );
    let vp = Viewport {
        width: 220.0,
        height: 200.0,
        auto_height: false,
    };
    let a = doc.element_by_id("a").unwrap();
    let b = doc.element_by_id("b").unwrap();
    let mut core = RenderCore::new(4096);
    let mut replay = Replay::default();
    doc.update(vp);
    core.prepare(&doc.current().unwrap().display_list.clone(), doc.engine_mut());
    replay.apply(&mut core, "initial");
    assert_eq!(size_of::<Cold>(), 64, "ordinary record sizes stay fixed");
    let mut patched = 0;
    for (index, css) in [
        "background-size:28px 21px",
        "background-repeat:repeat",
        "background-repeat:space",
        "background-size:100px 75px",
        "background-size:17px 13px",
        "border-radius:12px",
    ]
    .into_iter()
    .enumerate()
    {
        doc.set_attr(a, "style", Some(css));
        let damage = doc.update(vp);
        let list = doc.current().unwrap().display_list.clone();
        match damage {
            Damage::Paint(ranges) => patched += usize::from(core.patch(&list, &ranges, doc.engine_mut())),
            Damage::Splice(edit) => {
                core.splice(&list, &edit, doc.engine_mut());
            }
            _ => core.prepare(&list, doc.engine_mut()),
        }
        replay.apply(&mut core, css);
        let mut fresh = RenderCore::new(4096);
        fresh.prepare(&list, doc.engine_mut());
        // In any order: one that outgrew its records is drawn anew after the others.
        let payloads = |c: &RenderCore| {
            let mut p = c
                .cpu_hot
                .iter()
                .filter_map(|h| {
                    let cold = c.cpu_colds.get(h.more as usize)?;
                    has_tile_gaps(h.kind, cold).then(|| c.cpu_colds[h.more as usize + 1].radii)
                })
                .collect::<Vec<_>>();
            p.sort_by(|a, b| a.map(f32::to_bits).cmp(&b.map(f32::to_bits)));
            p
        };
        assert_eq!(payloads(&core), payloads(&fresh), "step {index}");
        // The unaffected neighbor still owns its gap record.
        assert!(payloads(&core).iter().any(|p| (p[0] - 6.5).abs() < 0.001));
    }
    assert!(patched > 0);
    doc.remove(b).unwrap();
    if let Damage::Splice(edit) = doc.update(vp) {
        let list = doc.current().unwrap().display_list.clone();
        core.splice(&list, &edit, doc.engine_mut());
        replay.apply(&mut core, "remove neighbor");
    }
}
