//! The app on Apple TV: a view of UIKit's that the page is drawn on, and the remote. `cargo xtask ios --run
//! examples/tv` builds it and opens it in the simulator, on a Mac.

// DEBT(until winit has windows for tvOS and a remote's buttons): the app opens its window itself, as Ruin's window is
// winit's.

mod screen;

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::AnyClass;
use objc2::{ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_core_foundation::{CGRect, CGSize};
use objc2_foundation::{
    NSObject, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes, NSSet, NSString, NSUserDefaults, ns_string,
};
use objc2_game_controller::{GCController, GCMicroGamepad};
use objc2_quartz_core::{CADisplayLink, CAMetalLayer};
use objc2_ui_kit::{
    UIApplication, UIApplicationDelegate, UIPress, UIPressType, UIPressesEvent, UIResponder, UIScene,
    UISceneConnectionOptions, UISceneDelegate, UISceneSession, UIView, UIViewController, UIWindow, UIWindowScene,
    UIWindowSceneDelegate,
};
use ruin::{Document, Swipe, Viewport};

use crate::buttons::Buttons;
use crate::tv::{self, Tv};
use screen::Screen;

/// How wide a TV is in the page's pixels, whatever its resolution.
const WIDE: f64 = 960.0;

/// Runs the app. It doesn't return: the system ends it.
pub fn run() -> ! {
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    // Info.plist names this one, so it has to be there before the system looks for it.
    _ = Scene::class();
    UIApplication::main(None, Some(&NSString::from_class(App::class())), mtm)
}

define_class!(
    // SAFETY: NSObject has no rules for its subclasses, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LamplightApp"]
    struct App;

    unsafe impl NSObjectProtocol for App {}

    unsafe impl UIApplicationDelegate for App {}
);

define_class!(
    // SAFETY: UIResponder has no rules for its subclasses that this breaks, and this has no Drop.
    #[unsafe(super(UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LamplightScene"]
    #[ivars = RefCell<Option<(Retained<UIWindow>, Retained<Stage>)>>]
    struct Scene;

    impl Scene {
        #[unsafe(method_id(init))]
        fn init(this: objc2::rc::Allocated<Self>) -> Retained<Self> {
            let this = this.set_ivars(RefCell::new(None));
            // SAFETY: UIResponder's init takes nothing and returns the object.
            unsafe { msg_send![super(this), init] }
        }
    }

    unsafe impl NSObjectProtocol for Scene {}

    unsafe impl UISceneDelegate for Scene {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn connect(&self, scene: &UIScene, _: &UISceneSession, _: &UISceneConnectionOptions) {
            let Some(scene) = scene.downcast_ref::<UIWindowScene>() else { return };
            let mtm = self.mtm();
            let window = UIWindow::initWithWindowScene(mtm.alloc(), scene);
            let stage = Stage::new(mtm, window.bounds());
            let holder = UIViewController::new(mtm);
            holder.setView(Some(&stage));
            window.setRootViewController(Some(&holder));
            window.makeKeyAndVisible();
            stage.start(scene.screen().nativeScale());
            *self.ivars().borrow_mut() = Some((window, stage));
        }

        #[unsafe(method(sceneWillEnterForeground:))]
        fn enter(&self, _: &UIScene) {
            self.pause(false);
        }

        #[unsafe(method(sceneDidEnterBackground:))]
        fn leave(&self, _: &UIScene) {
            self.pause(true);
        }
    }

    unsafe impl UIWindowSceneDelegate for Scene {}
);

impl Scene {
    /// Stops drawing while another app is in front, as the system asks of what uses the GPU.
    fn pause(&self, paused: bool) {
        if let Some((_, stage)) = &*self.ivars().borrow() {
            stage.pause(paused);
        }
    }
}

/// The app's page, once the view has a size.
struct Show {
    doc: Document,
    tv: Tv,
    screen: Screen,
    frames: Retained<CADisplayLink>,
    /// When the last frame was, on the system's clock, and the page's own time.
    last: Option<f64>,
    buttons: Buttons,
    playing: bool,
}

define_class!(
    // SAFETY: UIView asks a subclass to give `layerClass` a CALayer's class, which CAMetalLayer is. This has no Drop.
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LamplightStage"]
    #[ivars = RefCell<Option<Show>>]
    struct Stage;

    impl Stage {
        #[unsafe(method(layerClass))]
        fn layer_class() -> &'static AnyClass {
            CAMetalLayer::class()
        }

        // The remote's buttons go to the view that has UIKit's own focus, and there's only this one.
        #[unsafe(method(canBecomeFocused))]
        fn can_become_focused(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeFirstResponder))]
        fn can_become_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(pressesBegan:withEvent:))]
        fn began(&self, presses: &NSSet<UIPress>, event: Option<&UIPressesEvent>) {
            if !self.press(presses, true) {
                // SAFETY: what the system called this with. It leaves the app when Back gets to it.
                unsafe { msg_send![super(self), pressesBegan: presses, withEvent: event] }
            }
        }

        #[unsafe(method(pressesEnded:withEvent:))]
        fn ended(&self, presses: &NSSet<UIPress>, event: Option<&UIPressesEvent>) {
            if !self.press(presses, false) {
                // SAFETY: as above.
                unsafe { msg_send![super(self), pressesEnded: presses, withEvent: event] }
            }
        }

        #[unsafe(method(pressesCancelled:withEvent:))]
        fn cancelled(&self, presses: &NSSet<UIPress>, event: Option<&UIPressesEvent>) {
            if !self.press(presses, false) {
                // SAFETY: as above.
                unsafe { msg_send![super(self), pressesCancelled: presses, withEvent: event] }
            }
        }

        #[unsafe(method(frame:))]
        fn frame(&self, link: &CADisplayLink) {
            self.draw(link.targetTimestamp());
        }
    }

    unsafe impl NSObjectProtocol for Stage {}
);

impl Stage {
    fn new(mtm: MainThreadMarker, frame: CGRect) -> Retained<Stage> {
        let this = mtm.alloc::<Stage>().set_ivars(RefCell::new(None));
        // SAFETY: UIView's own initializer, with its own argument.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    /// Opens the page, on a TV with `scale` pixels to a point.
    fn start(&self, scale: f64) {
        self.setContentScaleFactor(scale);
        let mut doc = tv::page();
        doc.set_system_fonts(true);
        let kept = NSUserDefaults::standardUserDefaults().stringForKey(ns_string!("watched"));
        let tv = Tv::new(&mut doc, kept.map(|k| k.to_string()).as_deref());
        let screen = match Screen::open(self.retain().into_super(), self.pixels()) {
            Ok(screen) => screen,
            Err(e) => return eprintln!("the page can't be drawn: {e}"),
        };
        // SAFETY: `frame:` is this view's, and takes the display link.
        let frames = unsafe { CADisplayLink::displayLinkWithTarget_selector(self, sel!(frame:)) };
        // SAFETY: the main thread's run loop, on the main thread, and a mode of the system's.
        unsafe { frames.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        *self.ivars().borrow_mut() = Some(Show {
            doc,
            tv,
            screen,
            frames,
            last: None,
            buttons: Buttons::default(),
            playing: false,
        });
        self.becomeFirstResponder();
    }

    fn pause(&self, paused: bool) {
        let mut show = self.ivars().borrow_mut();
        let Some(show) = &mut *show else { return };
        show.frames.setPaused(paused);
        show.last = None;
        show.buttons.let_go();
        if paused {
            keep(&show.tv);
        }
    }

    fn pixels(&self) -> (u32, u32) {
        let CGSize { width, height } = self.bounds().size;
        let scale = self.contentScaleFactor();
        ((width * scale).round() as u32, (height * scale).round() as u32)
    }

    /// Takes buttons of the remote's. Returns `false` when they're the system's.
    fn press(&self, presses: &NSSet<UIPress>, down: bool) -> bool {
        let mut show = self.ivars().borrow_mut();
        let Some(show) = &mut *show else { return false };
        let mut taken = true;
        for press in presses {
            taken &= name(press.r#type()).is_some_and(|key| show.buttons.press(&mut show.doc, &mut show.tv, key, down));
        }
        taken
    }

    fn draw(&self, now: f64) {
        let mut show = self.ivars().borrow_mut();
        let Some(show) = &mut *show else { return };
        let seconds = show.last.replace(now).map_or(0.0, |last| now - last);
        show.doc.set_time(show.doc.time() + seconds);
        show.buttons.frame(&mut show.doc, &mut show.tv, seconds);
        show.tv.swipe(&mut show.doc, finger());
        show.tv.frame(&mut show.doc, seconds);
        if show.playing != show.tv.is_playing() {
            show.playing = !show.playing;
            // The TV would turn to its screen saver in the middle of a show.
            UIApplication::sharedApplication(self.mtm()).setIdleTimerDisabled(show.playing);
            // Kept as a show starts and stops: a TV closes an app that's left whenever it likes.
            keep(&show.tv);
        }
        let size = self.pixels();
        if size.0 == 0 || size.1 == 0 {
            return;
        }
        let scale = (f64::from(size.0) / WIDE) as f32;
        let damage = show.doc.update(Viewport {
            width: size.0 as f32 / scale,
            height: size.1 as f32 / scale,
            auto_height: false,
        });
        show.screen.draw(&mut show.doc, damage, scale, size);
    }
}

/// A button of the remote's as the web names it.
fn name(press: UIPressType) -> Option<&'static str> {
    Some(match press {
        UIPressType::UpArrow => "ArrowUp",
        UIPressType::DownArrow => "ArrowDown",
        UIPressType::LeftArrow => "ArrowLeft",
        UIPressType::RightArrow => "ArrowRight",
        UIPressType::Select => "Enter",
        UIPressType::Menu => "BrowserBack",
        UIPressType::PlayPause => "MediaPlayPause",
        _ => return None,
    })
}

/// Where the finger is on the remote's touch surface. UIKit's own touches say how far it went and not where it is, which
/// circling around the edge needs.
fn finger() -> Swipe {
    // SAFETY: these only read, on the main thread, which is where the system changes them.
    unsafe {
        for controller in GCController::controllers() {
            // A gamepad has the remote's parts too, and its d-pad comes as presses.
            let Some(remote) = controller
                .microGamepad()
                .filter(|_| controller.extendedGamepad().is_none())
            else {
                continue;
            };
            let at = place(&remote);
            if at != (0.0, 0.0) {
                return Swipe::at(at.0, at.1);
            }
        }
    }
    Swipe::lifted()
}

/// Where the finger is from the middle, right and down, or the middle itself with no finger on it.
///
/// # Safety
///
/// It's the main thread.
unsafe fn place(remote: &GCMicroGamepad) -> (f32, f32) {
    // SAFETY: the caller's word.
    unsafe {
        if !remote.reportsAbsoluteDpadValues() {
            remote.setReportsAbsoluteDpadValues(true);
        }
        let pad = remote.dpad();
        (pad.xAxis().value(), -pad.yAxis().value())
    }
}

/// Keeps how far the shows were watched. An app on Apple TV has no files of its own that stay.
fn keep(tv: &Tv) {
    // SAFETY: a string is a property list's value.
    unsafe {
        NSUserDefaults::standardUserDefaults()
            .setObject_forKey(Some(&NSString::from_str(&tv.kept())), ns_string!("watched"));
    }
}
