"""Ruin's C API, as ctypes. Written by generate.py from ruin.abi.json."""
from ctypes import *

class RuinDocument(Structure):
    pass

class RuinJobs(Structure):
    pass

class RuinFocusDomain(Structure):
    pass

class RuinString(Structure):
    pass

class RuinIm(Structure):
    pass

class RuinUi(Structure):
    pass

class RuinModel(Structure):
    pass

class RuinAnswer(Structure):
    pass

class RuinTranslationOutput(Structure):
    pass

class RuinFx(Structure):
    pass

class RuinLayoutItems(Structure):
    pass

class RuinCore(Structure):
    pass

class RuinFrame(Structure):
    pass

class RuinFrameRecorder(Structure):
    pass

class RuinStr(Structure):
    """A UTF-8 view: `len` bytes from `ptr`. As an input, it borrows the host's bytes for the call; `RUIN_NUL`
reads up to a NUL terminator. Returned views belong to Ruin and include a NUL byte after `len` bytes.
Callback input views can be length-delimited without a terminator, as documented by that callback.
Each returning function says how long they stay valid. An empty view may have a null `ptr`. """
    _fields_ = [
        ("ptr", c_void_p),
        ("len", c_size_t),
    ]

class RuinInstance(Structure):
    """What every instance has, in `RUIN_BUFFER_INSTANCES`: 32 bytes. Its color is in `RUIN_BUFFER_COLORS`, at
the same index; the rest of it, unless it's a bare glyph, is cold record `more`. """
    _fields_ = [
        ("rect", c_float * 4),
        ("kind", c_uint32),
        ("clip", c_uint32),
        ("transform", c_uint32),
        ("more", c_uint32),
    ]

class RuinCold(Structure):
    """The rest of an instance that isn't a bare glyph, in `RUIN_BUFFER_COLDS`: 64 bytes. What each field means
depends on the instance's kind. """
    _fields_ = [
        ("radii", c_float * 4),
        ("aux0", c_float * 4),
        ("aux1", c_uint32 * 4),
        ("param", c_float),
        ("stops", c_uint32),
        ("tracks", c_uint32),
        ("flags", c_uint32),
    ]

class RuinTrack(Structure):
    """A running transition or keyframe animation, in `RUIN_BUFFER_COLDS` from record `RuinGlobals::tracks`
on: 128 bytes, two cold records. Track `k` starts at byte `tracks * RUIN_COLD_STRIDE + k * RUIN_TRACK_STRIDE`.
Record 0 holds the time in `head[2]` (f32 bits, seconds from the core's base); `ruin_core_set_time` writes only that. """
    _fields_ = [
        ("head", c_uint32 * 4),
        ("ease", c_float * 4),
        ("from", c_uint32 * 4),
        ("to", c_uint32 * 4),
        ("extra_from", c_uint32 * 4),
        ("extra_to", c_uint32 * 4),
        ("reserved", c_uint32 * 8),
    ]

class RuinClip(Structure):
    """A clip or a fade, in `RUIN_BUFFER_CLIPS`: 64 bytes. Record 0 clips nothing and fades nothing; its bounds are
the whole page. """
    _fields_ = [
        ("rect", c_float * 4),
        ("radii", c_float * 4),
        ("bounds", c_float * 4),
        ("parent", c_uint32),
        ("xform", c_uint32),
        ("alpha", c_uint32),
        ("flags", c_uint32),
    ]

class RuinXform(Structure):
    """A 2D transform, in `RUIN_BUFFER_XFORMS`: 64 bytes. Record 0 is the identity. A point (x, y) goes to
(`m[0] x + m[2] y + t[0]`, `m[1] x + m[3] y + t[1]`); `im` and `it` undo it. """
    _fields_ = [
        ("m", c_float * 4),
        ("t", c_float * 4),
        ("im", c_float * 4),
        ("it", c_float * 4),
    ]

class RuinStop(Structure):
    """A gradient stop, in `RUIN_BUFFER_STOPS`: 8 bytes. Colors interpolate in premultiplied sRGB. """
    _fields_ = [
        ("offset", c_float),
        ("color", c_uint32),
    ]

class RuinGlobals(Structure):
    """A pass's uniforms, in `RUIN_BUFFER_GLOBALS` at `pass * RUIN_GLOBALS_STRIDE`: 32 bytes. """
    _fields_ = [
        ("size", c_float * 2),
        ("origin", c_float * 2),
        ("tracks", c_uint32),
        ("pad", c_uint32 * 3),
    ]

class RuinFxInstance(Structure):
    """An effect's shape, in `RUIN_BUFFER_EFFECTS`: 80 bytes, drawn by the effect shader from a signed distance. """
    _fields_ = [
        ("u", c_uint32 * 4),
        ("ab", c_float * 4),
        ("pn", c_float * 4),
        ("rg", c_float * 4),
        ("dash", c_float * 4),
    ]

class RuinFxGlobals(Structure):
    """An effect draw's uniforms, in `RUIN_BUFFER_EFFECT_GLOBALS`: 32 bytes. A shape's point `q` is drawn at
`q * scale + offset` in a target of `size`. """
    _fields_ = [
        ("size", c_float * 2),
        ("offset", c_float * 2),
        ("scale", c_float),
        ("pad", c_float * 3),
    ]

class RuinPassItem(Structure):
    """One thing a pass draws, in order. """
    _fields_ = [
        ("kind", c_uint32),
        ("pass", c_uint32),
        ("mask_pass", c_uint32),
        ("index", c_uint32),
        ("first", c_uint32),
        ("end", c_uint32),
        ("texture", c_uint64),
    ]

class RuinTrim(Structure):
    """What shows of an instance that opaque ones drawn after it in its pass hide in part
(`RUIN_ITEM_TRIMMED`): a rectangle of its pass' target, in texels. """
    _fields_ = [
        ("instance", c_uint32),
        ("origin", c_uint32 * 2),
        ("size", c_uint32 * 2),
    ]

class RuinRun(Structure):
    """A run of instances and the fragment function to draw it with (`ruin_core_runs`). """
    _fields_ = [
        ("first", c_uint32),
        ("end", c_uint32),
        ("shading", c_uint32),
    ]

class RuinImageSource(Structure):
    """One external image's opaque texture key, indexed by its global paint instance.
Other image instances sample the image atlas. The host resolves these keys to
its own texture descriptors; Ruin never treats a key as a descriptor index. """
    _fields_ = [
        ("texture", c_uint64),
        ("instance", c_uint32),
        ("reserved", c_uint32),
    ]

class RuinTextureSource(Structure):
    """A primary texture for an image or unmasked composite, indexed by global paint instance.
Resolve `texture` as a host key when `pass` is RUIN_NO_PASS; otherwise resolve the
composited pass's target (including late backdrop passes). Masks keep per-draw bindings. """
    _fields_ = [
        ("texture", c_uint64),
        ("instance", c_uint32),
        ("pass", c_uint32),
    ]

class RuinResponse(Structure):
    """What an input did. """
    _fields_ = [
        ("taken", c_bool),
        ("outcome", c_uint32),
        ("node", c_uint64),
        ("unscrolled_x", c_float),
        ("unscrolled_y", c_float),
    ]

class RuinRect(Structure):
    """A rectangle in target pixels. """
    _fields_ = [
        ("x", c_float),
        ("y", c_float),
        ("width", c_float),
        ("height", c_float),
    ]

class RuinImage(Structure):
    """An image Ruin made: `width` by `height` pixels of straight-alpha RGBA8, rows top to bottom, `len` bytes. Free
it with `ruin_image_free`. """
    _fields_ = [
        ("width", c_uint32),
        ("height", c_uint32),
        ("pixels", POINTER(c_uint8)),
        ("len", c_size_t),
    ]

class RuinPointerEvent(Structure):
    """A pointer event of any kind, for `ruin_document_pointer_event`. """
    _fields_ = [
        ("phase", c_uint32),
        ("kind", c_uint32),
        ("button", c_uint32),
        ("id", c_uint64),
        ("x", c_float),
        ("y", c_float),
        ("pressure", c_float),
        ("time", c_double),
    ]

class RuinDragItem(Structure):
    """One thing a drag carries, its strings each as a pointer and a length in bytes. Given to Ruin, a string
needn't end with a NUL byte (or its length is `RUIN_NUL` when it does), and one
that's absent is null with length 0. From Ruin, each ends with a NUL byte that isn't counted. """
    _fields_ = [
        ("kind", c_uint32),
        ("mime", c_void_p),
        ("mime_len", c_size_t),
        ("name", c_void_p),
        ("name_len", c_size_t),
        ("path", c_void_p),
        ("path_len", c_size_t),
        ("value", c_void_p),
        ("value_len", c_size_t),
    ]

class RuinUpdateTimings(Structure):
    """How long the last `ruin_document_update` spent in each stage, in
nanoseconds, when `ruin_document_set_update_timing` turned timing on, and zero when it's off. Every stage
runs on the thread that calls the update; what comes after (recording the frame, a renderer's upload and draw)
the host times itself. On `wasm32-unknown-unknown`, which has no clock, every time stays zero. """
    _fields_ = [
        ("style", c_uint64),
        ("animate", c_uint64),
        ("layout", c_uint64),
        ("paint", c_uint64),
        ("other", c_uint64),
        ("total", c_uint64),
    ]

class RuinMediaPreferences(Structure):
    """Host preferences shared by `@media` and style/link media attributes. """
    _fields_ = [
        ("color_scheme", c_uint32),
        ("reduced_motion", c_bool),
        ("contrast", c_uint32),
        ("forced_colors", c_bool),
    ]

class RuinMediaInput(Structure):
    """Media-query capabilities. Defaults to no pointing devices. Aggregate values describe all available
pointing devices, including the primary; both any_coarse and any_fine may be true. """
    _fields_ = [
        ("pointer", c_uint32),
        ("hover", c_bool),
        ("any_coarse", c_bool),
        ("any_fine", c_bool),
        ("any_hover", c_bool),
    ]

class RuinMediaScreen(Structure):
    """The screen media queries describe. """
    _fields_ = [
        ("display_mode", c_uint32),
        ("width", c_float),
        ("height", c_float),
    ]

class RuinEdgeInsets(Structure):
    """Insets from each edge, in CSS pixels. """
    _fields_ = [
        ("top", c_float),
        ("right", c_float),
        ("bottom", c_float),
        ("left", c_float),
    ]

class RuinEnvVariables(Structure):
    """The variables `env()` reads, in CSS pixels. All zero by default, but the text scale. """
    _fields_ = [
        ("safe_area_inset", RuinEdgeInsets),
        ("safe_area_max_inset", RuinEdgeInsets),
        ("has_titlebar_area", c_bool),
        ("titlebar_area", RuinRect),
        ("keyboard", RuinRect),
        ("text_scale", c_float),
    ]

RuinJobTask = CFUNCTYPE(c_uint32, c_void_p, c_size_t)
RuinJobsRun = CFUNCTYPE(c_uint32, c_void_p, c_size_t, RuinJobTask, c_void_p)
RuinJobsRelease = CFUNCTYPE(None, c_void_p)
class RuinAttr(Structure):
    """An attribute for `ruin_document_create_element`: its name and value, each as many bytes as its length says
(or up to its first NUL byte, for `RUIN_NUL`). """
    _fields_ = [
        ("name", c_void_p),
        ("name_len", c_size_t),
        ("value", c_void_p),
        ("value_len", c_size_t),
    ]

class RuinClass(Structure):
    """A copyable class token belonging to one document. All zeroes means no class. Do not edit its fields.
It remains valid until that document is freed; it does not keep the document alive. It cannot be used
with a different document, even if that document contains the same class name. """
    _fields_ = [
        ("document", c_uint64),
        ("value", c_uint64),
    ]

class RuinEvent(Structure):
    """Something one user's input did to an element. """
    _fields_ = [
        ("node", c_uint64),
        ("kind", c_uint32),
        ("user", c_uint32),
        ("x", c_float),
        ("y", c_float),
        ("dropped", c_uint32),
        ("key", c_uint32),
        ("shift", c_uint32),
        ("keyboard", c_uint32),
        ("text", c_void_p),
        ("text_len", c_size_t),
        ("time", c_double),
        ("dx", c_float),
        ("dy", c_float),
        ("scene_node", c_uint64),
        ("scene_event", c_uint32),
        ("name", c_void_p),
        ("name_len", c_size_t),
    ]

class RuinTransitionEvent(Structure):
    """A retained transition notification from the last live update; enable the document event log to read it. """
    _fields_ = [
        ("node", c_uint64),
        ("kind", c_uint32),
        ("elapsed", c_float),
        ("property", c_void_p),
        ("property_len", c_size_t),
        ("pseudo", c_uint32),
    ]

class RuinAnimationEvent(Structure):
    """Where a keyframe animation got to, as CSS's `animationstart`, `animationiteration`, `animationend` and
`animationcancel`. """
    _fields_ = [
        ("node", c_uint64),
        ("kind", c_uint32),
        ("elapsed", c_float),
        ("name", c_void_p),
        ("name_len", c_size_t),
        ("pseudo", c_uint32),
    ]

class RuinCue(Structure):
    """One cue, from `ruin_document_take_cue`. """
    _fields_ = [
        ("node", c_uint64),
        ("user", c_uint32),
        ("kind", c_uint32),
        ("toward", c_uint32),
        ("reserved", c_uint32),
    ]

class RuinInputHints(Structure):
    """What keyboard a text field wants. """
    _fields_ = [
        ("mode", c_uint32),
        ("enter", c_uint32),
        ("capitalize", c_uint32),
        ("autocorrect", c_bool),
        ("multiline", c_bool),
        ("secret", c_bool),
    ]

class RuinTextInput(Structure):
    """The field the user types into on the host's keyboard: see `ruin_document_text_input`. """
    _fields_ = [
        ("field", c_uint64),
        ("rect", RuinRect),
        ("caret", RuinRect),
        ("hints", RuinInputHints),
    ]

RuinBuild = CFUNCTYPE(None, POINTER(RuinUi), c_void_p)
class RuinUiResponse(Structure):
    """What a widget did with input since the previous frame. A zero node means the call failed. """
    _fields_ = [
        ("node", c_uint64),
        ("clicked", c_bool),
        ("changed", c_bool),
        ("hovered", c_bool),
        ("held", c_bool),
        ("submitted", c_bool),
    ]

class RuinPropsView(Structure):
    """How a property grid is shown, for the host to keep and save. All zeroes shows every row, with the theme's divider. """
    _fields_ = [
        ("split", c_float),
        ("modified_only", c_bool),
        ("filter", POINTER(RuinString)),
    ]

class RuinProp(Structure):
    """A property grid's row: its name, and what else it shows. Zero the rest for a plain row. """
    _fields_ = [
        ("name", RuinStr),
        ("tip", RuinStr),
        ("when", POINTER(c_bool)),
        ("has_default", c_bool),
        ("modified", c_bool),
        ("disabled", c_bool),
        ("mixed", c_bool),
    ]

class RuinSpinSpec(Structure):
    """A positive finite increment, inclusive bounds (infinity for unbounded), and zero to nine decimals. """
    _fields_ = [
        ("step", c_double),
        ("min", c_double),
        ("max", c_double),
        ("decimals", c_uint32),
    ]

class RuinDragSpec(Structure):
    """Numeric field sensitivity, bounds (infinity means unbounded), and decimal places (0 to 9). """
    _fields_ = [
        ("speed", c_double),
        ("min", c_double),
        ("max", c_double),
        ("decimals", c_uint32),
    ]

class RuinColumn(Structure):
    """A table column. Its width is in CSS pixels and changes when its divider is dragged. """
    _fields_ = [
        ("name", RuinStr),
        ("width", c_float),
        ("sortable", c_bool),
    ]

class RuinSort(Structure):
    """Sorting requested by a table header. The host orders its rows; the table only updates this request. """
    _fields_ = [
        ("column", c_size_t),
        ("descending", c_bool),
    ]

RuinCellBuild = CFUNCTYPE(None, POINTER(RuinUi), c_size_t, c_size_t, c_void_p)
class RuinLogLine(Structure):
    """One borrowed log line. Text and level are read and validated when the line is visible. """
    _fields_ = [
        ("level", c_uint32),
        ("text", RuinStr),
    ]

RuinDockPanel = CFUNCTYPE(None, POINTER(RuinUi), RuinStr, c_void_p)
RuinDockTabMenu = CFUNCTYPE(None, POINTER(RuinUi), RuinStr, c_void_p)
RuinDockMayClose = CFUNCTYPE(c_bool, RuinStr, c_void_p)
class RuinDockPanelOptions(Structure):
    """What the user may do to one panel: RUIN_DOCK_* `flags`, and the `groups` of stacks it may go in, their names
separated by `|` (empty for any stack). A layout's text puts a stack in a group with `#` and the group's name
before its brackets (`#tools[Hierarchy]`). """
    _fields_ = [
        ("name", RuinStr),
        ("flags", c_uint32),
        ("groups", RuinStr),
    ]

class RuinDockOptions(Structure):
    """What the host lets the user do to a dock. `defaults` holds for every panel not among the `panel_count`
`panels` (its name is not read); RUIN_DOCK_DEFAULT keeps a dock as ruin_ui_dock draws it. `locked` freezes
the arrangement: tabs don't drag, float, close or hide, though they still show their panels and splitters
still size. `no_tab_menu` turns tabs' right-click menus off; `hidden_actions` leaves RUIN_DOCK_ACTION_* items
out of them. `tab_menu` adds the host's items to a tab's menu and `may_close` has a say in what closes; either
may be null, and both get the `data` the panels do. """
    _fields_ = [
        ("defaults", RuinDockPanelOptions),
        ("panels", POINTER(RuinDockPanelOptions)),
        ("panel_count", c_size_t),
        ("locked", c_bool),
        ("no_tab_menu", c_bool),
        ("hidden_actions", c_uint32),
        ("tab_menu", RuinDockTabMenu),
        ("may_close", RuinDockMayClose),
    ]

class RuinSite(Structure):
    """A place in the app's code: `file` and `function` are NUL-terminated (`function` may be null), `line` is
one-based, and `column` is one-based or 0 when unknown. Ruin copies the strings. """
    _fields_ = [
        ("file", c_void_p),
        ("line", c_uint32),
        ("column", c_uint32),
        ("function", c_void_p),
    ]

class RuinModelValue(Structure):
    """Boolean, number or string, selected by `kind`. Only the selected field is read. Input strings are copied;
returned strings last until the next call on the model. All numbers use f64, as markup expressions do. """
    _fields_ = [
        ("kind", c_uint32),
        ("boolean", c_bool),
        ("number", c_double),
        ("text", RuinStr),
    ]

class RuinCall(Structure):
    """A call of a function or a handler: its name, and the values of its `arg_count` arguments, as many as it was named
with. The strings end with a NUL byte. """
    _fields_ = [
        ("name", RuinStr),
        ("args", POINTER(RuinModelValue)),
        ("arg_count", c_size_t),
    ]

RuinFunction = CFUNCTYPE(None, POINTER(RuinCall), POINTER(RuinAnswer), c_void_p)
class RuinTranslationArg(Structure):
    """ """
    _fields_ = [
        ("name", RuinStr),
        ("value", RuinModelValue),
    ]

class RuinTranslation(Structure):
    """Borrowed request. A null attribute pointer means the message value; otherwise format that attribute.
`args` has `arg_count` entries with unique names, in markup order; none of its views may be retained. """
    _fields_ = [
        ("key", RuinStr),
        ("attribute", RuinStr),
        ("args", POINTER(RuinTranslationArg)),
        ("arg_count", c_size_t),
    ]

RuinTranslate = CFUNCTYPE(c_bool, POINTER(RuinTranslation), POINTER(RuinTranslationOutput), c_void_p)
class RuinFxPoint(Structure):
    """A point in page CSS pixels. """
    _fields_ = [
        ("x", c_float),
        ("y", c_float),
    ]

class RuinFxPaint(Structure):
    """Color and coverage for a fill, or a stroke's paint. Colors are straight-alpha RGBA8, red in the low byte.
Zero initialization gives transparent paint; set color and leave gradient false for a solid color. """
    _fields_ = [
        ("color", c_uint32),
        ("end_color", c_uint32),
        ("glow_radius", c_float),
        ("glow_strength", c_float),
        ("feather", c_float),
        ("gradient", c_bool),
        ("additive", c_bool),
    ]

class RuinFxStroke(Structure):
    """Stroke settings. Zero dash lengths disable dashes. Rings, arcs and rectangle outlines ignore dashes
and gradients, as the Rust shape API does. Width, glow and feather are nonnegative CSS pixels. """
    _fields_ = [
        ("paint", RuinFxPaint),
        ("width", c_float),
        ("cap", c_uint32),
        ("dash_on", c_float),
        ("dash_off", c_float),
        ("dash_phase", c_float),
    ]

class RuinEffectValue(Structure):
    """One resolved input, in registration order. Only the member selected by the parameter kind is used. """
    _fields_ = [
        ("number", c_float),
        ("color", c_uint32),
    ]

class RuinEffectParam(Structure):
    """A typed CSS input. Effect "orbit" with parameter "speed" reads --orbit-speed, including transitions.
Names and defaults are copied on registration; names must be distinct ASCII identifiers. """
    _fields_ = [
        ("name", RuinStr),
        ("kind", c_uint32),
        ("default_value", RuinEffectValue),
    ]

class RuinEffectFrame(Structure):
    """Borrowed paint inputs. Rect and radii are in page CSS pixels; draw using the rect's origin. """
    _fields_ = [
        ("rect", RuinRect),
        ("radii", c_float * 4),
        ("time", c_double),
        ("seed", c_uint32),
        ("inputs", POINTER(RuinEffectValue)),
        ("input_count", c_size_t),
    ]

RuinEffectReach = CFUNCTYPE(c_float, POINTER(RuinEffectValue), c_size_t, c_void_p)
RuinEffectPaint = CFUNCTYPE(c_uint32, POINTER(RuinFx), POINTER(RuinEffectFrame), c_void_p)
RuinEffectRelease = CFUNCTYPE(None, c_void_p)
class RuinExtent(Structure):
    """A size, in CSS pixels. """
    _fields_ = [
        ("width", c_float),
        ("height", c_float),
    ]

class RuinLayoutRoom(Structure):
    """What a custom layout's box has to lay its items out in, in CSS pixels. `width` and `height` are its content
box's size where that's known, and NaN where the layout's answer sets it. The available space is what the
box's container offers, less its padding and border: `available_width` counts only when its kind is
RUIN_LAYOUT_DEFINITE. """
    _fields_ = [
        ("width", c_float),
        ("height", c_float),
        ("available_width", c_float),
        ("available_height", c_float),
        ("available_width_kind", c_uint32),
        ("available_height_kind", c_uint32),
    ]

RuinLayoutCallback = CFUNCTYPE(c_uint32, POINTER(RuinLayoutItems), POINTER(RuinLayoutRoom), POINTER(RuinExtent), c_void_p)
RuinLayoutRelease = CFUNCTYPE(None, c_void_p)
class RuinVec3(Structure):
    """A point or direction in a 3D view's scene. """
    _fields_ = [
        ("x", c_float),
        ("y", c_float),
        ("z", c_float),
    ]

class RuinLength3d(Structure):
    """A length and what it's measured in (`RUIN_LENGTH3D_*`). """
    _fields_ = [
        ("value", c_float),
        ("unit", c_uint32),
    ]

class RuinCamera(Structure):
    """A perspective camera at `eye` looking at `target`, with `up` toward the top of the view, `fov_deg` degrees of
the scene from the view's top edge to its bottom, and nothing nearer than `near` scene units drawn. """
    _fields_ = [
        ("eye", RuinVec3),
        ("target", RuinVec3),
        ("up", RuinVec3),
        ("fov_deg", c_float),
        ("near", c_float),
    ]

class RuinFit3d(Structure):
    """What a 3D view's camera keeps in view (`RUIN_FIT3D_*`, each reading its own fields), with `margin` clear at each
edge of the view ({0.05, `RUIN_LENGTH3D_VIEW`} is a twentieth of its height). `steady` keeps the camera the same
distance off whichever way it's turned, for a view that turns. `zoom` comes that many times as near as fits; 0
is 1. """
    _fields_ = [
        ("kind", c_uint32),
        ("center", RuinVec3),
        ("radius", c_float),
        ("size", RuinVec3),
        ("node", c_uint64),
        ("margin", RuinLength3d),
        ("steady", c_bool),
        ("zoom", c_float),
    ]

class RuinStyle3d(Structure):
    """How shapes are drawn: a fill for those with an inside (discs, sectors, closed polylines) and a stroke, each
used only where `fill_on` or `stroke_on` says, and the id a click on the shape picks (0 for none). Colors are
straight-alpha RGBA8 with red in the low byte. A dash `on` of 0 is a solid line. `cap`: 0 butt, 1 round,
2 square; `join`: 0 miter, 1 round, 2 bevel. """
    _fields_ = [
        ("fill_on", c_bool),
        ("fill", c_uint32),
        ("stroke_on", c_bool),
        ("stroke", c_uint32),
        ("width", RuinLength3d),
        ("dash_on", RuinLength3d),
        ("dash_off", RuinLength3d),
        ("cap", c_uint32),
        ("join", c_uint32),
        ("pick", c_uint64),
    ]

class RuinRound3d(Structure):
    """A ring, arc, disc or sector (`RUIN_ROUND3D_*`) round `center`, lying as `orient` says (`RUIN_ORIENT3D_*`).
Angles are in degrees, counterclockwise round the plane's normal from +x (seen from above, on the ground);
rings and discs ignore them. """
    _fields_ = [
        ("kind", c_uint32),
        ("center", RuinVec3),
        ("radius", RuinLength3d),
        ("from_deg", c_float),
        ("sweep_deg", c_float),
        ("orient", c_uint32),
        ("normal", RuinVec3),
    ]

class RuinShape3d(Structure):
    """A scene node's shape (`RUIN_SHAPE3D_*`): each kind reads the fields its constant names and ignores the
rest. Round shapes lie as `orient` says (`RUIN_ORIENT3D_*`, with `normal`); arcs and sectors start at
`from_deg` degrees and sweep `sweep_deg`. `points` holds `count` points; `text` `text_len` bytes of UTF-8
(`RUIN_NUL` up to its NUL). Zeroed, it's a group. """
    _fields_ = [
        ("kind", c_uint32),
        ("a", RuinVec3),
        ("b", RuinVec3),
        ("c", RuinVec3),
        ("size", RuinLength3d),
        ("from_deg", c_float),
        ("sweep_deg", c_float),
        ("orient", c_uint32),
        ("normal", RuinVec3),
        ("across", RuinVec3),
        ("up", RuinVec3),
        ("taper", c_float),
        ("cells_u", c_uint16),
        ("cells_v", c_uint16),
        ("points", POINTER(RuinVec3)),
        ("count", c_size_t),
        ("text", c_void_p),
        ("text_len", c_size_t),
    ]

class RuinTransform3d(Structure):
    """Where a node is in its parent's space: scaled by `scale`, turned by the unit quaternion `rotate` (x, y, z,
then w; all zero is no turn), then moved by `translate`. """
    _fields_ = [
        ("translate", RuinVec3),
        ("rotate", c_float * 4),
        ("scale", RuinVec3),
    ]

class RuinSize(Structure):
    """A size in pixels. """
    _fields_ = [
        ("width", c_uint32),
        ("height", c_uint32),
    ]

class RuinBufferWrite(Structure):
    """Bytes to copy into one of the backend's buffers. """
    _fields_ = [
        ("buffer", c_uint32),
        ("offset", c_uint64),
        ("data", POINTER(c_uint8)),
        ("len", c_size_t),
    ]

class RuinAtlasWrite(Structure):
    """Texels to copy into an atlas texture: `width` by `height` of them at (`x`, `y`) in layer `layer` of its array (0 for
the image atlas, which isn't one), rows tightly packed, `len` bytes in all. A mask for the atlas has one byte a texel; an image level for the image atlas four (premultiplied
RGBA8, sRGB-encoded). """
    _fields_ = [
        ("x", c_uint32),
        ("y", c_uint32),
        ("width", c_uint32),
        ("height", c_uint32),
        ("layer", c_uint32),
        ("pixels", POINTER(c_uint8)),
        ("len", c_size_t),
    ]

class RuinPass(Structure):
    """One drawing pass: the root target's (pass 0), or a layer's, a mask's, what a mask masks, or a rounded canvas'. """
    _fields_ = [
        ("bounds", c_int32 * 4),
        ("offset", c_uint32 * 2),
        ("size", c_uint32 * 2),
        ("frame_origin", c_float * 2),
        ("frame_size", c_uint32 * 2),
        ("target", c_uint32),
        ("composited", c_uint32),
        ("item_count", c_uint32),
        ("globals_offset", c_uint32),
    ]

class RuinHostPlace(Structure):
    """Where the host draws a canvas, for `RUIN_ITEM_HOST`. """
    _fields_ = [
        ("node", c_uint64),
        ("visible", c_uint32),
        ("target_size", c_uint32 * 2),
        ("origin", c_float * 2),
        ("rect", c_float * 4),
        ("radii", c_float * 4),
        ("scissor", c_uint32 * 4),
        ("target", c_uint32),
    ]

class RuinEffectPlace(Structure):
    """Where an effect draws, for `RUIN_ITEM_EFFECT`. """
    _fields_ = [
        ("visible", c_uint32),
        ("first", c_uint32),
        ("end", c_uint32),
        ("globals_offset", c_uint32),
        ("scissor", c_uint32 * 4),
    ]

class RuinBackdropCopy(Structure):
    """What a `RUIN_ITEM_BACKDROP` item copies, and the passes it draws then. """
    _fields_ = [
        ("src", c_uint32 * 4),
        ("pass", c_uint32),
        ("dst", c_uint32 * 2),
        ("covers", c_uint32),
        ("first_pass", c_uint32),
        ("end_pass", c_uint32),
    ]

class RuinColor(Structure):
    """A color, premultiplied, each channel from 0 to 1. """
    _fields_ = [
        ("r", c_float),
        ("g", c_float),
        ("b", c_float),
        ("a", c_float),
    ]

class RuinView(Structure):
    """The root target's size and the page pixel at its top-left corner. """
    _fields_ = [
        ("width", c_uint32),
        ("height", c_uint32),
        ("x", c_float),
        ("y", c_float),
    ]

class RuinAtlasStats(Structure):
    """How the atlas is doing (see `ruin_core_set_atlas_budget`). """
    _fields_ = [
        ("size", c_uint32),
        ("limit", c_uint32),
        ("layers", c_uint32),
        ("max_layers", c_uint32),
        ("pages", c_uint32),
        ("used_pages", c_uint32),
        ("masks", c_uint64),
        ("evicted_pages", c_uint64),
        ("clears", c_uint64),
    ]

class RuinFrameInfo(Structure):
    """The packet's identity, target and change type. Zero sequence means an empty, unrecorded handle. """
    _fields_ = [
        ("stream", c_uint64),
        ("sequence", c_uint64),
        ("document", c_uint64),
        ("update", c_uint64),
        ("width", c_uint32),
        ("height", c_uint32),
        ("scale", c_float),
        ("damage", c_uint32),
    ]

RUIN_ABI_VERSION = 22
RUIN_OK = 0
RUIN_ERROR_NULL = 1
RUIN_ERROR_UTF8 = 2
RUIN_ERROR_IO = 3
RUIN_ERROR_RANGE = 4
RUIN_ERROR_PANIC = 5
RUIN_ERROR_STATE = 6
RUIN_ERROR_FORMAT = 7
RUIN_NUL = c_size_t(-1).value
RUIN_BUFFER_INSTANCES = 0
RUIN_BUFFER_COLORS = 1
RUIN_BUFFER_COLDS = 2
RUIN_BUFFER_CLIPS = 3
RUIN_BUFFER_STOPS = 4
RUIN_BUFFER_XFORMS = 5
RUIN_BUFFER_GLOBALS = 6
RUIN_BUFFER_EFFECTS = 7
RUIN_BUFFER_EFFECT_GLOBALS = 8
RUIN_BUFFER_COUNT = 9
RUIN_INSTANCE_STRIDE = 32
RUIN_COLOR_STRIDE = 4
RUIN_COLD_STRIDE = 64
RUIN_TRACK_STRIDE = 128
RUIN_CLIP_STRIDE = 64
RUIN_STOP_STRIDE = 8
RUIN_XFORM_STRIDE = 64
RUIN_GLOBALS_SIZE = 32
RUIN_GLOBALS_STRIDE = 256
RUIN_FX_INSTANCE_STRIDE = 80
RUIN_FX_GLOBALS_SIZE = 32
RUIN_VERTICES_PER_INSTANCE = 4
RUIN_RING_VERTICES = 10
RUIN_RING_FIRST_VERTEX = 4
RUIN_FX_VERTICES_PER_INSTANCE = 6
RUIN_ATLAS_BUDGET = 67108864
RUIN_IMAGE_ATLAS_BUDGET = 67108864
RUIN_LAYER_BUDGET = 33554432
RUIN_ATLAS_PAGE = 256
RUIN_ATLAS_LAYER_ROWS = 4096
RUIN_GROUP_PAINT = 0
RUIN_GROUP_LAYER = 1
RUIN_BINDING_GLOBALS = 0
RUIN_BINDING_CLIPS = 1
RUIN_BINDING_STOPS = 2
RUIN_BINDING_ATLAS = 3
RUIN_BINDING_XFORMS = 4
RUIN_BINDING_COLDS = 5
RUIN_BINDING_IMAGES = 6
RUIN_BINDING_LAYER = 0
RUIN_BINDING_MASK_LAYER = 1
RUIN_FX_BINDING_GLOBALS = 0
RUIN_LOCATION_RECT = 0
RUIN_LOCATION_HEAD = 1
RUIN_LOCATION_COLOR = 2
RUIN_KIND_FILL = 0
RUIN_KIND_LINEAR = 1
RUIN_KIND_RADIAL = 2
RUIN_KIND_BORDER = 3
RUIN_KIND_SHADOW = 4
RUIN_KIND_INSET = 5
RUIN_KIND_GLYPH = 6
RUIN_KIND_LAYER = 7
RUIN_KIND_HOST = 8
RUIN_KIND_MASKED = 9
RUIN_KIND_CONIC = 10
RUIN_KIND_IMAGE = 11
RUIN_KIND_BLUR = 12
RUIN_KIND_FIELD = 13
RUIN_KIND_PATH = 14
RUIN_KIND_BARE_GLYPH = 16
RUIN_KIND_MASK = 65535
RUIN_KIND_TRACK_SHIFT = 16
RUIN_BORDER_DASHED = 1
RUIN_BORDER_ONE_COLOR = 16
RUIN_BORDER_DOTTED = 32
RUIN_GRADIENT_REPEATING = 1
RUIN_GRADIENT_TILED = 2
RUIN_GRADIENT_TILE_X = 4
RUIN_GRADIENT_TILE_Y = 8
RUIN_GRADIENT_TILE_GAPS = 16
RUIN_FILL_JOIN_TOP = 32
RUIN_GRADIENT_RAMP = 512
RUIN_BLUR_DOWN = 1
RUIN_BLUR_SHRINK = 2
RUIN_BLUR_GROW = 4
RUIN_BLUR_GATED = 8
RUIN_BLUR_FLOOR = 16
RUIN_BLUR_CEIL = 32
RUIN_BLUR_LEVEL_SHIFT = 8
RUIN_LAYER_MATRIX = 1
RUIN_LAYER_TINT = 2
RUIN_LAYER_GROW = 8
RUIN_LAYER_TRITONE = 16
RUIN_MASKED_LUMINANCE = 1
RUIN_MASKED_INVERTED = 2
RUIN_CLIP_FADES = 1
RUIN_IMAGE_NEAREST = 1
RUIN_IMAGE_REPEAT_X = 2
RUIN_IMAGE_REPEAT_Y = 4
RUIN_IMAGE_JOIN_TOP = 8
RUIN_IMAGE_CUT = 128
RUIN_IMAGE_PIXELATED = 512
RUIN_IMAGE_GLYPH = 1024
RUIN_IMAGE_GAPS = 256
RUIN_SHADOW_SEAM_UNDERLAY = 1
RUIN_TRACK_ANIMATION = 65536
RUIN_TRACK_RADIUS = 131072
RUIN_TRACK_BINDING = 262144
RUIN_TRACK_SHADOW = 524288
RUIN_TRACK_DISCRETE = 1048576
RUIN_TRACK_FILTER = 2097152
RUIN_TRACK_FILTER_TINT = 4194304
RUIN_TRACK_BORDER_COLOR = 8388608
RUIN_TRACK_BORDER_SIDE_SHIFT = 24
RUIN_ITEM_INSTANCES = 0
RUIN_ITEM_LAYER = 1
RUIN_ITEM_MASKED = 2
RUIN_ITEM_HOST = 3
RUIN_ITEM_EFFECT = 4
RUIN_ITEM_BACKDROP = 5
RUIN_ITEM_IMAGE = 6
RUIN_ITEM_TRIMMED = 7
RUIN_NO_PASS = 4294967295
RUIN_SHADING_PLAIN = 0
RUIN_SHADING_SHAPED = 1
RUIN_SHADING_PAGE = 2
RUIN_SHADING_PATH = 3
RUIN_SHADING_FILTER = 4
RUIN_SHADING_CLIPPED = 5
RUIN_SHADING_CLIPPED_FILTER = 6
RUIN_NO_NODE = 0
RUIN_DAMAGE_NONE = 0
RUIN_DAMAGE_PAINT = 1
RUIN_DAMAGE_SPLICE = 2
RUIN_DAMAGE_FULL = 3
RUIN_DAMAGE_ERROR = 4294967295
RUIN_OUTCOME_IGNORED = 0
RUIN_OUTCOME_FOCUSED = 1
RUIN_OUTCOME_PRESSED = 2
RUIN_OUTCOME_ACTIVATED = 3
RUIN_OUTCOME_EDITED = 4
RUIN_OUTCOME_CARET = 5
RUIN_OUTCOME_SUBMITTED = 6
RUIN_OUTCOME_COPIED = 7
RUIN_OUTCOME_CUT = 8
RUIN_OUTCOME_PASTE = 9
RUIN_OUTCOME_SCROLLED = 10
RUIN_OUTCOME_DROPPED = 11
RUIN_OUTCOME_BLOCKED = 12
RUIN_OUTCOME_OTHER = 255
RUIN_ORIGIN_USER_AGENT = 0
RUIN_ORIGIN_USER = 1
RUIN_ORIGIN_AUTHOR = 2
RUIN_BUTTON_PRIMARY = 0
RUIN_BUTTON_SECONDARY = 1
RUIN_BUTTON_MIDDLE = 2
RUIN_BUTTON_BACK = 3
RUIN_BUTTON_FORWARD = 4
RUIN_POINTER_MOUSE = 0
RUIN_POINTER_TOUCH = 1
RUIN_POINTER_PEN = 2
RUIN_POINTER_ERASER = 3
RUIN_POINTER_OTHER = 4
RUIN_PHASE_MOVE = 0
RUIN_PHASE_DOWN = 1
RUIN_PHASE_UP = 2
RUIN_PHASE_LEAVE = 3
RUIN_PHASE_CANCEL = 4
RUIN_MOD_SHIFT = 1
RUIN_MOD_CTRL = 2
RUIN_MOD_ALT = 4
RUIN_MOD_META = 8
RUIN_MOD_ALT_GRAPH = 16
RUIN_WHEEL_LINE = 40.0
RUIN_DRAG_ENTER = 0
RUIN_DRAG_OVER = 1
RUIN_DRAG_LEAVE = 2
RUIN_DRAG_DROP = 3
RUIN_DRAG_FILE = 0
RUIN_DRAG_TEXT = 1
RUIN_DRAG_URL = 2
RUIN_DRAG_OTHER = 3
RUIN_DENSITY_UNKNOWN = 0
RUIN_DENSITY_GUESSED = 1
RUIN_DENSITY_MEASURED = 2
RUIN_COLOR_SCHEME_LIGHT = 0
RUIN_COLOR_SCHEME_DARK = 1
RUIN_CONTRAST_NO_PREFERENCE = 0
RUIN_CONTRAST_MORE = 1
RUIN_CONTRAST_LESS = 2
RUIN_CONTRAST_CUSTOM = 3
RUIN_POINTER_NONE = 0
RUIN_POINTER_COARSE = 1
RUIN_POINTER_FINE = 2
RUIN_DISPLAY_MODE_STANDALONE = 0
RUIN_DISPLAY_MODE_BROWSER = 1
RUIN_DISPLAY_MODE_MINIMAL_UI = 2
RUIN_DISPLAY_MODE_FULLSCREEN = 3
RUIN_DISPLAY_MODE_PICTURE_IN_PICTURE = 4
RUIN_DISPLAY_MODE_WINDOW_CONTROLS_OVERLAY = 5
RUIN_UPDATE_FAST = 0
RUIN_UPDATE_SLOW = 1
RUIN_UPDATE_NONE = 2
RUIN_NO_TEMPLATE = 0
RUIN_EVENT_ACTIVATED = 0
RUIN_EVENT_EDITED = 1
RUIN_EVENT_SUBMITTED = 2
RUIN_EVENT_FOCUSED = 3
RUIN_EVENT_PRESS = 4
RUIN_EVENT_DRAG = 5
RUIN_EVENT_RELEASE = 6
RUIN_EVENT_DRAG_START = 7
RUIN_EVENT_DRAG_ENTER = 8
RUIN_EVENT_DRAG_LEAVE = 9
RUIN_EVENT_DROP = 10
RUIN_EVENT_DRAG_END = 11
RUIN_EVENT_KEY = 12
RUIN_EVENT_CONTEXT_MENU = 13
RUIN_EVENT_TEXT = 14
RUIN_EVENT_TOUCH_ADJUSTED = 15
RUIN_EVENT_WHEEL = 16
RUIN_EVENT_SCENE = 17
RUIN_EVENT_NAV_BLOCKED = 18
RUIN_EVENT_CUSTOM = 19
RUIN_SCENE_PRESS = 0
RUIN_SCENE_DRAG = 1
RUIN_SCENE_RELEASE = 2
RUIN_SCENE_CLICK = 3
RUIN_SCENE_CONTEXT_MENU = 4
RUIN_SCENE_WHEEL = 5
RUIN_SCENE_OTHER = 255
RUIN_NAV_TAB = 0
RUIN_NAV_OTHER = 255
RUIN_NAV_ENTER = 1
RUIN_NAV_SPACE = 2
RUIN_NAV_UP = 3
RUIN_NAV_DOWN = 4
RUIN_NAV_LEFT = 5
RUIN_NAV_RIGHT = 6
RUIN_NAV_BACKSPACE = 7
RUIN_NAV_DELETE = 8
RUIN_NAV_HOME = 9
RUIN_NAV_END = 10
RUIN_NAV_ESCAPE = 11
RUIN_NAV_SELECT_ALL = 12
RUIN_NAV_PAGE_UP = 13
RUIN_NAV_PAGE_DOWN = 14
RUIN_NAV_WORD_LEFT = 15
RUIN_NAV_WORD_RIGHT = 16
RUIN_NAV_BACKSPACE_WORD = 17
RUIN_NAV_DELETE_WORD = 18
RUIN_NAV_COPY = 19
RUIN_NAV_CUT = 20
RUIN_NAV_PASTE = 21
RUIN_NAV_CONTEXT_MENU = 22
RUIN_EVENT_OTHER = 255
RUIN_ANIMATION_START = 0
RUIN_ANIMATION_ITERATION = 1
RUIN_ANIMATION_END = 2
RUIN_ANIMATION_CANCEL = 3
RUIN_ANIMATION_OTHER = 255
RUIN_TRANSITION_RUN = 0
RUIN_TRANSITION_START = 1
RUIN_TRANSITION_END = 2
RUIN_TRANSITION_CANCEL = 3
RUIN_TRANSITION_OTHER = 255
RUIN_PSEUDO_NONE = 0
RUIN_PSEUDO_BEFORE = 1
RUIN_PSEUDO_AFTER = 2
RUIN_PSEUDO_MARKER = 3
RUIN_PSEUDO_BEFORE_MARKER = 4
RUIN_PSEUDO_AFTER_MARKER = 5
RUIN_CUE_MOVE = 0
RUIN_CUE_BLOCKED = 1
RUIN_CUE_CONFIRM = 2
RUIN_CUE_CHANGE = 3
RUIN_CUE_OPEN = 4
RUIN_CUE_CLOSE = 5
RUIN_CUE_OTHER = 255
RUIN_INPUT_MODE_NONE = 0
RUIN_INPUT_MODE_TEXT = 1
RUIN_INPUT_MODE_DECIMAL = 2
RUIN_INPUT_MODE_NUMERIC = 3
RUIN_INPUT_MODE_TEL = 4
RUIN_INPUT_MODE_SEARCH = 5
RUIN_INPUT_MODE_EMAIL = 6
RUIN_INPUT_MODE_URL = 7
RUIN_INPUT_MODE_NUMBER = 8
RUIN_ENTER_KEY_DEFAULT = 0
RUIN_ENTER_KEY_ENTER = 1
RUIN_ENTER_KEY_DONE = 2
RUIN_ENTER_KEY_GO = 3
RUIN_ENTER_KEY_NEXT = 4
RUIN_ENTER_KEY_PREVIOUS = 5
RUIN_ENTER_KEY_SEARCH = 6
RUIN_ENTER_KEY_SEND = 7
RUIN_CAPITALIZE_DEFAULT = 0
RUIN_CAPITALIZE_NONE = 1
RUIN_CAPITALIZE_SENTENCES = 2
RUIN_CAPITALIZE_WORDS = 3
RUIN_CAPITALIZE_CHARACTERS = 4
RUIN_KEYBOARD_HOST = 0
RUIN_KEYBOARD_ON_SCREEN = 1
RUIN_PLAYER_INPUT_SHARED = 0
RUIN_PLAYER_INPUT_FOLLOW = 1
RUIN_PLAYER_INPUT_OWNER = 2
RUIN_NO_SELECTION = c_size_t(-1).value
RUIN_LOG_DEBUG = 0
RUIN_LOG_INFO = 1
RUIN_LOG_WARN = 2
RUIN_LOG_ERROR = 3
RUIN_DOCK_CLOSABLE = 1
RUIN_DOCK_FLOATABLE = 2
RUIN_DOCK_AUTO_HIDE = 4
RUIN_DOCK_MOVABLE = 8
RUIN_DOCK_REORDERABLE = 16
RUIN_DOCK_DEFAULT = 26
RUIN_DOCK_ACTION_CLOSE = 1
RUIN_DOCK_ACTION_CLOSE_OTHERS = 2
RUIN_DOCK_ACTION_CLOSE_LEFT = 4
RUIN_DOCK_ACTION_CLOSE_RIGHT = 8
RUIN_DOCK_ACTION_CLOSE_ALL = 16
RUIN_DOCK_ACTION_FLOAT = 32
RUIN_DOCK_ACTION_AUTO_HIDE = 64
RUIN_DEFINE_FOCUSABLE = 1
RUIN_DEFINE_CAPTURE = 2
RUIN_VALUE_BOOL = 0
RUIN_VALUE_NUMBER = 1
RUIN_VALUE_STRING = 2
RUIN_FX_CAP_ROUND = 0
RUIN_FX_CAP_BUTT = 1
RUIN_FX_CAP_SQUARE = 2
RUIN_EFFECT_NUMBER = 0
RUIN_EFFECT_LENGTH = 1
RUIN_EFFECT_COLOR = 2
RUIN_LAYOUT_DEFINITE = 0
RUIN_LAYOUT_MIN_CONTENT = 1
RUIN_LAYOUT_MAX_CONTENT = 2
RUIN_LENGTH3D_PX = 0
RUIN_LENGTH3D_WORLD = 1
RUIN_LENGTH3D_VIEW = 2
RUIN_HIDDEN_LINES = 0.3
RUIN_ROUND3D_RING = 0
RUIN_ROUND3D_ARC = 1
RUIN_ROUND3D_DISC = 2
RUIN_ROUND3D_SECTOR = 3
RUIN_ORIENT3D_GROUND = 0
RUIN_ORIENT3D_NORMAL = 1
RUIN_ORIENT3D_FACING = 2
RUIN_FIT3D_NONE = 0
RUIN_FIT3D_SCENE = 1
RUIN_FIT3D_SPHERE = 2
RUIN_FIT3D_BLOCK = 3
RUIN_FIT3D_NODE = 4
RUIN_SHAPE3D_GROUP = 0
RUIN_SCENE_OWN = 0
RUIN_SCENE_OVERRIDES = 1
RUIN_SCENE_HOVER = 2
RUIN_SCENE_ACTIVE = 3
RUIN_SCENE_HOVERED = 1
RUIN_SCENE_PRESSED = 2
RUIN_SHAPE3D_SEGMENT = 1
RUIN_SHAPE3D_POLYLINE = 2
RUIN_SHAPE3D_POLYGON = 3
RUIN_SHAPE3D_RING = 4
RUIN_SHAPE3D_ARC = 5
RUIN_SHAPE3D_DISC = 6
RUIN_SHAPE3D_SECTOR = 7
RUIN_SHAPE3D_GRID = 8
RUIN_SHAPE3D_ARROW = 9
RUIN_SHAPE3D_SPHERE = 10
RUIN_SHAPE3D_CAPSULE = 11
RUIN_SHAPE3D_BLOCK = 12
RUIN_SHAPE3D_TEXT = 13


def load(path):
    lib = CDLL(path)
    lib.ruin_abi_version.argtypes = []
    lib.ruin_abi_version.restype = c_uint32
    lib.ruin_version.argtypes = []
    lib.ruin_version.restype = RuinStr
    lib.ruin_last_error.argtypes = []
    lib.ruin_last_error.restype = RuinStr
    lib.ruin_last_status.argtypes = []
    lib.ruin_last_status.restype = c_uint32
    lib.ruin_document_from_html.argtypes = [c_char_p, c_size_t]
    lib.ruin_document_from_html.restype = POINTER(RuinDocument)
    lib.ruin_document_open.argtypes = [c_char_p, c_size_t]
    lib.ruin_document_open.restype = POINTER(RuinDocument)
    lib.ruin_document_keep_state_from.argtypes = [POINTER(RuinDocument), POINTER(RuinDocument)]
    lib.ruin_document_keep_state_from.restype = c_uint32
    lib.ruin_document_free.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_free.restype = None
    lib.ruin_document_set_stylesheet.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, c_char_p, c_size_t]
    lib.ruin_document_set_stylesheet.restype = c_uint32
    lib.ruin_document_set_stylesheet_origin.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, c_char_p, c_size_t, c_uint32]
    lib.ruin_document_set_stylesheet_origin.restype = c_uint32
    lib.ruin_document_load_image.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, POINTER(c_uint8), c_size_t]
    lib.ruin_document_load_image.restype = c_uint32
    lib.ruin_document_set_image_rgba.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, c_uint32, c_uint32, POINTER(c_uint8)]
    lib.ruin_document_set_image_rgba.restype = c_uint32
    lib.ruin_document_remove_image.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_remove_image.restype = c_uint32
    lib.ruin_document_set_time.argtypes = [POINTER(RuinDocument), c_double]
    lib.ruin_document_set_time.restype = c_uint32
    lib.ruin_document_is_animating.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_is_animating.restype = c_bool
    lib.ruin_document_update.argtypes = [POINTER(RuinDocument), c_uint32, c_uint32, c_float]
    lib.ruin_document_update.restype = c_uint32
    lib.ruin_document_page_size.argtypes = [POINTER(RuinDocument), POINTER(c_float), POINTER(c_float)]
    lib.ruin_document_page_size.restype = c_uint32
    lib.ruin_document_element.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_element.restype = c_uint64
    lib.ruin_document_set_text.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t]
    lib.ruin_document_set_text.restype = c_uint32
    lib.ruin_document_set_class.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t, c_bool]
    lib.ruin_document_set_class.restype = c_uint32
    lib.ruin_document_set_attr.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t, c_char_p, c_size_t]
    lib.ruin_document_set_attr.restype = c_uint32
    lib.ruin_document_value.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_value.restype = RuinStr
    lib.ruin_document_element_rect.argtypes = [POINTER(RuinDocument), c_uint64, POINTER(RuinRect)]
    lib.ruin_document_element_rect.restype = c_uint32
    lib.ruin_document_copied.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_copied.restype = RuinStr
    lib.ruin_document_diagnostics.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_diagnostics.restype = RuinStr
    lib.ruin_document_render_cpu.argtypes = [POINTER(RuinDocument), POINTER(RuinImage)]
    lib.ruin_document_render_cpu.restype = c_uint32
    lib.ruin_document_render_cpu_over.argtypes = [POINTER(RuinDocument), c_uint32, POINTER(RuinImage)]
    lib.ruin_document_render_cpu_over.restype = c_uint32
    lib.ruin_image_free.argtypes = [POINTER(RuinImage)]
    lib.ruin_image_free.restype = None
    lib.ruin_document_set_image_texture.argtypes = [POINTER(RuinDocument), RuinStr, c_uint32, c_uint32, c_uint64, POINTER(c_uint8), c_size_t]
    lib.ruin_document_set_image_texture.restype = c_uint32
    lib.ruin_document_set_input_user.argtypes = [POINTER(RuinDocument), c_uint32]
    lib.ruin_document_set_input_user.restype = c_uint32
    lib.ruin_document_pointer_move.argtypes = [POINTER(RuinDocument), c_float, c_float]
    lib.ruin_document_pointer_move.restype = RuinResponse
    lib.ruin_document_pointer_down.argtypes = [POINTER(RuinDocument), c_float, c_float, c_uint32]
    lib.ruin_document_pointer_down.restype = RuinResponse
    lib.ruin_document_pointer_up.argtypes = [POINTER(RuinDocument), c_float, c_float, c_uint32]
    lib.ruin_document_pointer_up.restype = RuinResponse
    lib.ruin_document_pointer_leave.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_pointer_leave.restype = RuinResponse
    lib.ruin_document_pointer_event.argtypes = [POINTER(RuinDocument), POINTER(RuinPointerEvent)]
    lib.ruin_document_pointer_event.restype = RuinResponse
    lib.ruin_document_wheel.argtypes = [POINTER(RuinDocument), c_float, c_float]
    lib.ruin_document_wheel.restype = RuinResponse
    lib.ruin_document_wheel_lines.argtypes = [POINTER(RuinDocument), c_float, c_float]
    lib.ruin_document_wheel_lines.restype = RuinResponse
    lib.ruin_document_key.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, c_char_p, c_size_t, c_bool, c_bool, c_uint32]
    lib.ruin_document_key.restype = RuinResponse
    lib.ruin_document_text.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_text.restype = RuinResponse
    lib.ruin_document_blur.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_blur.restype = RuinResponse
    lib.ruin_document_pad_button.argtypes = [POINTER(RuinDocument), c_uint32, c_bool]
    lib.ruin_document_pad_button.restype = RuinResponse
    lib.ruin_document_pad_axis.argtypes = [POINTER(RuinDocument), c_uint32, c_float]
    lib.ruin_document_pad_axis.restype = RuinResponse
    lib.ruin_inspector_available.argtypes = []
    lib.ruin_inspector_available.restype = c_bool
    lib.ruin_document_enable_inspector.argtypes = [POINTER(RuinDocument), c_bool]
    lib.ruin_document_enable_inspector.restype = c_uint32
    lib.ruin_document_inspector.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_inspector.restype = POINTER(RuinDocument)
    lib.ruin_document_inspected_node.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_inspected_node.restype = c_uint64
    lib.ruin_document_inspector_take_source.argtypes = [POINTER(RuinDocument), POINTER(c_uint32), POINTER(c_uint32)]
    lib.ruin_document_inspector_take_source.restype = RuinStr
    lib.ruin_document_drag.argtypes = [POINTER(RuinDocument), c_uint32, c_float, c_float, POINTER(RuinDragItem), c_size_t]
    lib.ruin_document_drag.restype = RuinResponse
    lib.ruin_document_dropped_count.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_dropped_count.restype = c_size_t
    lib.ruin_document_dropped_item.argtypes = [POINTER(RuinDocument), c_size_t, POINTER(RuinDragItem)]
    lib.ruin_document_dropped_item.restype = c_bool
    lib.ruin_document_set_screen_density.argtypes = [POINTER(RuinDocument), c_float, c_uint32]
    lib.ruin_document_set_screen_density.restype = c_uint32
    lib.ruin_document_screen_density.argtypes = [POINTER(RuinDocument), POINTER(c_uint32)]
    lib.ruin_document_screen_density.restype = c_float
    lib.ruin_document_set_input_distances.argtypes = [POINTER(RuinDocument), c_float, c_float, c_float]
    lib.ruin_document_set_input_distances.restype = c_uint32
    lib.ruin_document_set_touch_adjustment.argtypes = [POINTER(RuinDocument), c_bool]
    lib.ruin_document_set_touch_adjustment.restype = c_uint32
    lib.ruin_document_touch_adjustment.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_touch_adjustment.restype = c_bool
    lib.ruin_document_inches.argtypes = [POINTER(RuinDocument), c_float]
    lib.ruin_document_inches.restype = c_float
    lib.ruin_edid_size_mm.argtypes = [POINTER(c_uint8), c_size_t, POINTER(c_float)]
    lib.ruin_edid_size_mm.restype = c_bool
    lib.ruin_document_set_update_timing.argtypes = [POINTER(RuinDocument), c_bool]
    lib.ruin_document_set_update_timing.restype = c_uint32
    lib.ruin_document_update_timing.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_update_timing.restype = c_bool
    lib.ruin_document_update_timings.argtypes = [POINTER(RuinDocument), POINTER(RuinUpdateTimings)]
    lib.ruin_document_update_timings.restype = c_uint32
    lib.ruin_document_capture_next_frame.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_capture_next_frame.restype = c_uint32
    lib.ruin_document_save_frame_capture.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_save_frame_capture.restype = c_uint32
    lib.ruin_document_show_perf_overlay.argtypes = [POINTER(RuinDocument), c_bool]
    lib.ruin_document_show_perf_overlay.restype = c_uint32
    lib.ruin_document_perf_overlay_shown.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_perf_overlay_shown.restype = c_bool
    lib.ruin_document_set_perf_overlay_key.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_set_perf_overlay_key.restype = c_uint32
    lib.ruin_document_set_perf_overlay_budget.argtypes = [POINTER(RuinDocument), c_double]
    lib.ruin_document_set_perf_overlay_budget.restype = c_uint32
    lib.ruin_document_perf_overlay.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_perf_overlay.restype = POINTER(RuinDocument)
    lib.ruin_document_save_perf_overlay.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_save_perf_overlay.restype = c_uint32
    lib.ruin_document_set_media_preferences.argtypes = [POINTER(RuinDocument), RuinMediaPreferences]
    lib.ruin_document_set_media_preferences.restype = c_uint32
    lib.ruin_document_media_preferences.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_media_preferences.restype = RuinMediaPreferences
    lib.ruin_document_set_system_accent.argtypes = [POINTER(RuinDocument), c_uint32, c_uint32]
    lib.ruin_document_set_system_accent.restype = c_uint32
    lib.ruin_document_set_media_input.argtypes = [POINTER(RuinDocument), RuinMediaInput]
    lib.ruin_document_set_media_input.restype = c_uint32
    lib.ruin_document_media_input.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_media_input.restype = RuinMediaInput
    lib.ruin_document_set_media_resolution.argtypes = [POINTER(RuinDocument), c_float]
    lib.ruin_document_set_media_resolution.restype = c_uint32
    lib.ruin_document_media_resolution.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_media_resolution.restype = c_float
    lib.ruin_document_set_media_screen.argtypes = [POINTER(RuinDocument), RuinMediaScreen]
    lib.ruin_document_set_media_screen.restype = c_uint32
    lib.ruin_document_media_screen.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_media_screen.restype = RuinMediaScreen
    lib.ruin_document_set_screen_kind.argtypes = [POINTER(RuinDocument), c_uint32, c_bool]
    lib.ruin_document_set_screen_kind.restype = c_uint32
    lib.ruin_document_set_env_variables.argtypes = [POINTER(RuinDocument), RuinEnvVariables]
    lib.ruin_document_set_env_variables.restype = c_uint32
    lib.ruin_document_env_variables.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_env_variables.restype = RuinEnvVariables
    lib.ruin_document_load_animation.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, c_char_p, c_size_t]
    lib.ruin_document_load_animation.restype = c_uint32
    lib.ruin_document_lottie_play.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_lottie_play.restype = c_uint32
    lib.ruin_document_lottie_pause.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_lottie_pause.restype = c_uint32
    lib.ruin_document_lottie_seek.argtypes = [POINTER(RuinDocument), c_uint64, c_float]
    lib.ruin_document_lottie_seek.restype = c_uint32
    lib.ruin_document_lottie_set_speed.argtypes = [POINTER(RuinDocument), c_uint64, c_double]
    lib.ruin_document_lottie_set_speed.restype = c_uint32
    lib.ruin_document_lottie_play_segment.argtypes = [POINTER(RuinDocument), c_uint64, c_float, c_float]
    lib.ruin_document_lottie_play_segment.restype = c_uint32
    lib.ruin_document_lottie_play_all.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_lottie_play_all.restype = c_uint32
    lib.ruin_document_lottie_play_marker.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t]
    lib.ruin_document_lottie_play_marker.restype = c_uint32
    lib.ruin_document_lottie_frame.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_lottie_frame.restype = c_float
    lib.ruin_jobs_new.argtypes = [c_size_t, RuinJobsRun, RuinJobsRelease, c_void_p]
    lib.ruin_jobs_new.restype = POINTER(RuinJobs)
    lib.ruin_jobs_serial.argtypes = []
    lib.ruin_jobs_serial.restype = POINTER(RuinJobs)
    lib.ruin_jobs_free.argtypes = [POINTER(RuinJobs)]
    lib.ruin_jobs_free.restype = None
    lib.ruin_jobs_threads.argtypes = [POINTER(RuinJobs)]
    lib.ruin_jobs_threads.restype = c_size_t
    lib.ruin_document_set_jobs.argtypes = [POINTER(RuinDocument), POINTER(RuinJobs)]
    lib.ruin_document_set_jobs.restype = c_uint32
    lib.ruin_document_jobs_threads.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_jobs_threads.restype = c_size_t
    lib.ruin_document_body.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_body.restype = c_uint64
    lib.ruin_document_create_element.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_char_p, c_size_t, POINTER(RuinAttr), c_size_t]
    lib.ruin_document_create_element.restype = c_uint64
    lib.ruin_document_create_text.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_char_p, c_size_t]
    lib.ruin_document_create_text.restype = c_uint64
    lib.ruin_document_insert_html.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_char_p, c_size_t, POINTER(c_uint64), c_size_t, POINTER(c_size_t)]
    lib.ruin_document_insert_html.restype = c_uint32
    lib.ruin_document_move.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_uint64]
    lib.ruin_document_move.restype = c_uint32
    lib.ruin_document_remove.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_remove.restype = c_uint32
    lib.ruin_document_insert_clone.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_uint64]
    lib.ruin_document_insert_clone.restype = c_uint64
    lib.ruin_document_template.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_template.restype = c_uint64
    lib.ruin_document_insert_template.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_uint64]
    lib.ruin_document_insert_template.restype = c_uint64
    lib.ruin_document_drop_template.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_drop_template.restype = c_uint32
    lib.ruin_document_parent.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_parent.restype = c_uint64
    lib.ruin_document_first_child.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_first_child.restype = c_uint64
    lib.ruin_document_next_sibling.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_next_sibling.restype = c_uint64
    lib.ruin_document_tag.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_tag.restype = RuinStr
    lib.ruin_document_class.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_class.restype = RuinClass
    lib.ruin_document_set_class_id.argtypes = [POINTER(RuinDocument), c_uint64, RuinClass, c_bool]
    lib.ruin_document_set_class_id.restype = c_uint32
    lib.ruin_document_has_class_id.argtypes = [POINTER(RuinDocument), c_uint64, RuinClass, POINTER(c_bool)]
    lib.ruin_document_has_class_id.restype = c_uint32
    lib.ruin_document_class_name.argtypes = [POINTER(RuinDocument), RuinClass]
    lib.ruin_document_class_name.restype = RuinStr
    lib.ruin_document_checked.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_checked.restype = c_int32
    lib.ruin_document_set_checked.argtypes = [POINTER(RuinDocument), c_uint64, c_bool]
    lib.ruin_document_set_checked.restype = c_bool
    lib.ruin_document_selected_option.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_selected_option.restype = c_uint64
    lib.ruin_document_select_option.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_select_option.restype = c_bool
    lib.ruin_document_option_selected.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_option_selected.restype = c_int32
    lib.ruin_document_set_option_selected.argtypes = [POINTER(RuinDocument), c_uint64, c_bool]
    lib.ruin_document_set_option_selected.restype = c_bool
    lib.ruin_document_is_open.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_is_open.restype = c_int32
    lib.ruin_document_indeterminate.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_indeterminate.restype = c_int32
    lib.ruin_document_set_indeterminate.argtypes = [POINTER(RuinDocument), c_uint64, c_bool]
    lib.ruin_document_set_indeterminate.restype = c_bool
    lib.ruin_document_target.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_target.restype = c_uint64
    lib.ruin_document_set_target.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_set_target.restype = c_bool
    lib.ruin_focus_domain_new.argtypes = []
    lib.ruin_focus_domain_new.restype = POINTER(RuinFocusDomain)
    lib.ruin_focus_domain_free.argtypes = [POINTER(RuinFocusDomain)]
    lib.ruin_focus_domain_free.restype = None
    lib.ruin_focus_domain_is_focused.argtypes = [POINTER(RuinFocusDomain), c_uint32]
    lib.ruin_focus_domain_is_focused.restype = c_bool
    lib.ruin_document_join_focus_domain.argtypes = [POINTER(RuinDocument), POINTER(RuinFocusDomain)]
    lib.ruin_document_join_focus_domain.restype = c_uint32
    lib.ruin_document_focused.argtypes = [POINTER(RuinDocument), c_uint32]
    lib.ruin_document_focused.restype = c_uint64
    lib.ruin_document_focus.argtypes = [POINTER(RuinDocument), c_uint32, c_uint64]
    lib.ruin_document_focus.restype = c_bool
    lib.ruin_document_transition_event_count.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_transition_event_count.restype = c_size_t
    lib.ruin_document_transition_event.argtypes = [POINTER(RuinDocument), c_size_t, POINTER(RuinTransitionEvent)]
    lib.ruin_document_transition_event.restype = c_bool
    lib.ruin_document_set_event_log.argtypes = [POINTER(RuinDocument), c_bool]
    lib.ruin_document_set_event_log.restype = c_uint32
    lib.ruin_document_event_count.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_event_count.restype = c_size_t
    lib.ruin_document_event.argtypes = [POINTER(RuinDocument), c_size_t, POINTER(RuinEvent)]
    lib.ruin_document_event.restype = c_bool
    lib.ruin_document_fraction_in.argtypes = [POINTER(RuinDocument), c_uint64, c_float, c_float, POINTER(c_float), POINTER(c_float)]
    lib.ruin_document_fraction_in.restype = c_uint32
    lib.ruin_document_animation_event_count.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_animation_event_count.restype = c_size_t
    lib.ruin_document_animation_event.argtypes = [POINTER(RuinDocument), c_size_t, POINTER(RuinAnimationEvent)]
    lib.ruin_document_animation_event.restype = c_bool
    lib.ruin_document_set_cues.argtypes = [POINTER(RuinDocument), c_bool]
    lib.ruin_document_set_cues.restype = c_uint32
    lib.ruin_document_take_cue.argtypes = [POINTER(RuinDocument), POINTER(RuinCue)]
    lib.ruin_document_take_cue.restype = c_bool
    lib.ruin_document_restart_animations.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_restart_animations.restype = c_bool
    lib.ruin_document_input_hints.argtypes = [POINTER(RuinDocument), c_uint32, POINTER(RuinInputHints)]
    lib.ruin_document_input_hints.restype = c_bool
    lib.ruin_document_input_hints_of.argtypes = [POINTER(RuinDocument), c_uint64, POINTER(RuinInputHints)]
    lib.ruin_document_input_hints_of.restype = c_bool
    lib.ruin_document_set_input_hints.argtypes = [POINTER(RuinDocument), c_uint64, POINTER(RuinInputHints)]
    lib.ruin_document_set_input_hints.restype = c_uint32
    lib.ruin_document_set_keyboard_mode.argtypes = [POINTER(RuinDocument), c_uint32, c_uint32]
    lib.ruin_document_set_keyboard_mode.restype = c_uint32
    lib.ruin_document_keyboard_mode.argtypes = [POINTER(RuinDocument), c_uint32]
    lib.ruin_document_keyboard_mode.restype = c_uint32
    lib.ruin_document_set_player_input.argtypes = [POINTER(RuinDocument), c_uint32]
    lib.ruin_document_set_player_input.restype = c_uint32
    lib.ruin_document_player_input.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_player_input.restype = c_uint32
    lib.ruin_document_acting_as.argtypes = [POINTER(RuinDocument), c_uint32]
    lib.ruin_document_acting_as.restype = c_uint32
    lib.ruin_document_set_acting_as.argtypes = [POINTER(RuinDocument), c_uint32, c_uint32]
    lib.ruin_document_set_acting_as.restype = c_uint32
    lib.ruin_document_player_of.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_player_of.restype = c_uint32
    lib.ruin_document_load_font.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, POINTER(c_uint8), c_size_t]
    lib.ruin_document_load_font.restype = c_uint32
    lib.ruin_document_add_font.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, POINTER(c_uint8), c_size_t, c_uint16, c_uint16, c_bool]
    lib.ruin_document_add_font.restype = c_uint32
    lib.ruin_document_set_system_fonts.argtypes = [POINTER(RuinDocument), c_bool]
    lib.ruin_document_set_system_fonts.restype = c_uint32
    lib.ruin_document_compose.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, c_size_t, c_size_t]
    lib.ruin_document_compose.restype = RuinResponse
    lib.ruin_document_text_input.argtypes = [POINTER(RuinDocument), POINTER(RuinTextInput)]
    lib.ruin_document_text_input.restype = c_bool
    lib.ruin_document_commit_text.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t, c_bool]
    lib.ruin_document_commit_text.restype = RuinResponse
    lib.ruin_document_cursor.argtypes = [POINTER(RuinDocument)]
    lib.ruin_document_cursor.restype = RuinStr
    lib.ruin_key_name_glfw.argtypes = [c_int32]
    lib.ruin_key_name_glfw.restype = RuinStr
    lib.ruin_key_name_sdl.argtypes = [c_uint32]
    lib.ruin_key_name_sdl.restype = RuinStr
    lib.ruin_key_name_win32.argtypes = [c_uint32]
    lib.ruin_key_name_win32.restype = RuinStr
    lib.ruin_screen_density_for_window.argtypes = [c_void_p, POINTER(c_uint32)]
    lib.ruin_screen_density_for_window.restype = c_float
    lib.ruin_string_new.argtypes = [c_char_p, c_size_t]
    lib.ruin_string_new.restype = POINTER(RuinString)
    lib.ruin_string_free.argtypes = [POINTER(RuinString)]
    lib.ruin_string_free.restype = None
    lib.ruin_string_set.argtypes = [POINTER(RuinString), c_char_p, c_size_t]
    lib.ruin_string_set.restype = c_uint32
    lib.ruin_string_get.argtypes = [POINTER(RuinString)]
    lib.ruin_string_get.restype = RuinStr
    lib.ruin_im_new.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_im_new.restype = POINTER(RuinIm)
    lib.ruin_im_free.argtypes = [POINTER(RuinIm)]
    lib.ruin_im_free.restype = None
    lib.ruin_im_frame.argtypes = [POINTER(RuinIm), POINTER(RuinDocument), RuinBuild, c_void_p]
    lib.ruin_im_frame.restype = c_uint32
    lib.ruin_im_problems.argtypes = [POINTER(RuinIm)]
    lib.ruin_im_problems.restype = RuinStr
    lib.ruin_ui_props_view.argtypes = [POINTER(RuinUi), POINTER(RuinPropsView), RuinBuild, c_void_p]
    lib.ruin_ui_props_view.restype = c_uint32
    lib.ruin_ui_props_bar.argtypes = [POINTER(RuinUi), POINTER(RuinPropsView)]
    lib.ruin_ui_props_bar.restype = RuinUiResponse
    lib.ruin_ui_prop_row.argtypes = [POINTER(RuinUi), POINTER(RuinProp), RuinBuild, c_void_p, POINTER(c_bool)]
    lib.ruin_ui_prop_row.restype = c_uint32
    lib.ruin_ui_prop_node.argtypes = [POINTER(RuinUi), POINTER(RuinProp), RuinBuild, RuinBuild, c_void_p, POINTER(c_bool)]
    lib.ruin_ui_prop_node.restype = c_uint32
    lib.ruin_ui_prop_wide.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_prop_wide.restype = c_uint32
    lib.ruin_ui_prop_group_closed.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_prop_group_closed.restype = c_uint32
    lib.ruin_ui_spin_defaults.argtypes = []
    lib.ruin_ui_spin_defaults.restype = RuinSpinSpec
    lib.ruin_ui_spin.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_double), RuinSpinSpec]
    lib.ruin_ui_spin.restype = RuinUiResponse
    lib.ruin_ui_drag_defaults.argtypes = []
    lib.ruin_ui_drag_defaults.restype = RuinDragSpec
    lib.ruin_ui_text.argtypes = [POINTER(RuinUi), RuinStr]
    lib.ruin_ui_text.restype = RuinUiResponse
    lib.ruin_ui_button.argtypes = [POINTER(RuinUi), RuinStr]
    lib.ruin_ui_button.restype = RuinUiResponse
    lib.ruin_ui_html.argtypes = [POINTER(RuinUi), RuinStr]
    lib.ruin_ui_html.restype = RuinUiResponse
    lib.ruin_ui_checkbox.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_bool)]
    lib.ruin_ui_checkbox.restype = RuinUiResponse
    lib.ruin_ui_toggle.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_bool)]
    lib.ruin_ui_toggle.restype = RuinUiResponse
    lib.ruin_ui_radio.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_int32), c_int32]
    lib.ruin_ui_radio.restype = RuinUiResponse
    lib.ruin_ui_slider.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), c_float, c_float]
    lib.ruin_ui_slider.restype = RuinUiResponse
    lib.ruin_ui_progress.argtypes = [POINTER(RuinUi), c_float]
    lib.ruin_ui_progress.restype = RuinUiResponse
    lib.ruin_ui_space.argtypes = [POINTER(RuinUi), c_float]
    lib.ruin_ui_space.restype = RuinUiResponse
    lib.ruin_ui_separator.argtypes = [POINTER(RuinUi)]
    lib.ruin_ui_separator.restype = RuinUiResponse
    lib.ruin_ui_input_text.argtypes = [POINTER(RuinUi), RuinStr, POINTER(RuinString)]
    lib.ruin_ui_input_text.restype = RuinUiResponse
    lib.ruin_ui_input_text_multiline.argtypes = [POINTER(RuinUi), RuinStr, POINTER(RuinString)]
    lib.ruin_ui_input_text_multiline.restype = RuinUiResponse
    lib.ruin_ui_search.argtypes = [POINTER(RuinUi), RuinStr, POINTER(RuinString)]
    lib.ruin_ui_search.restype = RuinUiResponse
    lib.ruin_ui_drag.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), RuinDragSpec]
    lib.ruin_ui_drag.restype = RuinUiResponse
    lib.ruin_ui_drag_int.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_int32), RuinDragSpec]
    lib.ruin_ui_drag_int.restype = RuinUiResponse
    lib.ruin_ui_vec2.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), RuinDragSpec]
    lib.ruin_ui_vec2.restype = RuinUiResponse
    lib.ruin_ui_vec3.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), RuinDragSpec]
    lib.ruin_ui_vec3.restype = RuinUiResponse
    lib.ruin_ui_vec4.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), RuinDragSpec]
    lib.ruin_ui_vec4.restype = RuinUiResponse
    lib.ruin_ui_color3.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float)]
    lib.ruin_ui_color3.restype = RuinUiResponse
    lib.ruin_ui_color.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float)]
    lib.ruin_ui_color.restype = RuinUiResponse
    lib.ruin_ui_plot_lines.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), c_size_t]
    lib.ruin_ui_plot_lines.restype = RuinUiResponse
    lib.ruin_ui_combo.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_size_t), POINTER(RuinStr), c_size_t]
    lib.ruin_ui_combo.restype = RuinUiResponse
    lib.ruin_ui_list_box.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_size_t), POINTER(RuinStr), c_size_t]
    lib.ruin_ui_list_box.restype = RuinUiResponse
    lib.ruin_ui_tabs.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_size_t), POINTER(RuinStr), c_size_t]
    lib.ruin_ui_tabs.restype = RuinUiResponse
    lib.ruin_ui_option.argtypes = [POINTER(RuinUi), RuinStr, c_bool]
    lib.ruin_ui_option.restype = RuinUiResponse
    lib.ruin_ui_tool.argtypes = [POINTER(RuinUi), RuinStr, c_bool]
    lib.ruin_ui_tool.restype = RuinUiResponse
    lib.ruin_ui_menu_item.argtypes = [POINTER(RuinUi), RuinStr, RuinStr]
    lib.ruin_ui_menu_item.restype = RuinUiResponse
    lib.ruin_ui_menu_check.argtypes = [POINTER(RuinUi), RuinStr, RuinStr, POINTER(c_bool)]
    lib.ruin_ui_menu_check.restype = RuinUiResponse
    lib.ruin_ui_class.argtypes = [POINTER(RuinUi), RuinStr]
    lib.ruin_ui_class.restype = c_uint32
    lib.ruin_ui_icon.argtypes = [POINTER(RuinUi), RuinStr]
    lib.ruin_ui_icon.restype = c_uint32
    lib.ruin_ui_input_hints.argtypes = [POINTER(RuinUi), POINTER(RuinInputHints)]
    lib.ruin_ui_input_hints.restype = c_uint32
    lib.ruin_ui_id.argtypes = [POINTER(RuinUi), c_uint64]
    lib.ruin_ui_id.restype = c_uint32
    lib.ruin_ui_default_open.argtypes = [POINTER(RuinUi)]
    lib.ruin_ui_default_open.restype = c_uint32
    lib.ruin_ui_at.argtypes = [POINTER(RuinUi), c_float, c_float]
    lib.ruin_ui_at.restype = c_uint32
    lib.ruin_ui_tool_separator.argtypes = [POINTER(RuinUi)]
    lib.ruin_ui_tool_separator.restype = c_uint32
    lib.ruin_ui_row.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_row.restype = c_uint32
    lib.ruin_ui_group.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_group.restype = c_uint32
    lib.ruin_ui_app.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_app.restype = c_uint32
    lib.ruin_ui_pane.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_pane.restype = c_uint32
    lib.ruin_ui_toolbar.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_toolbar.restype = c_uint32
    lib.ruin_ui_status_bar.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_status_bar.restype = c_uint32
    lib.ruin_ui_menu_bar.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_menu_bar.restype = c_uint32
    lib.ruin_ui_props.argtypes = [POINTER(RuinUi), RuinBuild, c_void_p]
    lib.ruin_ui_props.restype = c_uint32
    lib.ruin_ui_grid.argtypes = [POINTER(RuinUi), c_uint16, RuinBuild, c_void_p]
    lib.ruin_ui_grid.restype = c_uint32
    lib.ruin_ui_scope.argtypes = [POINTER(RuinUi), c_uint64, RuinBuild, c_void_p]
    lib.ruin_ui_scope.restype = c_uint32
    lib.ruin_ui_window.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_window.restype = c_uint32
    lib.ruin_ui_panel.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_panel.restype = c_uint32
    lib.ruin_ui_collapsing.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_collapsing.restype = c_uint32
    lib.ruin_ui_tree_node.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_tree_node.restype = c_uint32
    lib.ruin_ui_prop.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_prop.restype = c_uint32
    lib.ruin_ui_prop_group.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_prop_group.restype = c_uint32
    lib.ruin_ui_tree_view.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_tree_view.restype = c_uint32
    lib.ruin_ui_menu.argtypes = [POINTER(RuinUi), RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_menu.restype = c_uint32
    lib.ruin_ui_split_h.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), RuinBuild, c_void_p]
    lib.ruin_ui_split_h.restype = c_uint32
    lib.ruin_ui_split_v.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_float), RuinBuild, c_void_p]
    lib.ruin_ui_split_v.restype = c_uint32
    lib.ruin_ui_combo_with.argtypes = [POINTER(RuinUi), RuinStr, RuinStr, RuinBuild, c_void_p]
    lib.ruin_ui_combo_with.restype = c_uint32
    lib.ruin_ui_tree_item.argtypes = [POINTER(RuinUi), RuinStr, c_bool, c_bool, RuinBuild, c_void_p]
    lib.ruin_ui_tree_item.restype = RuinUiResponse
    lib.ruin_ui_context_menu.argtypes = [POINTER(RuinUi), c_uint64, RuinBuild, c_void_p]
    lib.ruin_ui_context_menu.restype = c_uint32
    lib.ruin_ui_list_box_multi.argtypes = [POINTER(RuinUi), RuinStr, POINTER(c_bool), POINTER(RuinStr), c_size_t]
    lib.ruin_ui_list_box_multi.restype = RuinUiResponse
    lib.ruin_ui_table.argtypes = [POINTER(RuinUi), RuinStr, POINTER(RuinColumn), c_size_t, POINTER(RuinSort), c_size_t, POINTER(c_size_t), RuinCellBuild, c_void_p]
    lib.ruin_ui_table.restype = RuinUiResponse
    lib.ruin_ui_log.argtypes = [POINTER(RuinUi), RuinStr, POINTER(RuinLogLine), c_size_t]
    lib.ruin_ui_log.restype = c_uint32
    lib.ruin_ui_dock.argtypes = [POINTER(RuinUi), RuinStr, POINTER(RuinString), RuinDockPanel, c_void_p]
    lib.ruin_ui_dock.restype = RuinUiResponse
    lib.ruin_ui_dock_with.argtypes = [POINTER(RuinUi), RuinStr, POINTER(RuinString), POINTER(RuinDockOptions), RuinDockPanel, c_void_p]
    lib.ruin_ui_dock_with.restype = RuinUiResponse
    lib.ruin_ui_site.argtypes = [POINTER(RuinUi), RuinSite]
    lib.ruin_ui_site.restype = c_uint32
    lib.ruin_document_set_site.argtypes = [POINTER(RuinDocument), c_uint64, RuinSite]
    lib.ruin_document_set_site.restype = c_uint32
    lib.ruin_document_site.argtypes = [POINTER(RuinDocument), c_uint64, POINTER(c_uint32), POINTER(c_uint32)]
    lib.ruin_document_site.restype = RuinStr
    lib.ruin_document_set_value.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t]
    lib.ruin_document_set_value.restype = c_bool
    lib.ruin_document_attr.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t]
    lib.ruin_document_attr.restype = RuinStr
    lib.ruin_document_text_content.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_document_text_content.restype = RuinStr
    lib.ruin_document_set_theme.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_set_theme.restype = c_uint32
    lib.ruin_document_scroll_to.argtypes = [POINTER(RuinDocument), c_uint64, c_float, c_float]
    lib.ruin_document_scroll_to.restype = c_bool
    lib.ruin_document_scroll_offset.argtypes = [POINTER(RuinDocument), c_uint64, POINTER(c_float), POINTER(c_float)]
    lib.ruin_document_scroll_offset.restype = c_uint32
    lib.ruin_document_hit_test.argtypes = [POINTER(RuinDocument), c_float, c_float]
    lib.ruin_document_hit_test.restype = c_uint64
    lib.ruin_document_emit.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t, c_char_p, c_size_t]
    lib.ruin_document_emit.restype = c_bool
    lib.ruin_document_set_custom_state.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t, c_bool]
    lib.ruin_document_set_custom_state.restype = c_bool
    lib.ruin_document_has_custom_state.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t]
    lib.ruin_document_has_custom_state.restype = c_bool
    lib.ruin_document_custom_property.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t]
    lib.ruin_document_custom_property.restype = RuinStr
    lib.ruin_document_register_property.argtypes = [POINTER(RuinDocument), c_char_p, c_char_p, c_bool, c_char_p]
    lib.ruin_document_register_property.restype = c_uint32
    lib.ruin_document_define_element.argtypes = [POINTER(RuinDocument), c_char_p, c_char_p, c_char_p, c_uint32]
    lib.ruin_document_define_element.restype = c_uint32
    lib.ruin_document_is_defined.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_is_defined.restype = c_bool
    lib.ruin_model_new.argtypes = [POINTER(RuinDocument)]
    lib.ruin_model_new.restype = POINTER(RuinModel)
    lib.ruin_model_free.argtypes = [POINTER(RuinModel)]
    lib.ruin_model_free.restype = None
    lib.ruin_model_set.argtypes = [POINTER(RuinModel), RuinStr, RuinModelValue]
    lib.ruin_model_set.restype = c_uint32
    lib.ruin_model_get.argtypes = [POINTER(RuinModel), RuinStr, POINTER(RuinModelValue)]
    lib.ruin_model_get.restype = c_uint32
    lib.ruin_model_bind.argtypes = [POINTER(RuinModel), POINTER(RuinDocument), c_uint64]
    lib.ruin_model_bind.restype = c_uint32
    lib.ruin_model_flush.argtypes = [POINTER(RuinModel), POINTER(RuinDocument)]
    lib.ruin_model_flush.restype = c_uint32
    lib.ruin_model_take_events.argtypes = [POINTER(RuinModel), POINTER(RuinDocument)]
    lib.ruin_model_take_events.restype = c_uint32
    lib.ruin_model_locale_changed.argtypes = [POINTER(RuinModel)]
    lib.ruin_model_locale_changed.restype = c_uint32
    lib.ruin_model_problems.argtypes = [POINTER(RuinModel)]
    lib.ruin_model_problems.restype = RuinStr
    lib.ruin_model_function.argtypes = [POINTER(RuinModel), RuinStr, c_size_t, RuinFunction, c_void_p]
    lib.ruin_model_function.restype = c_uint32
    lib.ruin_model_function_changed.argtypes = [POINTER(RuinModel), RuinStr]
    lib.ruin_model_function_changed.restype = c_uint32
    lib.ruin_answer_set.argtypes = [POINTER(RuinAnswer), RuinModelValue]
    lib.ruin_answer_set.restype = c_uint32
    lib.ruin_answer_text.argtypes = [POINTER(RuinAnswer), c_char_p, c_size_t]
    lib.ruin_answer_text.restype = c_uint32
    lib.ruin_answer_fail.argtypes = [POINTER(RuinAnswer), c_char_p, c_size_t]
    lib.ruin_answer_fail.restype = c_uint32
    lib.ruin_model_handler.argtypes = [POINTER(RuinModel), RuinStr, c_size_t]
    lib.ruin_model_handler.restype = c_uint32
    lib.ruin_model_next_call.argtypes = [POINTER(RuinModel), POINTER(RuinCall)]
    lib.ruin_model_next_call.restype = c_bool
    lib.ruin_model_take_problems.argtypes = [POINTER(RuinModel)]
    lib.ruin_model_take_problems.restype = RuinStr
    lib.ruin_model_set_list.argtypes = [POINTER(RuinModel), RuinStr, POINTER(RuinStr), c_size_t, POINTER(RuinModelValue), c_size_t]
    lib.ruin_model_set_list.restype = c_uint32
    lib.ruin_model_set_list_value.argtypes = [POINTER(RuinModel), RuinStr, c_size_t, RuinStr, RuinModelValue]
    lib.ruin_model_set_list_value.restype = c_uint32
    lib.ruin_model_get_list_value.argtypes = [POINTER(RuinModel), RuinStr, c_size_t, RuinStr, POINTER(RuinModelValue)]
    lib.ruin_model_get_list_value.restype = c_uint32
    lib.ruin_model_list_len.argtypes = [POINTER(RuinModel), RuinStr]
    lib.ruin_model_list_len.restype = c_size_t
    lib.ruin_model_set_record.argtypes = [POINTER(RuinModel), RuinStr, POINTER(RuinStr), POINTER(RuinModelValue), c_size_t]
    lib.ruin_model_set_record.restype = c_uint32
    lib.ruin_model_set_translator.argtypes = [POINTER(RuinModel), RuinTranslate, c_void_p]
    lib.ruin_model_set_translator.restype = c_uint32
    lib.ruin_translation_write.argtypes = [POINTER(RuinTranslationOutput), c_char_p, c_size_t]
    lib.ruin_translation_write.restype = c_uint32
    lib.ruin_fx_line.argtypes = [POINTER(RuinFx), RuinFxPoint, RuinFxPoint, RuinFxStroke]
    lib.ruin_fx_line.restype = c_uint32
    lib.ruin_fx_polyline.argtypes = [POINTER(RuinFx), POINTER(RuinFxPoint), POINTER(c_float), c_size_t, c_bool, RuinFxStroke]
    lib.ruin_fx_polyline.restype = c_uint32
    lib.ruin_fx_disc.argtypes = [POINTER(RuinFx), RuinFxPoint, c_float, RuinFxPaint]
    lib.ruin_fx_disc.restype = c_uint32
    lib.ruin_fx_ring.argtypes = [POINTER(RuinFx), RuinFxPoint, c_float, RuinFxStroke]
    lib.ruin_fx_ring.restype = c_uint32
    lib.ruin_fx_arc.argtypes = [POINTER(RuinFx), RuinFxPoint, c_float, c_float, c_float, RuinFxStroke]
    lib.ruin_fx_arc.restype = c_uint32
    lib.ruin_fx_pie.argtypes = [POINTER(RuinFx), RuinFxPoint, c_float, c_float, c_float, RuinFxPaint]
    lib.ruin_fx_pie.restype = c_uint32
    lib.ruin_fx_rect.argtypes = [POINTER(RuinFx), RuinFxPoint, RuinFxPoint, c_float, RuinFxPaint]
    lib.ruin_fx_rect.restype = c_uint32
    lib.ruin_fx_rect_stroke.argtypes = [POINTER(RuinFx), RuinFxPoint, RuinFxPoint, c_float, RuinFxStroke]
    lib.ruin_fx_rect_stroke.restype = c_uint32
    lib.ruin_document_set_effect_input.argtypes = [POINTER(RuinDocument), c_uint64, RuinStr, RuinStr, c_uint32, RuinEffectValue]
    lib.ruin_document_set_effect_input.restype = c_uint32
    lib.ruin_document_clear_effect_input.argtypes = [POINTER(RuinDocument), c_uint64, RuinStr, RuinStr]
    lib.ruin_document_clear_effect_input.restype = c_uint32
    lib.ruin_document_register_effect.argtypes = [POINTER(RuinDocument), RuinStr, POINTER(RuinEffectParam), c_size_t, RuinEffectReach, RuinEffectPaint, RuinEffectRelease, c_void_p]
    lib.ruin_document_register_effect.restype = c_uint32
    lib.ruin_document_register_lightning.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_register_lightning.restype = c_uint32
    lib.ruin_document_unregister_effect.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_unregister_effect.restype = c_bool
    lib.ruin_layout_items_count.argtypes = [POINTER(RuinLayoutItems)]
    lib.ruin_layout_items_count.restype = c_size_t
    lib.ruin_layout_items_input.argtypes = [POINTER(RuinLayoutItems), c_size_t, POINTER(RuinEffectValue)]
    lib.ruin_layout_items_input.restype = c_uint32
    lib.ruin_layout_items_item_input.argtypes = [POINTER(RuinLayoutItems), c_size_t, c_size_t, POINTER(RuinEffectValue)]
    lib.ruin_layout_items_item_input.restype = c_uint32
    lib.ruin_layout_items_measure.argtypes = [POINTER(RuinLayoutItems), c_size_t, c_float, POINTER(RuinExtent)]
    lib.ruin_layout_items_measure.restype = c_uint32
    lib.ruin_layout_items_place.argtypes = [POINTER(RuinLayoutItems), c_size_t, c_float, c_float, c_float]
    lib.ruin_layout_items_place.restype = c_uint32
    lib.ruin_document_define_layout.argtypes = [POINTER(RuinDocument), RuinStr, POINTER(RuinEffectParam), c_size_t, POINTER(RuinEffectParam), c_size_t, RuinLayoutCallback, RuinLayoutRelease, c_void_p]
    lib.ruin_document_define_layout.restype = c_uint32
    lib.ruin_document_define_radial_layout.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_define_radial_layout.restype = c_uint32
    lib.ruin_document_remove_layout.argtypes = [POINTER(RuinDocument), c_char_p, c_size_t]
    lib.ruin_document_remove_layout.restype = c_bool
    lib.ruin_view3d_set_camera.argtypes = [POINTER(RuinDocument), c_uint64, RuinCamera]
    lib.ruin_view3d_set_camera.restype = c_uint32
    lib.ruin_view3d_fit.argtypes = [POINTER(RuinDocument), c_uint64, RuinFit3d]
    lib.ruin_view3d_fit.restype = c_uint32
    lib.ruin_view3d_fit_points.argtypes = [POINTER(RuinDocument), c_uint64, POINTER(RuinVec3), c_size_t, RuinFit3d]
    lib.ruin_view3d_fit_points.restype = c_uint32
    lib.ruin_view3d_camera.argtypes = [POINTER(RuinDocument), c_uint64, POINTER(RuinCamera)]
    lib.ruin_view3d_camera.restype = c_uint32
    lib.ruin_view3d_begin.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_view3d_begin.restype = c_uint32
    lib.ruin_view3d_style.argtypes = [POINTER(RuinDocument), RuinStyle3d]
    lib.ruin_view3d_style.restype = c_uint32
    lib.ruin_view3d_segment.argtypes = [POINTER(RuinDocument), RuinVec3, RuinVec3]
    lib.ruin_view3d_segment.restype = c_uint32
    lib.ruin_view3d_polyline.argtypes = [POINTER(RuinDocument), POINTER(RuinVec3), c_size_t, c_bool]
    lib.ruin_view3d_polyline.restype = c_uint32
    lib.ruin_view3d_round.argtypes = [POINTER(RuinDocument), RuinRound3d]
    lib.ruin_view3d_round.restype = c_uint32
    lib.ruin_view3d_grid.argtypes = [POINTER(RuinDocument), RuinVec3, RuinVec3, RuinVec3, c_uint16, c_uint16]
    lib.ruin_view3d_grid.restype = c_uint32
    lib.ruin_view3d_light.argtypes = [POINTER(RuinDocument), RuinVec3]
    lib.ruin_view3d_light.restype = c_uint32
    lib.ruin_view3d_sphere.argtypes = [POINTER(RuinDocument), RuinVec3, RuinLength3d]
    lib.ruin_view3d_sphere.restype = c_uint32
    lib.ruin_view3d_hidden_lines.argtypes = [POINTER(RuinDocument), c_float]
    lib.ruin_view3d_hidden_lines.restype = c_uint32
    lib.ruin_view3d_text.argtypes = [POINTER(RuinDocument), RuinVec3, c_char_p, c_size_t, RuinLength3d, RuinVec3, RuinVec3]
    lib.ruin_view3d_text.restype = c_uint32
    lib.ruin_view3d_capsule.argtypes = [POINTER(RuinDocument), RuinVec3, RuinVec3, RuinLength3d]
    lib.ruin_view3d_capsule.restype = c_uint32
    lib.ruin_view3d_block.argtypes = [POINTER(RuinDocument), RuinVec3, RuinVec3, RuinVec3, RuinVec3, c_float]
    lib.ruin_view3d_block.restype = c_uint32
    lib.ruin_view3d_arrow.argtypes = [POINTER(RuinDocument), RuinVec3, RuinVec3, RuinLength3d]
    lib.ruin_view3d_arrow.restype = c_uint32
    lib.ruin_view3d_end.argtypes = [POINTER(RuinDocument), POINTER(c_bool)]
    lib.ruin_view3d_end.restype = c_uint32
    lib.ruin_view3d_remove.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_view3d_remove.restype = c_uint32
    lib.ruin_view3d_pick.argtypes = [POINTER(RuinDocument), c_uint64, c_float, c_float, POINTER(c_uint64)]
    lib.ruin_view3d_pick.restype = c_uint32
    lib.ruin_view3d_pin.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, RuinVec3, c_float, c_float]
    lib.ruin_view3d_pin.restype = c_uint32
    lib.ruin_view3d_unpin.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_view3d_unpin.restype = c_uint32
    lib.ruin_scene_add.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, POINTER(RuinShape3d), POINTER(c_uint64)]
    lib.ruin_scene_add.restype = c_uint32
    lib.ruin_scene_set_shape.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, POINTER(RuinShape3d)]
    lib.ruin_scene_set_shape.restype = c_uint32
    lib.ruin_scene_remove.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64]
    lib.ruin_scene_remove.restype = c_uint32
    lib.ruin_scene_move.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_uint64]
    lib.ruin_scene_move.restype = c_uint32
    lib.ruin_scene_set_transform.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, RuinTransform3d]
    lib.ruin_scene_set_transform.restype = c_uint32
    lib.ruin_scene_set_property.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_uint32, c_char_p, c_size_t, c_char_p, c_size_t]
    lib.ruin_scene_set_property.restype = c_uint32
    lib.ruin_scene_set_material.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t, c_char_p, c_size_t, c_char_p, c_size_t]
    lib.ruin_scene_set_material.restype = c_uint32
    lib.ruin_scene_use_material.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_char_p, c_size_t]
    lib.ruin_scene_use_material.restype = c_uint32
    lib.ruin_scene_set_name.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_char_p, c_size_t]
    lib.ruin_scene_set_name.restype = c_uint32
    lib.ruin_scene_find.argtypes = [POINTER(RuinDocument), c_uint64, c_char_p, c_size_t, POINTER(c_uint64)]
    lib.ruin_scene_find.restype = c_uint32
    lib.ruin_scene_set_class.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_char_p, c_size_t, c_bool]
    lib.ruin_scene_set_class.restype = c_uint32
    lib.ruin_scene_set_light.argtypes = [POINTER(RuinDocument), c_uint64, RuinVec3]
    lib.ruin_scene_set_light.restype = c_uint32
    lib.ruin_scene_pick.argtypes = [POINTER(RuinDocument), c_uint64, c_float, c_float, POINTER(c_uint64)]
    lib.ruin_scene_pick.restype = c_uint32
    lib.ruin_scene_states.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, POINTER(c_uint32)]
    lib.ruin_scene_states.restype = c_uint32
    lib.ruin_scene_pin.argtypes = [POINTER(RuinDocument), c_uint64, c_uint64, c_uint64, RuinVec3, c_float, c_float]
    lib.ruin_scene_pin.restype = c_uint32
    lib.ruin_scene_clear.argtypes = [POINTER(RuinDocument), c_uint64]
    lib.ruin_scene_clear.restype = c_uint32
    lib.ruin_core_new.argtypes = [c_uint32]
    lib.ruin_core_new.restype = POINTER(RuinCore)
    lib.ruin_core_free.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_free.restype = None
    lib.ruin_core_update.argtypes = [POINTER(RuinCore), POINTER(RuinDocument)]
    lib.ruin_core_update.restype = c_uint32
    lib.ruin_core_capacity.argtypes = [POINTER(RuinCore), c_uint32]
    lib.ruin_core_capacity.restype = c_uint64
    lib.ruin_core_writes.argtypes = [POINTER(RuinCore), POINTER(c_size_t)]
    lib.ruin_core_writes.restype = POINTER(RuinBufferWrite)
    lib.ruin_core_atlas_size.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_atlas_size.restype = c_uint32
    lib.ruin_core_atlas_layers.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_atlas_layers.restype = c_uint32
    lib.ruin_core_atlas_writes.argtypes = [POINTER(RuinCore), POINTER(c_size_t)]
    lib.ruin_core_atlas_writes.restype = POINTER(RuinAtlasWrite)
    lib.ruin_core_image_atlas_size.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_image_atlas_size.restype = c_uint32
    lib.ruin_core_image_writes.argtypes = [POINTER(RuinCore), POINTER(c_size_t)]
    lib.ruin_core_image_writes.restype = POINTER(RuinAtlasWrite)
    lib.ruin_core_clear_writes.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_clear_writes.restype = c_uint32
    lib.ruin_core_is_prepared.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_is_prepared.restype = c_bool
    lib.ruin_core_targets.argtypes = [POINTER(RuinCore), POINTER(c_size_t)]
    lib.ruin_core_targets.restype = POINTER(RuinSize)
    lib.ruin_core_pass_count.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_pass_count.restype = c_uint32
    lib.ruin_core_pass.argtypes = [POINTER(RuinCore), c_uint32, POINTER(RuinPass)]
    lib.ruin_core_pass.restype = c_uint32
    lib.ruin_core_pass_items.argtypes = [POINTER(RuinCore), c_uint32, POINTER(c_size_t)]
    lib.ruin_core_pass_items.restype = POINTER(RuinPassItem)
    lib.ruin_core_pass_items_batched.argtypes = [POINTER(RuinCore), c_uint32, POINTER(c_size_t)]
    lib.ruin_core_pass_items_batched.restype = POINTER(RuinPassItem)
    lib.ruin_core_pass_items_bindless.argtypes = [POINTER(RuinCore), c_uint32, POINTER(c_size_t)]
    lib.ruin_core_pass_items_bindless.restype = POINTER(RuinPassItem)
    lib.ruin_core_pass_items_trimmed.argtypes = [POINTER(RuinCore), c_uint32, POINTER(c_size_t)]
    lib.ruin_core_pass_items_trimmed.restype = POINTER(RuinPassItem)
    lib.ruin_core_pass_trims.argtypes = [POINTER(RuinCore), c_uint32, POINTER(c_size_t)]
    lib.ruin_core_pass_trims.restype = POINTER(RuinTrim)
    lib.ruin_core_runs.argtypes = [POINTER(RuinCore), c_uint32, c_uint32, POINTER(c_size_t)]
    lib.ruin_core_runs.restype = POINTER(RuinRun)
    lib.ruin_core_instance_count.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_instance_count.restype = c_uint32
    lib.ruin_core_image_sources.argtypes = [POINTER(RuinCore), POINTER(c_size_t)]
    lib.ruin_core_image_sources.restype = POINTER(RuinImageSource)
    lib.ruin_core_texture_sources.argtypes = [POINTER(RuinCore), POINTER(c_size_t)]
    lib.ruin_core_texture_sources.restype = POINTER(RuinTextureSource)
    lib.ruin_core_host_place.argtypes = [POINTER(RuinCore), c_uint32, c_uint32, POINTER(RuinHostPlace)]
    lib.ruin_core_host_place.restype = c_uint32
    lib.ruin_core_effect_place.argtypes = [POINTER(RuinCore), c_uint32, c_uint32, POINTER(RuinEffectPlace)]
    lib.ruin_core_effect_place.restype = c_uint32
    lib.ruin_core_backdrop_copy.argtypes = [POINTER(RuinCore), c_uint32, c_uint32, POINTER(RuinBackdropCopy)]
    lib.ruin_core_backdrop_copy.restype = c_uint32
    lib.ruin_core_canvas.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_canvas.restype = RuinColor
    lib.ruin_core_set_view.argtypes = [POINTER(RuinCore), c_uint32, c_uint32, c_float, c_float]
    lib.ruin_core_set_view.restype = c_uint32
    lib.ruin_core_view.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_view.restype = RuinView
    lib.ruin_core_set_time.argtypes = [POINTER(RuinCore), c_double]
    lib.ruin_core_set_time.restype = c_uint32
    lib.ruin_core_set_atlas_budget.argtypes = [POINTER(RuinCore), c_uint64]
    lib.ruin_core_set_atlas_budget.restype = c_uint32
    lib.ruin_core_set_image_atlas_budget.argtypes = [POINTER(RuinCore), c_uint64]
    lib.ruin_core_set_image_atlas_budget.restype = c_uint32
    lib.ruin_core_set_layer_budget.argtypes = [POINTER(RuinCore), c_uint64]
    lib.ruin_core_set_layer_budget.restype = c_uint32
    lib.ruin_core_atlas_stats.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_atlas_stats.restype = RuinAtlasStats
    lib.ruin_core_image_atlas_stats.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_image_atlas_stats.restype = RuinAtlasStats
    lib.ruin_core_forget_glyphs.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_forget_glyphs.restype = c_uint32
    lib.ruin_core_uploaded.argtypes = [POINTER(RuinCore)]
    lib.ruin_core_uploaded.restype = c_uint64
    lib.ruin_frame_new.argtypes = []
    lib.ruin_frame_new.restype = POINTER(RuinFrame)
    lib.ruin_frame_free.argtypes = [POINTER(RuinFrame)]
    lib.ruin_frame_free.restype = None
    lib.ruin_frame_recorder_new.argtypes = []
    lib.ruin_frame_recorder_new.restype = POINTER(RuinFrameRecorder)
    lib.ruin_frame_recorder_free.argtypes = [POINTER(RuinFrameRecorder)]
    lib.ruin_frame_recorder_free.restype = None
    lib.ruin_frame_info.argtypes = [POINTER(RuinFrame), POINTER(RuinFrameInfo)]
    lib.ruin_frame_info.restype = c_uint32
    lib.ruin_document_record_frame.argtypes = [POINTER(RuinDocument), POINTER(RuinFrameRecorder), POINTER(RuinFrame), c_bool]
    lib.ruin_document_record_frame.restype = c_uint32
    lib.ruin_core_apply_frame.argtypes = [POINTER(RuinCore), POINTER(RuinFrame)]
    lib.ruin_core_apply_frame.restype = c_uint32
    lib.ruin_shader_wgsl.argtypes = []
    lib.ruin_shader_wgsl.restype = RuinStr
    lib.ruin_shader_wgsl_core.argtypes = []
    lib.ruin_shader_wgsl_core.restype = RuinStr
    lib.ruin_shader_hlsl.argtypes = []
    lib.ruin_shader_hlsl.restype = RuinStr
    lib.ruin_shader_hlsl_bindings.argtypes = []
    lib.ruin_shader_hlsl_bindings.restype = RuinStr
    lib.ruin_fx_shader_wgsl.argtypes = []
    lib.ruin_fx_shader_wgsl.restype = RuinStr
    lib.ruin_fx_shader_wgsl_core.argtypes = []
    lib.ruin_fx_shader_wgsl_core.restype = RuinStr
    lib.ruin_fx_shader_hlsl.argtypes = []
    lib.ruin_fx_shader_hlsl.restype = RuinStr
    lib.ruin_fx_shader_hlsl_bindings.argtypes = []
    lib.ruin_fx_shader_hlsl_bindings.restype = RuinStr
    return lib
