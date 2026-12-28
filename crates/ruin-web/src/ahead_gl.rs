//! Compiles pipelines in the background with WebGL 2, as `ahead.rs` does with WebGPU. wgpu asks whether each program linked
//! as soon as it has asked for it, which makes the browser wait for its shader compiler: seconds in all where it goes
//! through Direct3D. Browsers compile on other threads for as long as nobody asks, and say when they're done
//! (`KHR_parallel_shader_compile`), so [`compiled_ahead`] answers wgpu's questions itself until then.

// DEBT(until wgpu waits for KHR_parallel_shader_compile itself): this stands in for the browser's methods while wgpu runs.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::js_sys::{self, Array, Function, Object, Promise, Reflect};

/// `COMPLETION_STATUS_KHR`: whether a program has linked, or failed to, without waiting for it.
const DONE: u32 = 0x91B1;
/// Milliseconds between two looks at whether they have.
const LOOK_MS: i32 = 10;

/// What wgpu calls to make a program out of its shaders and then see what's in it, and what it's told at first.
/// `createProgram` isn't among them: the programs are made, and kept.
const TOLD: [(&str, Told); 9] = [
    ("getShaderParameter", Told::Yes),
    ("getShaderInfoLog", Told::Nothing),
    ("getProgramParameter", Told::Yes),
    ("getProgramInfoLog", Told::Nothing),
    ("getUniformBlockIndex", Told::Zero),
    ("uniformBlockBinding", Told::Nothing),
    ("getUniformLocation", Told::Nothing),
    ("uniform1i", Told::Nothing),
    ("useProgram", Told::Nothing),
];

/// What makes a program, and has been done for one that's handed over.
const MAKES: [(&str, Told); 6] = [
    ("shaderSource", Told::Nothing),
    ("compileShader", Told::Nothing),
    ("getShaderParameter", Told::Yes),
    ("getShaderInfoLog", Told::Nothing),
    ("attachShader", Told::Nothing),
    ("linkProgram", Told::Nothing),
];

#[derive(Clone, Copy)]
enum Told {
    Nothing,
    Yes,
    Zero,
}

impl Told {
    fn value(self) -> JsValue {
        match self {
            Told::Nothing => JsValue::NULL,
            Told::Yes => JsValue::TRUE,
            Told::Zero => 0.into(),
        }
    }
}

/// What `make` makes on the device of `gl`, a canvas's WebGL 2 context, its programs compiled in the background first:
/// `make` runs once to start them all, and again when the browser has them, to be handed them in the same order. What
/// the first run made is dropped undrawn: it was told nothing true about its programs. Where the browser can't say when
/// it's done, `make` runs once, and waits.
pub async fn compiled_ahead<T>(gl: &JsValue, make: impl Fn() -> T) -> T {
    let says_when = call(gl, "getExtension", &["KHR_parallel_shader_compile".into()]);
    if says_when.is_none_or(|e| e.is_null() || e.is_undefined()) {
        return make();
    }
    let programs = Rc::new(RefCell::new(VecDeque::new()));
    if start(gl, &programs, || drop(make())).is_none() {
        return make();
    }
    loop {
        let compiling = programs.borrow().iter().any(|p: &JsValue| {
            // A context that's lost answers nothing: there's no more to wait for.
            call(gl, "getProgramParameter", &[p.clone(), DONE.into()]).is_some_and(|done| done.is_falsy())
        });
        let lost = call(gl, "isContextLost", &[]).is_none_or(|lost| lost.is_truthy());
        if !compiling || lost {
            break;
        }
        sleep(LOOK_MS).await;
    }
    let _hooks = hand_over(gl, programs);
    make()
}

/// Runs `make` with the programs it asks for started, and put in `programs`, and its questions about them answered.
fn start(gl: &JsValue, programs: &Rc<RefCell<VecDeque<JsValue>>>, make: impl FnOnce()) -> Option<()> {
    let mut hooks = Vec::new();
    for (name, told) in TOLD {
        hooks.push(Hook::new(gl, name, move |_| Ok(told.value()))?);
    }
    // What's dropped with the first run leaves its programs for the second.
    hooks.push(Hook::new(gl, "deleteProgram", |_| Ok(JsValue::UNDEFINED))?);
    let (create, this, list) = (method(gl, "createProgram")?, gl.clone(), programs.clone());
    hooks.push(Hook::new(gl, "createProgram", move |_| {
        let program = create.call0(&this)?;
        list.borrow_mut().push_back(program.clone());
        Ok(program)
    })?);
    make();
    Some(())
}

/// Hands `programs` to who next asks for one, in order, until what's returned is dropped: linked, whatever is done to
/// make them.
fn hand_over(gl: &JsValue, programs: Rc<RefCell<VecDeque<JsValue>>>) -> Vec<Hook> {
    // Whether the program being made is one of them: one more than there were is made as ever.
    let handed = Rc::new(RefCell::new(false));
    let mut hooks = Vec::new();
    if let Some(create) = method(gl, "createProgram") {
        let (this, handed) = (gl.clone(), handed.clone());
        hooks.extend(Hook::new(gl, "createProgram", move |_| {
            let next = programs.borrow_mut().pop_front();
            *handed.borrow_mut() = next.is_some();
            next.map_or_else(|| create.call0(&this), Ok)
        }));
    }
    for (name, told) in MAKES {
        let Some(real) = method(gl, name) else { continue };
        let (this, handed) = (gl.clone(), handed.clone());
        hooks.extend(Hook::new(gl, name, move |args| match *handed.borrow() {
            true => Ok(told.value()),
            false => real.apply(&this, args),
        }));
    }
    hooks
}

/// What `gl` answers to its method `name`, or `None` where it has none or it throws.
pub fn call(gl: &JsValue, name: &str, args: &[JsValue]) -> Option<JsValue> {
    let args: Array = args.iter().collect();
    method(gl, name)?.apply(gl, &args).ok()
}

fn method(gl: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(gl, &name.into()).ok()?.dyn_into().ok()
}

/// Waits `ms` milliseconds, in a page or a worker.
async fn sleep(ms: i32) {
    let global = js_sys::global();
    let promise = Promise::new(&mut |resolve, _| {
        let set = Reflect::get(&global, &"setTimeout".into()).and_then(|f| f.dyn_into::<Function>());
        if set.and_then(|f| f.call2(&global, &resolve, &ms.into())).is_err() {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        }
    });
    let _ = JsFuture::from(promise).await;
}

type Answer = Closure<dyn FnMut(JsValue, JsValue, JsValue) -> Result<JsValue, JsValue>>;

/// Answers one of a context's methods for as long as it's kept.
struct Hook {
    gl: JsValue,
    name: &'static str,
    /// What answers: it must outlive the calls.
    _answer: Answer,
}

impl Hook {
    /// Answers calls of `gl`'s method `name` with `answer`, given its arguments (up to three, as many as any here has),
    /// or `None` where the context can't be given a method.
    fn new(
        gl: &JsValue,
        name: &'static str,
        mut answer: impl FnMut(&Array) -> Result<JsValue, JsValue> + 'static,
    ) -> Option<Hook> {
        let answer: Answer = Closure::new(move |a: JsValue, b: JsValue, c: JsValue| {
            let args = Array::new();
            for arg in [a, b, c].into_iter().take_while(|arg| !arg.is_undefined()) {
                args.push(&arg);
            }
            answer(&args)
        });
        // The context's own property, over the method every context shares.
        let set = Reflect::set(gl, &name.into(), answer.as_ref()).is_ok_and(|set| set);
        set.then(|| Hook {
            gl: gl.clone(),
            name,
            _answer: answer,
        })
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        // The shared method shows again.
        let _ = Reflect::delete_property(self.gl.unchecked_ref::<Object>(), &self.name.into());
    }
}
