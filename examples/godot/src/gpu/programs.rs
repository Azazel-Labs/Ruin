//! Ruin's shaders and their pipelines, made once for every page, on threads of their own: compiling them for the
//! player's graphics card takes its driver seconds the first time it sees them, and only the driver can keep the
//! result. A page is drawn by the CPU until what it needs is there ([`crate::page`]).
//!
//! What draws most pages comes first, with three small shaders in place of the page's big one, as in Ruin's own
//! window ([`ruin::render::RenderCore::set_page_parts`]). The big ones follow.

use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::time::{Duration, Instant};

use godot::classes::rendering_device::{BlendFactor, BlendOperation, RenderPrimitive};
use godot::classes::{
    Os, RdPipelineColorBlendState, RdPipelineColorBlendStateAttachment, RdPipelineDepthStencilState,
    RdPipelineMultisampleState, RdPipelineRasterizationState, RenderingDevice,
};
use godot::prelude::*;

use crate::background::Job;
use crate::baked::{self, Key};
use crate::shader::{FIRST, Kind, SHADERS, Shader};

/// How long the first page waits for its shaders before the CPU draws it. A driver that has seen them needs less, and
/// the CPU would take about as long for the page.
const PATIENCE: Duration = Duration::from_millis(150);

/// A shader and its pipeline, for targets of [`super::target_usage`].
#[derive(Clone, Copy)]
pub struct Program {
    pub shader: Rid,
    pub pipeline: Rid,
    /// The same for a 3D view's faded shapes, which blend with what's behind them. Invalid where nothing is ever drawn so.
    pub faded: Rid,
    /// Whether it reads the page's records (group 0).
    pub records: bool,
    /// Whether it reads the layer and mask textures (group 1).
    pub layers: bool,
    /// Whether it reads a picture's texture (group 2).
    pub pictures: bool,
}

/// The programs that are made, by [`Kind`].
pub type Made = [Option<Program>; SHADERS.len()];

/// Whether `made` has what draws most pages.
pub fn has_first(made: &Made) -> bool {
    made[..FIRST].iter().all(Option::is_some)
}

/// Whether `made` has them all.
pub fn has_all(made: &Made) -> bool {
    made.iter().all(Option::is_some)
}

/// How far a program is.
enum Step {
    /// The ones before it go first.
    Waiting,
    /// Its SPIR-V is being compiled into what Godot's driver takes.
    Compiling(Job),
    /// Godot is taking that in. `kept` says how many of the places it's kept in were tried, when it's from one.
    Loading {
        job: Job,
        kept: Option<usize>,
    },
    /// The graphics driver is compiling its pipeline.
    Linking {
        shader: Rid,
        jobs: Links,
    },
    Made(Program),
}

/// The jobs that make a shader's pipeline, and the one of its faded shapes.
pub(super) type Links = (Job, Option<Job>);

/// Starts making the pipelines of the shader at a place among its programs.
type Link = dyn Fn(&Gd<RenderingDevice>, usize, Rid) -> Links;

/// Programs that are made together, by their places in `shaders`.
pub(super) struct Programs<const N: usize> {
    rd: Gd<RenderingDevice>,
    shaders: &'static [Shader; N],
    /// How many of them, from the first, are made before the others.
    first: usize,
    /// Whether the others are made too.
    pub(super) rest: bool,
    link: Box<Link>,
    key: Option<Key>,
    started: Instant,
    steps: [Step; N],
    failed: Option<String>,
}

thread_local! {
    /// Never dropped with its thread, by which time Godot is gone: [`stop`] empties it. Pages are the main thread's.
    static PROGRAMS: ManuallyDrop<RefCell<Option<Programs<{ SHADERS.len() }>>>> = const { ManuallyDrop::new(RefCell::new(None)) };
}

/// Starts making the programs, for framebuffers of `format`, unless a page did.
pub fn start(rd: &Gd<RenderingDevice>, format: i64) {
    PROGRAMS.with(|programs| {
        programs.borrow_mut().get_or_insert_with(|| {
            let link = move |rd: &Gd<RenderingDevice>, i: usize, shader: Rid| {
                let triangles = Kind::Effects as usize == i || Kind::Scene as usize == i;
                (link(rd, format, (triangles, true), shader), None)
            };
            Programs::new(rd, &SHADERS, FIRST, link)
        });
    });
}

/// The programs made by now. An error when one can't be.
pub fn made() -> Result<Made, String> {
    with(|programs| {
        programs.go_on();
        while !has_first(&programs.made()) && programs.failed.is_none() && programs.started.elapsed() < PATIENCE {
            std::thread::sleep(Duration::from_millis(1));
            programs.go_on();
        }
        programs.result()
    })
}

/// All the programs, after waiting for them: for tests.
#[cfg_attr(not(feature = "selftest"), allow(dead_code))]
pub fn wait() -> Result<Made, String> {
    with(Programs::wait)
}

fn with(f: impl FnOnce(&mut Programs<{ SHADERS.len() }>) -> Result<Made, String>) -> Result<Made, String> {
    PROGRAMS.with(|programs| {
        programs
            .borrow_mut()
            .as_mut()
            .map_or_else(|| Err("Godot is quitting".into()), f)
    })
}

/// Lets go of them all, after waiting for the threads that are at work: call it once no page is left, before the
/// library is unloaded.
pub fn stop() {
    if let Some(programs) = PROGRAMS.with(|programs| programs.borrow_mut().take()) {
        programs.free();
    }
    super::views::programs::stop();
    super::world::stop();
    super::samples::stop();
}

/// The RID `job` returned: invalid when it failed.
fn rid(job: Job) -> Rid {
    job.wait().try_to().unwrap_or(Rid::Invalid)
}

impl<const N: usize> Programs<N> {
    pub(super) fn new(
        rd: &Gd<RenderingDevice>,
        shaders: &'static [Shader; N],
        first: usize,
        link: impl Fn(&Gd<RenderingDevice>, usize, Rid) -> Links + 'static,
    ) -> Programs<N> {
        Programs {
            rd: rd.clone(),
            shaders,
            first,
            rest: true,
            link: Box::new(link),
            key: Key::of_this_run(),
            started: Instant::now(),
            steps: std::array::from_fn(|_| Step::Waiting),
            failed: None,
        }
    }

    /// Frees them, after waiting for the threads that are at work.
    pub(super) fn free(mut self) {
        let mut rids = Vec::new();
        for step in self.steps {
            match step {
                Step::Waiting => {}
                Step::Compiling(job) => drop(job.wait()),
                Step::Loading { job, .. } => rids.push(rid(job)),
                Step::Linking { shader, jobs } => {
                    rids.push(rid(jobs.0));
                    rids.extend(jobs.1.map(rid));
                    rids.push(shader);
                }
                Step::Made(p) => rids.extend([p.pipeline, p.faded, p.shader]),
            }
        }
        for rid in rids.into_iter().filter(|rid| rid.is_valid()) {
            self.rd.free_rid(rid);
        }
    }

    /// All of them, after waiting for them: for tests.
    #[cfg_attr(not(feature = "selftest"), allow(dead_code))]
    pub(super) fn wait(&mut self) -> Result<[Option<Program>; N], String> {
        self.go_on();
        while !self.made().iter().all(Option::is_some) && self.failed.is_none() {
            std::thread::sleep(Duration::from_millis(1));
            self.go_on();
        }
        self.result()
    }

    fn made(&self) -> [Option<Program>; N] {
        std::array::from_fn(|i| match &self.steps[i] {
            Step::Made(p) => Some(*p),
            _ => None,
        })
    }

    pub(super) fn result(&self) -> Result<[Option<Program>; N], String> {
        self.failed.clone().map_or_else(|| Ok(self.made()), Err)
    }

    /// Takes each program as far as it goes without waiting.
    pub(super) fn go_on(&mut self) {
        for i in 0..N {
            // The first ones have the processor to themselves.
            if i >= self.first && !(self.rest && self.made()[..self.first].iter().all(Option::is_some)) {
                return;
            }
            while self.failed.is_none() {
                let ready = match &mut self.steps[i] {
                    Step::Waiting => true,
                    Step::Compiling(job) | Step::Loading { job, .. } => job.is_done(),
                    Step::Linking { jobs, .. } => jobs.0.is_done() && jobs.1.as_mut().is_none_or(Job::is_done),
                    Step::Made(_) => false,
                };
                if !ready {
                    break;
                }
                let step = std::mem::replace(&mut self.steps[i], Step::Waiting);
                match self.next(i, step) {
                    Ok(step) => self.steps[i] = step,
                    Err(e) => self.failed = Some(e),
                }
                if matches!(self.steps[i], Step::Made(_)) && Os::singleton().is_stdout_verbose() {
                    let took = self.started.elapsed().as_millis();
                    godot_print!("Ruin's {} shader is ready after {took} ms", self.shaders[i].name);
                }
            }
        }
    }

    /// What comes after `step`, which is done, for program `i`.
    fn next(&mut self, i: usize, step: Step) -> Result<Step, String> {
        let shader = &self.shaders[i];
        let refused = || format!("Godot didn't take Ruin's {} shader (its errors are above)", shader.name);
        Ok(match step {
            Step::Waiting => self.load(i, 0),
            Step::Compiling(job) => {
                let compiled = job.wait().try_to::<PackedByteArray>().unwrap_or_default();
                if compiled.is_empty() {
                    return Err(refused());
                }
                if let Some(key) = &self.key {
                    key.keep(shader, &compiled);
                }
                self.take(&compiled, None)
            }
            Step::Loading { job, kept } => match (rid(job), kept) {
                (rid, _) if rid.is_valid() => Step::Linking {
                    shader: rid,
                    jobs: (self.link)(&self.rd, i, rid),
                },
                // What was kept is no good: a file cut short, say.
                (_, Some(tried)) => self.load(i, tried),
                _ => return Err(refused()),
            },
            Step::Linking { shader: rid, jobs } => {
                let fades = jobs.1.is_some();
                let (pipeline, faded) = (self::rid(jobs.0), jobs.1.map_or(Rid::Invalid, self::rid));
                if !pipeline.is_valid() || (fades && !faded.is_valid()) {
                    for made in [pipeline, faded, rid].into_iter().filter(|r| r.is_valid()) {
                        self.rd.free_rid(made);
                    }
                    return Err(format!(
                        "the graphics driver didn't take Ruin's {} shader (its errors are above)",
                        shader.name
                    ));
                }
                Step::Made(Program {
                    shader: rid,
                    pipeline,
                    faded,
                    records: shader.binds(0),
                    layers: shader.binds(1),
                    pictures: shader.binds(2),
                })
            }
            made => made,
        })
    }

    /// Program `i`'s shader as it's kept, past the `tried` first places, or else compiled.
    fn load(&self, i: usize, tried: usize) -> Step {
        let shader = &self.shaders[i];
        let Some(key) = &self.key else {
            let args = [baked::spirv(shader).to_variant(), shader.name.to_variant()];
            return Step::Loading {
                job: Job::start(&self.rd, "shader_create_from_spirv", &args),
                kept: None,
            };
        };
        match key.find(shader, tried) {
            Some((compiled, tried)) => self.take(&compiled, Some(tried)),
            None => Step::Compiling(baked::compile(&self.rd, shader)),
        }
    }

    fn take(&self, compiled: &PackedByteArray, kept: Option<usize>) -> Step {
        Step::Loading {
            job: Job::start(&self.rd, "shader_create_from_bytecode", &[compiled.to_variant()]),
            kept,
        }
    }
}

/// Compiles `shader`'s pipeline for framebuffers of `format`: premultiplied alpha `over` what's there or in place of it, no
/// depth.
pub(super) fn link(rd: &Gd<RenderingDevice>, format: i64, (triangles, over): (bool, bool), shader: Rid) -> Job {
    let primitive = if triangles {
        RenderPrimitive::TRIANGLES
    } else {
        RenderPrimitive::TRIANGLE_STRIPS
    };
    let args = [
        shader.to_variant(),
        format.to_variant(),
        (RenderingDevice::INVALID_FORMAT_ID as i64).to_variant(),
        primitive.to_variant(),
        RdPipelineRasterizationState::new_gd().to_variant(),
        RdPipelineMultisampleState::new_gd().to_variant(),
        RdPipelineDepthStencilState::new_gd().to_variant(),
        blending(over).to_variant(),
    ];
    Job::start(rd, "render_pipeline_create", &args)
}

/// One color target, drawn over with premultiplied alpha, or replaced.
pub(super) fn blending(over: bool) -> Gd<RdPipelineColorBlendState> {
    let mut blend = RdPipelineColorBlendStateAttachment::new_gd();
    blend.set_enable_blend(over);
    blend.set_src_color_blend_factor(BlendFactor::ONE);
    blend.set_dst_color_blend_factor(BlendFactor::ONE_MINUS_SRC_ALPHA);
    blend.set_color_blend_op(BlendOperation::ADD);
    blend.set_src_alpha_blend_factor(BlendFactor::ONE);
    blend.set_dst_alpha_blend_factor(BlendFactor::ONE_MINUS_SRC_ALPHA);
    blend.set_alpha_blend_op(BlendOperation::ADD);
    let mut attachments = Array::new();
    attachments.push(&blend);
    let mut state = RdPipelineColorBlendState::new_gd();
    state.set_attachments(&attachments);
    state
}
