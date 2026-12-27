//! Native presentation correctness only: no timing or profiling.
use super::*;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::WindowId,
};

#[test]
#[ignore = "requires a native display; use Xvfb on Linux"]
fn software_presents_on_owner_and_render_threads() {
    let mut builder = EventLoop::builder();
    #[cfg(windows)]
    {
        use winit::platform::windows::EventLoopBuilderExtWindows;
        builder.with_any_thread(true);
    }
    #[cfg(target_os = "linux")]
    {
        use winit::platform::x11::EventLoopBuilderExtX11;
        builder.with_x11().with_any_thread(true);
    }
    struct Test;
    impl ApplicationHandler for Test {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            let window = Arc::new(
                events
                    .create_window(Window::default_attributes().with_visible(false))
                    .unwrap(),
            );
            let mut software = Software::open(window, &crate::window::Options::default()).unwrap();
            exercise(&mut software);
            // The window stays owned by the event loop while the renderer moves, as in the host pipeline.
            std::thread::spawn(move || exercise(&mut software)).join().unwrap();
            events.exit();
        }
        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    }
    builder.build().unwrap().run_app(&mut Test).unwrap();
}

fn exercise(software: &mut Software) {
    let mut doc = Document::from_html("native-software", HTML);
    let mut scaled = ScaledList::new();
    for (size, scale, origin) in [((120, 80), 1.0, (0.0, 0.0)), ((180, 120), 1.5, (0.0, 23.5))] {
        let damage = doc.update(VP);
        software
            .prepare(scaled.update(&doc.current().unwrap().display_list, &damage, scale))
            .unwrap();
        doc.give_back_damage(damage);
        let list = scaled.get().unwrap().0;
        software
            .present(list, doc.engine_mut(), (size, origin), || false)
            .unwrap();
        let page_pixels = software.layers.scene.renderer.image().clone();
        assert_buffer(software, &page_pixels);
        // An OS repaint with no new document damage must restore the same pixels.
        software
            .present(list, doc.engine_mut(), (size, origin), || false)
            .unwrap();
        assert_buffer(software, &page_pixels);
        #[cfg(feature = "inspector")]
        {
            use crate::window::{Input, Options, Page, inspector::InspectorFrame};
            use winit::keyboard::ModifiersState;
            let mut page = Page::new(
                "inspected.html".into(),
                Options::default(),
                Document::from_html("inspected", HTML),
            );
            page.watched.clear();
            page.input(Input::Resized {
                size,
                scale,
                density: crate::document::ScreenDensity::UNKNOWN,
            });
            let mut frame = InspectorFrame::default();
            for visible in [true, false, true, false] {
                page.input(Input::Modifiers(ModifiersState::CONTROL | ModifiersState::SHIFT));
                for down in [true, false] {
                    page.input(Input::Key {
                        key: "W".into(),
                        code: "KeyW".into(),
                        text: None,
                        down,
                        repeat: false,
                    });
                }
                page.input(Input::Modifiers(ModifiersState::empty()));
                let damage = page.update(&mut None);
                page.record_inspector(&damage, &mut frame);
                page.doc.give_back_damage(damage);
                assert_eq!(frame.visible, visible);
                software.prepare_inspector(&frame).unwrap();
                software
                    .present(list, doc.engine_mut(), (size, origin), || false)
                    .unwrap();
                assert_eq!(
                    software.layers.scene.renderer.image(),
                    &page_pixels,
                    "overlay must not damage the retained page"
                );
                if visible {
                    let overlay = software.layers.inspector.as_mut().unwrap();
                    let mut fresh = cpu::Renderer::new();
                    fresh.set_view(size, (0.0, 0.0));
                    let expected = fresh.render(&overlay.mirror.list, &mut overlay.mirror.glyphs, None);
                    assert_eq!(overlay.scene.renderer.image(), expected);
                } else {
                    assert_buffer(software, &page_pixels);
                }
            }
        }
    }
}

fn assert_buffer(software: &mut Software, image: &Image) {
    // Windows retains a single DIB. On Linux softbuffer may rotate/discard back buffers, so the
    // native present/resize success is checked above, without assuming their contents survive.
    #[cfg(windows)]
    {
        let Some(Surface::Window(surface)) = &mut software.surface else {
            panic!("drawn to the window")
        };
        let buffer = surface.buffer_mut().unwrap();
        assert_eq!(buffer.age(), 1);
        let expected: Vec<_> = image
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| (u32::from(p[0]) << 16) | (u32::from(p[1]) << 8) | u32::from(p[2]))
            .collect();
        assert_eq!(&*buffer, expected);
    }
    #[cfg(not(windows))]
    let _ = (software, image);
}
