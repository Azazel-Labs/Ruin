// `state` keeps what survives a reload: edit this file while the window is open and the count stays.
state.count = state.count ?? 0;
state.time = state.time ?? 0.0;

fn show(count) {
    let node = by_id("count");
    set_text(node, `${count}`);
    set_class(node, "big", count >= 10);
}

show(state.count);

on(by_id("add"), "activated", || {
    state.count += 1;
    show(state.count);
});

each_frame(|dt| {
    state.time += dt;
    set_text(by_id("clock"), `${(state.time * 10.0).floor() / 10.0} s`);
});
