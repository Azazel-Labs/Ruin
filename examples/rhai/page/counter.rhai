// The page shows what's in `state`: {{count}} there is `state.count` here. It also survives a reload: edit this file
// while the window is open and the count stays.
state.count = state.count ?? 0;
state.time = state.time ?? 0.0;

on(by_id("add"), "activated", || state.count += 1);

each_frame(|dt| state.time += dt);
