
use super::*;
use crate::flow::geometry::Line;
use crate::flow::tree::SizingMode;

fn input(width: f32) -> LayoutInput {
    LayoutInput {
        run_mode: RunMode::ComputeSize,
        sizing_mode: SizingMode::InherentSize,
        axis: RequestedAxis::Both,
        known_dimensions: Size {
            width: Some(width),
            height: None,
        },
        known_dimensions_are_definite: Size {
            width: true,
            height: true,
        },
        parent_size: Size::NONE,
        available_space: Size {
            width: AvailableSpace::MaxContent,
            height: AvailableSpace::MaxContent,
        },
        vertical_margins_are_collapsible: Line::FALSE,
    }
}

fn output(width: f32) -> LayoutOutput {
    LayoutOutput::from_outer_size(Size { width, height: width })
}

#[test]
fn final_layouts_come_back_as_stored() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    let layout = LayoutInput {
        run_mode: RunMode::PerformLayout,
        ..input(5.0)
    };
    let area = OofPositioningArea {
        size: Size {
            width: 3.0,
            height: 4.0,
        },
        offset: Point { x: -1.0, y: 2.0 },
    };
    let outputs = [
        output(5.0),
        LayoutOutput {
            baselines: Baselines {
                first: Some(0.0),
                last: None,
            },
            margins_can_collapse_through: true,
            oof_positioning_area: Some(area),
            ..output(5.0)
        },
        LayoutOutput {
            baselines: Baselines {
                first: None,
                last: Some(-2.5),
            },
            top_margin: CollapsibleMarginSet::from_margin(3.0),
            bottom_margin: CollapsibleMarginSet::from_margin(-1.0),
            ..output(5.0)
        },
    ];
    for stored in outputs {
        cache.store(&mut spill, &layout, stored.clone());
        assert_eq!(cache.get(&spill, &layout, || false), Some(stored));
    }
    assert_eq!(
        cache.get(&spill, &input(5.0), || false),
        None,
        "a measure isn't answered by the final layout"
    );
}

#[test]
fn recently_used_measure_entries_get_a_second_chance() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    for width in 0..CACHE_SIZE {
        cache.store(&mut spill, &input(width as f32), output(width as f32));
    }
    cache.store(&mut spill, &input(CACHE_SIZE as f32), output(CACHE_SIZE as f32));

    assert_eq!(cache.get(&spill, &input(1.0), || false), Some(output(1.0)));
    cache.store(
        &mut spill,
        &input((CACHE_SIZE + 1) as f32),
        output((CACHE_SIZE + 1) as f32),
    );

    assert_eq!(cache.get(&spill, &input(1.0), || false), Some(output(1.0)));
    assert_eq!(cache.get(&spill, &input(2.0), || false), None);
}

#[test]
fn measurements_past_those_in_the_cache_go_in_a_spill_block_kept_when_cleared() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    let mut other = Cache::new();
    for width in 0..INLINE_ENTRIES {
        cache.store(&mut spill, &input(width as f32), output(width as f32));
    }
    assert!(spill.is_empty());
    cache.store(&mut spill, &input(10.0), output(10.0));
    assert_eq!(spill.len(), 1);
    for width in 0..INLINE_ENTRIES {
        assert_eq!(
            cache.get(&spill, &input(width as f32), || false),
            Some(output(width as f32))
        );
    }
    assert_eq!(cache.get(&spill, &input(10.0), || false), Some(output(10.0)));

    // Another cache in the same spill takes a block of its own, and neither sees the other's entries.
    for width in 20..20 + CACHE_SIZE {
        other.store(&mut spill, &input(width as f32), output(width as f32));
    }
    assert_eq!(spill.len(), 2);
    assert_eq!(cache.get(&spill, &input(25.0), || false), None);
    assert_eq!(other.get(&spill, &input(10.0), || false), None);
    assert_eq!(other.get(&spill, &input(25.0), || false), Some(output(25.0)));

    cache.clear(&mut spill);
    assert!(cache.is_empty(&spill) && cache.get(&spill, &input(10.0), || false).is_none());
    assert_eq!(
        other.get(&spill, &input(25.0), || false),
        Some(output(25.0)),
        "the other's block is untouched"
    );
    cache.store(&mut spill, &input(1.0), output(1.0));
    cache.store(&mut spill, &input(2.0), output(2.0));
    cache.store(&mut spill, &input(3.0), output(3.0));
    cache.store(&mut spill, &input(4.0), output(4.0));
    assert_eq!(spill.len(), 2, "a cleared cache fills its block again");
    assert_eq!(cache.get(&spill, &input(4.0), || false), Some(output(4.0)));
}

#[test]
fn storing_an_existing_measurement_updates_it_in_place() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    cache.store(&mut spill, &input(1.0), output(1.0));
    cache.store(&mut spill, &input(2.0), output(2.0));
    cache.store(&mut spill, &input(1.0), output(3.0));

    assert_eq!(cache.entries(&spill).flatten().count(), 2);
    assert_eq!(cache.get(&spill, &input(1.0), || false), Some(output(3.0)));
}

#[test]
fn measurements_with_margin_collapse_metadata_are_not_cached() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();

    let mut collapse_through = output(1.0);
    collapse_through.margins_can_collapse_through = true;
    cache.store(&mut spill, &input(1.0), collapse_through);
    assert_eq!(cache.get(&spill, &input(1.0), || false), None);

    let mut carried_margin = output(2.0);
    carried_margin.top_margin = CollapsibleMarginSet::from_margin(10.0);
    cache.store(&mut spill, &input(2.0), carried_margin);
    assert_eq!(cache.get(&spill, &input(2.0), || false), None);
}

#[test]
fn retrieving_a_measurement_only_marks_its_slot_as_used() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    cache.store(&mut spill, &input(1.0), output(1.0));
    cache.store(&mut spill, &input(2.0), output(2.0));
    cache.recently_used_entries = AtomicU16::new(0);
    let entries = cache.measure_entries.clone();

    assert_eq!(cache.get(&spill, &input(1.0), || false), Some(output(1.0)));
    assert_eq!(cache.measure_entries, entries);
    assert!(spill.is_empty(), "two measurements fit in the cache");
    assert_ne!(cache.recently_used_entries.load(Ordering::Relaxed), 0);
}

fn perform_layout_input(width: f32, height: f32) -> LayoutInput {
    LayoutInput {
        run_mode: RunMode::PerformLayout,
        known_dimensions: Size {
            width: Some(width),
            height: Some(height),
        },
        parent_size: Size {
            width: Some(width),
            height: Some(height),
        },
        ..input(width)
    }
}

/// Inputs that differ from `input`/`perform_layout_input` only in their mode
fn other_modes(input: LayoutInput) -> [LayoutInput; 4] {
    [
        LayoutInput {
            sizing_mode: SizingMode::ContentSize,
            ..input
        },
        LayoutInput {
            vertical_margins_are_collapsible: Line::TRUE,
            ..input
        },
        LayoutInput {
            vertical_margins_are_collapsible: Line {
                start: true,
                end: false,
            },
            ..input
        },
        LayoutInput {
            vertical_margins_are_collapsible: Line {
                start: false,
                end: true,
            },
            ..input
        },
    ]
}

#[test]
fn cache_mode_distinguishes_every_combination_of_inputs() {
    let mut modes = [CacheMode::INITIAL; 8];
    for (index, mode) in modes.iter_mut().enumerate() {
        *mode = CacheMode::from(&LayoutInput {
            sizing_mode: if index & 1 == 0 {
                SizingMode::ContentSize
            } else {
                SizingMode::InherentSize
            },
            vertical_margins_are_collapsible: Line {
                start: index & 2 != 0,
                end: index & 4 != 0,
            },
            ..input(1.0)
        });
    }
    for (index, mode) in modes.iter().enumerate() {
        assert!(!modes[..index].contains(mode));
    }
}

#[test]
fn retrieving_with_a_different_mode_misses_and_keeps_the_entries() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    cache.store(&mut spill, &perform_layout_input(100.0, 50.0), output(1.0));
    cache.store(&mut spill, &input(1.0), output(2.0));

    for other in other_modes(perform_layout_input(100.0, 50.0)) {
        assert_eq!(cache.get(&spill, &other, || false), None);
    }
    for other in other_modes(input(1.0)) {
        assert_eq!(cache.get(&spill, &other, || false), None);
    }

    assert_eq!(
        cache.get(&spill, &perform_layout_input(100.0, 50.0), || false),
        Some(output(1.0))
    );
    assert_eq!(cache.get(&spill, &input(1.0), || false), Some(output(2.0)));
}

#[test]
fn storing_with_a_different_mode_drops_the_existing_entries() {
    for other in other_modes(input(3.0)) {
        let mut cache = Cache::new();
        let mut spill = CacheSpill::new();
        cache.store(&mut spill, &perform_layout_input(100.0, 50.0), output(1.0));
        cache.store(&mut spill, &input(1.0), output(2.0));

        cache.store(&mut spill, &other, output(3.0));
        assert_eq!(cache.get(&spill, &other, || false), Some(output(3.0)));
        assert!(cache.final_layout_entry.is_none());
        assert_eq!(cache.entries(&spill).flatten().count(), 1);

        // The old entries are gone, even for inputs that have the mode that the cache had before
        cache.store(&mut spill, &input(4.0), output(4.0));
        assert_eq!(cache.get(&spill, &perform_layout_input(100.0, 50.0), || false), None);
        assert_eq!(cache.get(&spill, &input(1.0), || false), None);
        assert_eq!(cache.get(&spill, &other, || false), None);
        assert_eq!(cache.get(&spill, &input(4.0), || false), Some(output(4.0)));
    }

    for other in other_modes(perform_layout_input(100.0, 50.0)) {
        let mut cache = Cache::new();
        let mut spill = CacheSpill::new();
        cache.store(&mut spill, &perform_layout_input(100.0, 50.0), output(1.0));
        cache.store(&mut spill, &input(1.0), output(2.0));

        cache.store(&mut spill, &other, output(3.0));
        assert_eq!(cache.get(&spill, &other, || false), Some(output(3.0)));
        assert!(cache.entries(&spill).all(|entry| entry.is_none()));
        assert_eq!(cache.get(&spill, &perform_layout_input(100.0, 50.0), || false), None);
    }
}

#[test]
fn hidden_layouts_do_not_affect_the_cache() {
    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    cache.store(&mut spill, &input(1.0), output(1.0));
    cache.store(&mut spill, &LayoutInput::HIDDEN, output(2.0));
    assert_eq!(cache.get(&spill, &input(1.0), || false), Some(output(1.0)));
}

#[test]
#[cfg(debug_assertions)]
fn mode_change_evictions_are_counted_for_non_empty_caches_only() {
    let content_size = LayoutInput {
        sizing_mode: SizingMode::ContentSize,
        ..input(1.0)
    };
    let evictions = cache_mode_change_evictions();

    let mut cache = Cache::new();
    let mut spill = CacheSpill::new();
    cache.store(&mut spill, &content_size, output(1.0));
    cache.store(
        &mut spill,
        &LayoutInput {
            sizing_mode: SizingMode::ContentSize,
            ..input(2.0)
        },
        output(2.0),
    );
    assert_eq!(cache_mode_change_evictions(), evictions);

    cache.store(&mut spill, &input(1.0), output(1.0));
    assert_eq!(cache_mode_change_evictions(), evictions + 1);

    cache.clear(&mut spill);
    cache.store(&mut spill, &content_size, output(1.0));
    assert_eq!(cache_mode_change_evictions(), evictions + 1);
}
