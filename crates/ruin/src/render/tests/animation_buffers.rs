use super::*;

#[test]
fn linear_point_growth_and_shrink_replay_like_fresh_records() {
    use crate::style::transition::{Easing, LinearEasing};
    let mut doc = Document::from_html(
        "linear-growth",
        "<style>div{width:30px;height:20px;background:red;animation:a 1s linear both}@keyframes a{to{background-color:blue}}</style><div></div>",
    );
    doc.update(Viewport {
        width: 80.0,
        height: 60.0,
        auto_height: false,
    });
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "initial");
    let initial_capacity = core.capacity(Buffer::Colds);
    for count in [1025, 33, 1] {
        let points: Vec<_> = (0..count)
            .map(|i| (i as f32 % 3.0, Some(i as f32 / count as f32)))
            .collect();
        let ease = Easing::Linear(LinearEasing::new(&points).unwrap());
        for track in &mut list.tracks {
            let animation = Arc::make_mut(track.animation.as_mut().unwrap());
            for stop in Arc::make_mut(&mut animation.stops) {
                stop.easing = ease.clone();
            }
        }
        core.patch(&list, &[], doc.engine_mut());
        replay.apply(&mut core, "changed point count");
        assert_eq!(tracks::track_bytes(&list), size_of_val(core.track_records.as_slice()));
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&core.track_records),
            bytemuck::cast_slice::<_, u8>(&fresh.track_records)
        );
        core.set_time(0.37);
        assert_eq!(core.uploaded(), 4);
        replay.apply(&mut core, "clock");
    }
    assert!(core.capacity(Buffer::Colds) > initial_capacity);
}

#[test]
fn more_keyframes_grow_the_track_buffer_before_uploading() {
    let mut doc = Document::from_html(
        "tracks.html",
        r#"<html><head><style>
        div { width:40px; height:30px; background:red; animation:color 1s linear infinite }
        @keyframes color { from { background-color:red } to { background-color:blue } }
    </style></head><body><div></div><div></div><div></div><div></div>
        <div></div><div></div><div></div><div></div></body></html>"#,
    );
    doc.update(Viewport {
        width: 80.0,
        height: 300.0,
        auto_height: false,
    });
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "two stops");
    let old_capacity = core.capacity(Buffer::Colds);
    for track in &mut list.tracks {
        let animation = Arc::make_mut(track.animation.as_mut().unwrap());
        let template = animation.stops[0].clone();
        animation.stops = (0..100)
            .map(|i| crate::style::animation::Stop {
                offset: i as f32 / 99.0,
                ..template.clone()
            })
            .collect();
    }
    // Only the track changed. A capacity check that counts just track headers misses all these stops.
    assert!(
        !core.patch(&list, &[], doc.engine_mut()),
        "growing tracks require a full buffer upload"
    );
    assert!(core.capacity(Buffer::Colds) > old_capacity);
    replay.apply(&mut core, "one hundred stops");
    core.set_time(0.4);
    replay.apply(&mut core, "clock after growth");
}

#[test]
fn changing_bindings_rebuilds_tracks_even_when_track_values_are_unchanged() {
    let mut doc = Document::from_html(
        "bindings.html",
        r#"<html><head><style>
        #p { width:40px; height:30px; background:red; animation:round 1s linear infinite }
        @keyframes round { from { background-color:red; border-radius:0 }
            to { background-color:blue; border-radius:15px } }
    </style></head><body><div id="p"></div></body></html>"#,
    );
    doc.update(Viewport {
        width: 80.0,
        height: 60.0,
        auto_height: false,
    });
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "two bindings");
    assert!(list.animated.windows(2).any(|w| w[0].0 == w[1].0));
    let removed = list.animated.pop().unwrap();
    let changed = removed.0 as usize..removed.0 as usize + 1;
    assert!(core.patch(&list, std::slice::from_ref(&changed), doc.engine_mut()));
    replay.apply(&mut core, "one binding");
    let mut fresh = RenderCore::new(8192);
    fresh.prepare(&list, doc.engine_mut());
    assert_eq!(
        bytemuck::cast_slice::<_, u8>(&core.track_records),
        bytemuck::cast_slice::<_, u8>(&fresh.track_records)
    );
}
