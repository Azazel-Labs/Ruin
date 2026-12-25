//! What Android tells only its Java side: the clipboard, the user's text size, what the system's bars and keyboard
//! cover, and the color of the icons on those bars. All of it is asked through JNI, so the app needs no Java.
//!
//! What can change is read on the app's Java main thread, where Android keeps it, by a thread that wakes when the
//! window does ([`Watch`]): Android tells only a Java listener when the keyboard comes and goes.
//!
//! None of it needs unsafe code: `android-activity` has told `jni` of the process's Java VM, and the window is found
//! by asking Android for it ([`decor`]), as the pointers `AndroidApp` has would take unsafe code to use.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, mpsc};
use std::time::{Duration, Instant};

use jni::objects::{JObject, JString, JValue};
use jni::strings::JNIStr;
use jni::{Env, JavaVM, jni_sig, jni_str};
use winit::platform::android::activity::AndroidApp;
use winit::platform::android::activity::ndk::configuration::UiModeType;

use crate::document::EdgeInsets;

/// The app the window is in, from when it starts.
static APP: Mutex<Option<AndroidApp>> = Mutex::new(None);
/// A field is being typed into, so the phone's keyboard may come or go at any time.
static TYPING: AtomicBool = AtomicBool::new(false);

/// How long after the window last heard anything its bars and keyboard are watched: they slide into place.
const SETTLE: Duration = Duration::from_millis(600);
/// How often they're read meanwhile, and while a field is typed into after that.
const OFTEN: Duration = Duration::from_millis(50);
const TYPING_EVERY: Duration = Duration::from_millis(250);
/// How often a watch's screen is looked at, to see whether it's dimmed.
const GLANCE: Duration = Duration::from_millis(500);

pub(crate) fn start(app: AndroidApp) {
    *APP.lock().unwrap_or_else(PoisonError::into_inner) = Some(app);
}

pub(crate) fn app() -> Option<AndroidApp> {
    APP.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Whether the app runs on a watch, which it does or doesn't for good.
pub(crate) fn is_watch(app: &AndroidApp) -> bool {
    static WATCH: OnceLock<bool> = OnceLock::new();
    *WATCH.get_or_init(|| app.config().ui_mode_type() == UiModeType::Watch)
}

/// Whether a field is being typed into.
pub(crate) fn typing(on: bool) {
    TYPING.store(on, Ordering::Relaxed);
}

/// Asks Android something, on this thread. What goes wrong goes to logcat, as `what`.
fn ask<T>(what: &str, question: impl FnOnce(&mut Env<'_>) -> jni::errors::Result<T>) -> Option<T> {
    // The activity's own code told jni of the process's Java VM before it started the app.
    let answer = JavaVM::singleton().and_then(|vm| {
        // Everything the question makes is let go of when it's answered: this thread never returns to Java.
        vm.attach_current_thread(|env| env.with_local_frame(32, question))
    });
    answer
        .inspect_err(|e: &jni::errors::Error| eprintln!("ruin can't {what}: {e}"))
        .ok()
}

/// Asks on the app's Java main thread, where Android's views may be used, without waiting for it.
fn ask_main(
    app: &AndroidApp,
    what: &'static str,
    question: impl FnOnce(&mut Env<'_>) -> jni::errors::Result<()> + Send + 'static,
) {
    app.run_on_java_main_thread(Box::new(move || {
        ask(what, question);
    }));
}

/// The view that fills the app's window, or null while it has none. Android 10 and later say which it is, to any code
/// in the app; the activity itself is only had through a pointer.
fn decor<'a>(env: &mut Env<'a>) -> jni::errors::Result<JObject<'a>> {
    if AndroidApp::sdk_version() < 29 {
        return Ok(JObject::null());
    }
    let views = env
        .call_static_method(
            jni_str!("android/view/inspector/WindowInspector"),
            jni_str!("getGlobalWindowViews"),
            jni_sig!("()Ljava/util/List;"),
            &[],
        )?
        .l()?;
    // The activity's comes first: a dialog's or a menu's is added after it.
    if env
        .call_method(&views, jni_str!("isEmpty"), jni_sig!("()Z"), &[])?
        .z()?
    {
        return Ok(JObject::null());
    }
    env.call_method(
        &views,
        jni_str!("get"),
        jni_sig!("(I)Ljava/lang/Object;"),
        &[JValue::from(0)],
    )?
    .l()
}

/// A service of the system's, for the window that `decor` fills.
fn service<'a>(env: &mut Env<'a>, decor: &JObject<'_>, name: &str) -> jni::errors::Result<JObject<'a>> {
    let context = env
        .call_method(
            decor,
            jni_str!("getContext"),
            jni_sig!("()Landroid/content/Context;"),
            &[],
        )?
        .l()?;
    let name = env.new_string(name)?;
    env.call_method(
        &context,
        jni_str!("getSystemService"),
        jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
        &[JValue::from(&name)],
    )?
    .l()
}

/// The clipboard service, or null without a window.
fn clipboard<'a>(env: &mut Env<'a>) -> jni::errors::Result<JObject<'a>> {
    let decor = decor(env)?;
    if decor.is_null() {
        return Ok(decor);
    }
    service(env, &decor, "clipboard")
}

/// The text on the system's clipboard (`Some(None)` when it holds none), or `None` if it couldn't be read:
/// before Android 10 it never can.
pub(crate) fn pasted() -> Option<Option<String>> {
    ask("read the clipboard", |env| {
        let clipboard = clipboard(env)?;
        if clipboard.is_null() {
            return Ok(None);
        }
        let clip = env
            .call_method(
                &clipboard,
                jni_str!("getPrimaryClip"),
                jni_sig!("()Landroid/content/ClipData;"),
                &[],
            )?
            .l()?;
        if clip.is_null() {
            return Ok(Some(None));
        }
        let items = env
            .call_method(&clip, jni_str!("getItemCount"), jni_sig!("()I"), &[])?
            .i()?;
        for i in 0..items {
            let item = env
                .call_method(
                    &clip,
                    jni_str!("getItemAt"),
                    jni_sig!("(I)Landroid/content/ClipData$Item;"),
                    &[JValue::from(i)],
                )?
                .l()?;
            let text = env
                .call_method(&item, jni_str!("getText"), jni_sig!("()Ljava/lang/CharSequence;"), &[])?
                .l()?;
            if text.is_null() {
                continue;
            }
            let text = env
                .call_method(&text, jni_str!("toString"), jni_sig!("()Ljava/lang/String;"), &[])?
                .l()?;
            return Ok(Some(Some(env.cast_local::<JString<'_>>(text)?.try_to_string(env)?)));
        }
        Ok(Some(None))
    })
    .flatten()
}

/// Puts `text` on the system's clipboard. Returns whether it's there.
pub(crate) fn copied(text: &str) -> bool {
    ask("copy to the clipboard", |env| {
        let clipboard = clipboard(env)?;
        if clipboard.is_null() {
            return Ok(false);
        }
        let (label, text) = (env.new_string("")?, env.new_string(text)?);
        let clip = env
            .call_static_method(
                jni_str!("android/content/ClipData"),
                jni_str!("newPlainText"),
                jni_sig!("(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"),
                &[JValue::from(&label), JValue::from(&text)],
            )?
            .l()?;
        env.call_method(
            &clipboard,
            jni_str!("setPrimaryClip"),
            jni_sig!("(Landroid/content/ClipData;)V"),
            &[JValue::from(&clip)],
        )?;
        Ok(true)
    })
    .unwrap_or(false)
}

/// Asks a car's knob service to tell the window's view of the knob, or, not `on`, to move its focus itself again.
/// Without the service, or before the knob is first used, nothing comes of it.
pub(crate) fn take_knob(app: &AndroidApp, on: bool) {
    // android.R.id.content, and AccessibilityEvent's TYPE_VIEW_ACCESSIBILITY_FOCUSED and _FOCUS_CLEARED.
    const CONTENT: i32 = 0x0102_0002;
    const FOCUSED: i32 = 0x8000;
    const FOCUS_CLEARED: i32 = 0x1_0000;
    ask_main(app, "take the car's knob", move |env| {
        let decor = decor(env)?;
        if decor.is_null() {
            return Ok(());
        }
        let content = env
            .call_method(
                &decor,
                jni_str!("findViewById"),
                jni_sig!("(I)Landroid/view/View;"),
                &[JValue::from(CONTENT)],
            )?
            .l()?;
        let manager = service(env, &decor, "accessibility")?;
        if content.is_null() || manager.is_null() {
            return Ok(());
        }
        // The activity's own view, which its keyboard types into.
        let view = env
            .call_method(
                &content,
                jni_str!("getChildAt"),
                jni_sig!("(I)Landroid/view/View;"),
                &[JValue::from(0)],
            )?
            .l()?;
        if view.is_null() {
            return Ok(());
        }
        // The service only talks to a view with the focus, and one that loses it to a touch confuses it: the knob's next
        // press would go to the car's own bar.
        env.call_method(
            &view,
            jni_str!("setFocusableInTouchMode"),
            jni_sig!("(Z)V"),
            &[JValue::from(true)],
        )?;
        env.call_method(&view, jni_str!("requestFocus"), jni_sig!("()Z"), &[])?;
        if !env
            .call_method(&manager, jni_str!("isEnabled"), jni_sig!("()Z"), &[])?
            .z()?
        {
            return Ok(());
        }
        let event = env
            .call_static_method(
                jni_str!("android/view/accessibility/AccessibilityEvent"),
                jni_str!("obtain"),
                jni_sig!("(I)Landroid/view/accessibility/AccessibilityEvent;"),
                &[JValue::from(if on { FOCUSED } else { FOCUS_CLEARED })],
            )?
            .l()?;
        // What Google's car-ui-lib sends, whose name it goes by.
        let name = env.new_string("com.android.car.ui.utils.DIRECT_MANIPULATION")?;
        env.call_method(
            &event,
            jni_str!("setClassName"),
            jni_sig!("(Ljava/lang/CharSequence;)V"),
            &[JValue::from(&name)],
        )?;
        env.call_method(
            &event,
            jni_str!("setSource"),
            jni_sig!("(Landroid/view/View;)V"),
            &[JValue::from(&view)],
        )?;
        env.call_method(
            &manager,
            jni_str!("sendAccessibilityEvent"),
            jni_sig!("(Landroid/view/accessibility/AccessibilityEvent;)V"),
            &[JValue::from(&event)],
        )?;
        Ok(())
    });
}

/// Ticks the phone's motor as one of its own keys does, unless the user has that off. It needs no permission.
pub(crate) fn tick() {
    // HapticFeedbackConstants.VIRTUAL_KEY.
    const VIRTUAL_KEY: i32 = 1;
    let Some(app) = app() else { return };
    ask_main(&app, "tick the motor", |env| {
        let decor = decor(env)?;
        if !decor.is_null() {
            env.call_method(
                &decor,
                jni_str!("performHapticFeedback"),
                jni_sig!("(I)Z"),
                &[JValue::from(VIRTUAL_KEY)],
            )?;
        }
        Ok(())
    });
}

/// Makes the icons on the system's bars dark, for a light page, or light.
pub(crate) fn dark_bar_icons(dark: bool) {
    // WindowInsetsController's APPEARANCE_LIGHT_STATUS_BARS and APPEARANCE_LIGHT_NAVIGATION_BARS, and the flags of
    // the same names that View had before it.
    const APPEARANCE: i32 = 8 | 16;
    const FLAGS: i32 = 0x2000 | 0x10;
    let Some(app) = app() else { return };
    ask_main(&app, "color the system's bars", move |env| {
        let decor = decor(env)?;
        if decor.is_null() {
            return Ok(());
        }
        if AndroidApp::sdk_version() >= 30 {
            let controller = env
                .call_method(
                    &decor,
                    jni_str!("getWindowInsetsController"),
                    jni_sig!("()Landroid/view/WindowInsetsController;"),
                    &[],
                )?
                .l()?;
            if !controller.is_null() {
                let appearance = if dark { APPEARANCE } else { 0 };
                env.call_method(
                    &controller,
                    jni_str!("setSystemBarsAppearance"),
                    jni_sig!("(II)V"),
                    &[JValue::from(appearance), JValue::from(APPEARANCE)],
                )?;
            }
            return Ok(());
        }
        let had = env
            .call_method(&decor, jni_str!("getSystemUiVisibility"), jni_sig!("()I"), &[])?
            .i()?;
        let flags = had & !FLAGS | if dark { FLAGS } else { 0 };
        env.call_method(
            &decor,
            jni_str!("setSystemUiVisibility"),
            jni_sig!("(I)V"),
            &[JValue::from(flags)],
        )?;
        Ok(())
    });
}

/// What Android says of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reading {
    /// How far in from each edge the system's bars, cutouts and keyboard reach, in device pixels. `None` before
    /// Android 11, which says it only through the activity's content rectangle.
    pub(crate) covered: Option<EdgeInsets>,
    /// The user's text size over the usual one.
    pub(crate) text_scale: f32,
    /// The screen is round, as a watch's is.
    pub(crate) round: bool,
    /// The screen is dimmed and seldom drawn, as a watch's is while nobody uses it.
    pub(crate) dimmed: bool,
}

/// Whether the screen the window is on dozes: lit, but dimly, and drawn now and then.
fn dimmed(env: &mut Env<'_>, decor: &JObject<'_>) -> jni::errors::Result<bool> {
    // Display's STATE_DOZE and STATE_DOZE_SUSPEND.
    const DOZE: i32 = 3;
    const DOZE_SUSPEND: i32 = 4;
    let display = env
        .call_method(decor, jni_str!("getDisplay"), jni_sig!("()Landroid/view/Display;"), &[])?
        .l()?;
    if display.is_null() {
        return Ok(false);
    }
    let state = env
        .call_method(&display, jni_str!("getState"), jni_sig!("()I"), &[])?
        .i()?;
    Ok(state == DOZE || state == DOZE_SUSPEND)
}

/// How far in `insets` (a `WindowInsets`, or null) says the system reaches.
fn insets(env: &mut Env<'_>, insets: &JObject<'_>) -> jni::errors::Result<Option<EdgeInsets>> {
    if insets.is_null() {
        return Ok(None);
    }
    let mut kinds = 0;
    for kind in [jni_str!("systemBars"), jni_str!("displayCutout"), jni_str!("ime")] {
        kinds |= env
            .call_static_method(jni_str!("android/view/WindowInsets$Type"), kind, jni_sig!("()I"), &[])?
            .i()?;
    }
    let reach = env
        .call_method(
            insets,
            jni_str!("getInsets"),
            jni_sig!("(I)Landroid/graphics/Insets;"),
            &[JValue::from(kinds)],
        )?
        .l()?;
    let mut edge =
        |name: &JNIStr| -> jni::errors::Result<f32> { Ok(env.get_field(&reach, name, jni_sig!("I"))?.i()? as f32) };
    Ok(Some(EdgeInsets {
        top: edge(jni_str!("top"))?,
        right: edge(jni_str!("right"))?,
        bottom: edge(jni_str!("bottom"))?,
        left: edge(jni_str!("left"))?,
    }))
}

/// The user's text size, and whether the screen is round.
fn configured(env: &mut Env<'_>) -> jni::errors::Result<(f32, bool)> {
    let resources = env
        .call_static_method(
            jni_str!("android/content/res/Resources"),
            jni_str!("getSystem"),
            jni_sig!("()Landroid/content/res/Resources;"),
            &[],
        )?
        .l()?;
    let configuration = env
        .call_method(
            &resources,
            jni_str!("getConfiguration"),
            jni_sig!("()Landroid/content/res/Configuration;"),
            &[],
        )?
        .l()?;
    let scale = env
        .get_field(&configuration, jni_str!("fontScale"), jni_sig!("F"))?
        .f()?;
    let round = env
        .call_method(&configuration, jni_str!("isScreenRound"), jni_sig!("()Z"), &[])?
        .z()?;
    Ok((scale, round))
}

/// Reads the window's own insets, keyboard and all: on the Java main thread, once the window is up.
fn read(env: &mut Env<'_>) -> jni::errors::Result<Reading> {
    let mut covered = None;
    let mut dim = false;
    if AndroidApp::sdk_version() >= 30 {
        let decor = decor(env)?;
        if !decor.is_null() {
            dim = dimmed(env, &decor)?;
            let root = env
                .call_method(
                    &decor,
                    jni_str!("getRootWindowInsets"),
                    jni_sig!("()Landroid/view/WindowInsets;"),
                    &[],
                )?
                .l()?;
            covered = insets(env, &root)?;
        }
    }
    let (text_scale, round) = configured(env)?;
    Ok(Reading {
        covered,
        text_scale,
        round,
        dimmed: dim,
    })
}

/// What the first frame is laid out with, before the window has insets of its own: what Android expects them to be.
/// On any thread.
fn expect(env: &mut Env<'_>) -> jni::errors::Result<Reading> {
    let mut covered = None;
    if AndroidApp::sdk_version() >= 30 {
        let decor = decor(env)?;
        if !decor.is_null() {
            let manager = service(env, &decor, "window")?;
            let metrics = env
                .call_method(
                    &manager,
                    jni_str!("getCurrentWindowMetrics"),
                    jni_sig!("()Landroid/view/WindowMetrics;"),
                    &[],
                )?
                .l()?;
            let expected = env
                .call_method(
                    &metrics,
                    jni_str!("getWindowInsets"),
                    jni_sig!("()Landroid/view/WindowInsets;"),
                    &[],
                )?
                .l()?;
            covered = insets(env, &expected)?;
        }
    }
    let (text_scale, round) = configured(env)?;
    Ok(Reading {
        covered,
        text_scale,
        round,
        dimmed: false,
    })
}

/// Keeps what Android says of the window up to date, and wakes the window when it changes.
#[derive(Debug)]
pub(crate) struct Watch {
    now: Arc<Mutex<Option<Reading>>>,
    poke: mpsc::SyncSender<()>,
}

impl Watch {
    /// Starts watching the app's window; `wake` wakes its event loop.
    pub(crate) fn new(wake: impl Fn() + Send + Sync + 'static) -> Option<Watch> {
        let app = app()?;
        let now = Arc::new(Mutex::new(ask("read the window's insets", expect)));
        let (poke, poked) = mpsc::sync_channel(1);
        let told = now.clone();
        std::thread::Builder::new()
            .name("ruin android".to_owned())
            .spawn(move || watch(&app, &told, &poked, Arc::new(wake)))
            .ok()?;
        Some(Watch { now, poke })
    }

    /// The last reading, having asked for the next.
    pub(crate) fn reading(&self) -> Option<Reading> {
        // Full means it's been asked already.
        _ = self.poke.try_send(());
        *self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Reads the window after each poke until it has settled, and on while a field is typed into.
///
/// A watch's screen dims and lights up with no word to the app but to a Java listener, so there it's looked at now and
/// then too, while the app has the screen. A watch that sleeps between the dimmed screen's minutes doesn't wake for it.
fn watch(
    app: &AndroidApp,
    told: &Arc<Mutex<Option<Reading>>>,
    poked: &mpsc::Receiver<()>,
    wake: Arc<dyn Fn() + Send + Sync>,
) {
    let mut dim = false;
    loop {
        if is_watch(app) && app.native_window().is_some() {
            match poked.recv_timeout(GLANCE) {
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    let now = ask("ask whether the screen is dimmed", |env| {
                        let decor = decor(env)?;
                        Ok(!decor.is_null() && dimmed(env, &decor)?)
                    });
                    if now.is_none_or(|now| now == dim) {
                        continue;
                    }
                    dim = !dim;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
                Ok(()) => {}
            }
        } else if poked.recv().is_err() {
            return;
        }
        let mut heard = Instant::now();
        // A hidden app has no surface, and nothing to keep clear of.
        while app.native_window().is_some() {
            let (told, wake) = (told.clone(), wake.clone());
            ask_main(app, "read the window's insets", move |env| {
                let mut reading = read(env)?;
                let mut now = told.lock().unwrap_or_else(PoisonError::into_inner);
                // A window that isn't up yet has none, and is still laid out for the ones it will have.
                reading.covered = reading.covered.or(now.and_then(|was| was.covered));
                if now.replace(reading) != Some(reading) {
                    drop(now);
                    wake();
                }
                Ok(())
            });
            let settling = heard.elapsed() < SETTLE;
            if !settling && !TYPING.load(Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(if settling { OFTEN } else { TYPING_EVERY });
            if poked.try_recv().is_ok() {
                heard = Instant::now();
            }
        }
    }
}
