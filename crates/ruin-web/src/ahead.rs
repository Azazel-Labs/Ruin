//! Compiles pipelines in the background. wgpu makes a pipeline with the browser's `createRenderPipeline`, which
//! the browser compiles on the thread of its GPU process that every tab draws with: for the seconds the paint
//! shader takes on some drivers, the whole browser stands still, and one that watches its GPU process can end it,
//! which loses the device. `createRenderPipelineAsync` compiles on other threads, several pipelines at once, but
//! wgpu has no call for it, so [`compiled_ahead`] makes that call on the browser's own device.

// DEBT(until wgpu can make a pipeline in the background): this stands in for the browser's own method while wgpu runs.

use std::cell::RefCell;
use std::rc::Rc;

use ruin::gpu::wgpu;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::js_sys::{Function, Object, Promise, Reflect};

/// The device's method wgpu makes a pipeline with, and the one that compiles in the background.
const MAKE: &str = "createRenderPipeline";
const MAKE_ASYNC: &str = "createRenderPipelineAsync";

/// What `make` makes with `device`, its pipelines compiled in the background first: `make` runs once to see which
/// pipelines it asks for, and again when the browser has them all, to be handed them. What the first run made is
/// dropped undrawn, its pipelines being empty stand-ins. A pipeline the browser didn't compile that way (it has no
/// such call, or refused this one) is made by the second run as wgpu makes it, which says what's wrong with it.
pub async fn compiled_ahead<T>(device: &wgpu::Device, make: impl Fn() -> T) -> T {
    let Some(browser) = device.as_webgpu().map(|d| JsValue::from(d.clone())) else {
        return make();
    };
    let mut ready = compile(&browser, || drop(make())).await;
    let _hook = method(&browser, MAKE).and_then(|make_now| {
        let this = browser.clone();
        Hook::new(&browser, move |desc| {
            let label = label(&desc);
            match ready.iter().position(|(l, _)| *l == label) {
                Some(i) => Ok(ready.remove(i).1),
                None => make_now.call1(&this, &desc),
            }
        })
    });
    make()
}

/// The pipelines `make` asks `device` for, by their labels, in order, compiled in the background.
async fn compile(device: &JsValue, make: impl FnOnce()) -> Vec<(Option<String>, JsValue)> {
    let Some(start) = method(device, MAKE_ASYNC) else {
        return Vec::new();
    };
    let started = Rc::new(RefCell::new(Vec::new()));
    let (this, list) = (device.clone(), started.clone());
    let hook = Hook::new(device, move |desc| {
        let compiling = start
            .call1(&this, &desc)
            .ok()
            .and_then(|p| p.dyn_into::<Promise>().ok());
        if let Some(compiling) = compiling {
            // Listened to from here on, so one that fails isn't reported as an unhandled rejection.
            list.borrow_mut().push((label(&desc), JsFuture::from(compiling)));
        }
        Ok(Object::new().into())
    });
    if hook.is_none() {
        return Vec::new();
    }
    make();
    drop(hook);
    let started = std::mem::take(&mut *started.borrow_mut());
    let mut ready = Vec::new();
    for (label, compiling) in started {
        if let Ok(pipeline) = compiling.await {
            ready.push((label, pipeline));
        }
    }
    ready
}

/// `device`'s method `name`, if the browser has it.
fn method(device: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(device, &name.into()).ok()?.dyn_into().ok()
}

/// The label of the pipeline `desc` describes.
fn label(desc: &JsValue) -> Option<String> {
    Reflect::get(desc, &"label".into()).ok()?.as_string()
}

/// Answers a device's `createRenderPipeline` for as long as it's kept.
struct Hook {
    device: JsValue,
    /// What answers: it must outlive the calls.
    _answer: Closure<dyn FnMut(JsValue) -> Result<JsValue, JsValue>>,
}

impl Hook {
    /// Answers `device`'s calls with `answer`, or `None` where the device can't be given a method.
    fn new(device: &JsValue, answer: impl FnMut(JsValue) -> Result<JsValue, JsValue> + 'static) -> Option<Hook> {
        let answer = Closure::<dyn FnMut(JsValue) -> Result<JsValue, JsValue>>::new(answer);
        // The device's own property, over the method every device shares.
        let set = Reflect::set(device, &MAKE.into(), answer.as_ref()).is_ok_and(|set| set);
        set.then(|| Hook {
            device: device.clone(),
            _answer: answer,
        })
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        // The shared method shows again.
        let _ = Reflect::delete_property(self.device.unchecked_ref::<Object>(), &MAKE.into());
    }
}
