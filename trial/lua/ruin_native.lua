-- Ruin's C API for LuaJIT. Written by generate.py from ruin.abi.json.
local ffi = require 'ffi'
ffi.cdef [[
typedef char ruin_unused;
typedef struct RuinStr RuinStr;
typedef struct RuinInstance RuinInstance;
typedef struct RuinCold RuinCold;
typedef struct RuinTrack RuinTrack;
typedef struct RuinClip RuinClip;
typedef struct RuinXform RuinXform;
typedef struct RuinStop RuinStop;
typedef struct RuinGlobals RuinGlobals;
typedef struct RuinFxInstance RuinFxInstance;
typedef struct RuinFxGlobals RuinFxGlobals;
typedef struct RuinPassItem RuinPassItem;
typedef struct RuinTrim RuinTrim;
typedef struct RuinRun RuinRun;
typedef struct RuinImageSource RuinImageSource;
typedef struct RuinTextureSource RuinTextureSource;
typedef struct RuinDocument RuinDocument;
typedef struct RuinResponse RuinResponse;
typedef struct RuinRect RuinRect;
typedef struct RuinImage RuinImage;
typedef struct RuinPointerEvent RuinPointerEvent;
typedef struct RuinDragItem RuinDragItem;
typedef struct RuinUpdateTimings RuinUpdateTimings;
typedef struct RuinMediaPreferences RuinMediaPreferences;
typedef struct RuinMediaInput RuinMediaInput;
typedef struct RuinMediaScreen RuinMediaScreen;
typedef struct RuinEdgeInsets RuinEdgeInsets;
typedef struct RuinEnvVariables RuinEnvVariables;
typedef struct RuinJobs RuinJobs;
typedef struct RuinAttr RuinAttr;
typedef struct RuinClass RuinClass;
typedef struct RuinFocusDomain RuinFocusDomain;
typedef struct RuinEvent RuinEvent;
typedef struct RuinTransitionEvent RuinTransitionEvent;
typedef struct RuinAnimationEvent RuinAnimationEvent;
typedef struct RuinCue RuinCue;
typedef struct RuinInputHints RuinInputHints;
typedef struct RuinTextInput RuinTextInput;
typedef struct RuinString RuinString;
typedef struct RuinIm RuinIm;
typedef struct RuinUi RuinUi;
typedef struct RuinUiResponse RuinUiResponse;
typedef struct RuinPropsView RuinPropsView;
typedef struct RuinProp RuinProp;
typedef struct RuinSpinSpec RuinSpinSpec;
typedef struct RuinDragSpec RuinDragSpec;
typedef struct RuinColumn RuinColumn;
typedef struct RuinSort RuinSort;
typedef struct RuinLogLine RuinLogLine;
typedef struct RuinDockPanelOptions RuinDockPanelOptions;
typedef struct RuinDockOptions RuinDockOptions;
typedef struct RuinSite RuinSite;
typedef struct RuinModelValue RuinModelValue;
typedef struct RuinModel RuinModel;
typedef struct RuinCall RuinCall;
typedef struct RuinAnswer RuinAnswer;
typedef struct RuinTranslationArg RuinTranslationArg;
typedef struct RuinTranslation RuinTranslation;
typedef struct RuinTranslationOutput RuinTranslationOutput;
typedef struct RuinFx RuinFx;
typedef struct RuinFxPoint RuinFxPoint;
typedef struct RuinFxPaint RuinFxPaint;
typedef struct RuinFxStroke RuinFxStroke;
typedef struct RuinEffectValue RuinEffectValue;
typedef struct RuinEffectParam RuinEffectParam;
typedef struct RuinEffectFrame RuinEffectFrame;
typedef struct RuinExtent RuinExtent;
typedef struct RuinLayoutRoom RuinLayoutRoom;
typedef struct RuinLayoutItems RuinLayoutItems;
typedef struct RuinVec3 RuinVec3;
typedef struct RuinLength3d RuinLength3d;
typedef struct RuinCamera RuinCamera;
typedef struct RuinFit3d RuinFit3d;
typedef struct RuinStyle3d RuinStyle3d;
typedef struct RuinRound3d RuinRound3d;
typedef struct RuinShape3d RuinShape3d;
typedef struct RuinTransform3d RuinTransform3d;
typedef struct RuinCore RuinCore;
typedef struct RuinSize RuinSize;
typedef struct RuinBufferWrite RuinBufferWrite;
typedef struct RuinAtlasWrite RuinAtlasWrite;
typedef struct RuinPass RuinPass;
typedef struct RuinHostPlace RuinHostPlace;
typedef struct RuinEffectPlace RuinEffectPlace;
typedef struct RuinBackdropCopy RuinBackdropCopy;
typedef struct RuinColor RuinColor;
typedef struct RuinView RuinView;
typedef struct RuinAtlasStats RuinAtlasStats;
typedef struct RuinFrame RuinFrame;
typedef struct RuinFrameRecorder RuinFrameRecorder;
typedef struct RuinFrameInfo RuinFrameInfo;
typedef uint32_t RuinStatus;
typedef uint32_t RuinBuffer;
typedef uint64_t RuinNode;
typedef uint32_t RuinDamage;
typedef uint32_t RuinColorScheme;
typedef uint32_t RuinContrast;
typedef uint32_t RuinPointerAccuracy;
typedef uint32_t RuinDisplayMode;
typedef uint32_t RuinUpdateRate;
typedef uint64_t RuinTemplate;
struct RuinStr { const char *ptr; size_t len; };
struct RuinInstance { float rect[4]; uint32_t kind; uint32_t clip; uint32_t transform; uint32_t more; };
struct RuinCold { float radii[4]; float aux0[4]; uint32_t aux1[4]; float param; uint32_t stops; uint32_t tracks; uint32_t flags; };
struct RuinTrack { uint32_t head[4]; float ease[4]; uint32_t from[4]; uint32_t to[4]; uint32_t extra_from[4]; uint32_t extra_to[4]; uint32_t reserved[8]; };
struct RuinClip { float rect[4]; float radii[4]; float bounds[4]; uint32_t parent; uint32_t xform; uint32_t alpha; uint32_t flags; };
struct RuinXform { float m[4]; float t[4]; float im[4]; float it[4]; };
struct RuinStop { float offset; uint32_t color; };
struct RuinGlobals { float size[2]; float origin[2]; uint32_t tracks; uint32_t pad[3]; };
struct RuinFxInstance { uint32_t u[4]; float ab[4]; float pn[4]; float rg[4]; float dash[4]; };
struct RuinFxGlobals { float size[2]; float offset[2]; float scale; float pad[3]; };
struct RuinPassItem { uint32_t kind; uint32_t pass; uint32_t mask_pass; uint32_t index; uint32_t first; uint32_t end; uint64_t texture; };
struct RuinTrim { uint32_t instance; uint32_t origin[2]; uint32_t size[2]; };
struct RuinRun { uint32_t first; uint32_t end; uint32_t shading; };
struct RuinImageSource { uint64_t texture; uint32_t instance; uint32_t reserved; };
struct RuinTextureSource { uint64_t texture; uint32_t instance; uint32_t pass; };
struct RuinResponse { bool taken; uint32_t outcome; RuinNode node; float unscrolled_x; float unscrolled_y; };
struct RuinRect { float x; float y; float width; float height; };
struct RuinImage { uint32_t width; uint32_t height; uint8_t *pixels; size_t len; };
struct RuinPointerEvent { uint32_t phase; uint32_t kind; uint32_t button; uint64_t id; float x; float y; float pressure; double time; };
struct RuinDragItem { uint32_t kind; const char *mime; size_t mime_len; const char *name; size_t name_len; const char *path; size_t path_len; const char *value; size_t value_len; };
struct RuinUpdateTimings { uint64_t style; uint64_t animate; uint64_t layout; uint64_t paint; uint64_t other; uint64_t total; };
struct RuinMediaPreferences { RuinColorScheme color_scheme; bool reduced_motion; RuinContrast contrast; bool forced_colors; };
struct RuinMediaInput { RuinPointerAccuracy pointer; bool hover; bool any_coarse; bool any_fine; bool any_hover; };
struct RuinMediaScreen { RuinDisplayMode display_mode; float width; float height; };
struct RuinEdgeInsets { float top; float right; float bottom; float left; };
struct RuinEnvVariables { RuinEdgeInsets safe_area_inset; RuinEdgeInsets safe_area_max_inset; bool has_titlebar_area; RuinRect titlebar_area; RuinRect keyboard; float text_scale; };
typedef RuinStatus (*RuinJobTask)(void *task_data, size_t index);
typedef RuinStatus (*RuinJobsRun)(void *data, size_t count, RuinJobTask task, void *task_data);
typedef void (*RuinJobsRelease)(void *data);
struct RuinAttr { const char *name; size_t name_len; const char *value; size_t value_len; };
struct RuinClass { uint64_t document; uint64_t value; };
struct RuinEvent { RuinNode node; uint32_t kind; uint32_t user; float x; float y; uint32_t dropped; uint32_t key; uint32_t shift; uint32_t keyboard; const char *text; size_t text_len; double time; float dx; float dy; uint64_t scene_node; uint32_t scene_event; const char *name; size_t name_len; };
struct RuinTransitionEvent { RuinNode node; uint32_t kind; float elapsed; const char *property; size_t property_len; uint32_t pseudo; };
struct RuinAnimationEvent { RuinNode node; uint32_t kind; float elapsed; const char *name; size_t name_len; uint32_t pseudo; };
struct RuinCue { RuinNode node; uint32_t user; uint32_t kind; uint32_t toward; uint32_t reserved; };
struct RuinInputHints { uint32_t mode; uint32_t enter; uint32_t capitalize; bool autocorrect; bool multiline; bool secret; };
struct RuinTextInput { RuinNode field; RuinRect rect; RuinRect caret; RuinInputHints hints; };
typedef void (*RuinBuild)(RuinUi *ui, void *data);
struct RuinUiResponse { RuinNode node; bool clicked; bool changed; bool hovered; bool held; bool submitted; };
struct RuinPropsView { float split; bool modified_only; RuinString *filter; };
struct RuinProp { RuinStr name; RuinStr tip; bool *when; bool has_default; bool modified; bool disabled; bool mixed; };
struct RuinSpinSpec { double step; double min; double max; uint32_t decimals; };
struct RuinDragSpec { double speed; double min; double max; uint32_t decimals; };
struct RuinColumn { RuinStr name; float width; bool sortable; };
struct RuinSort { size_t column; bool descending; };
typedef void (*RuinCellBuild)(RuinUi *ui, size_t row, size_t column, void *data);
struct RuinLogLine { uint32_t level; RuinStr text; };
typedef void (*RuinDockPanel)(RuinUi *ui, RuinStr name, void *data);
typedef void (*RuinDockTabMenu)(RuinUi *ui, RuinStr name, void *data);
typedef bool (*RuinDockMayClose)(RuinStr name, void *data);
struct RuinDockPanelOptions { RuinStr name; uint32_t flags; RuinStr groups; };
struct RuinDockOptions { RuinDockPanelOptions defaults; const RuinDockPanelOptions *panels; size_t panel_count; bool locked; bool no_tab_menu; uint32_t hidden_actions; RuinDockTabMenu tab_menu; RuinDockMayClose may_close; };
struct RuinSite { const char *file; uint32_t line; uint32_t column; const char *function; };
struct RuinModelValue { uint32_t kind; bool boolean; double number; RuinStr text; };
struct RuinCall { RuinStr name; const RuinModelValue *args; size_t arg_count; };
typedef void (*RuinFunction)(const RuinCall *call, RuinAnswer *answer, void *data);
struct RuinTranslationArg { RuinStr name; RuinModelValue value; };
struct RuinTranslation { RuinStr key; RuinStr attribute; const RuinTranslationArg *args; size_t arg_count; };
typedef bool (*RuinTranslate)(const RuinTranslation *request, RuinTranslationOutput *output, void *data);
struct RuinFxPoint { float x; float y; };
struct RuinFxPaint { uint32_t color; uint32_t end_color; float glow_radius; float glow_strength; float feather; bool gradient; bool additive; };
struct RuinFxStroke { RuinFxPaint paint; float width; uint32_t cap; float dash_on; float dash_off; float dash_phase; };
struct RuinEffectValue { float number; uint32_t color; };
struct RuinEffectParam { RuinStr name; uint32_t kind; RuinEffectValue default_value; };
struct RuinEffectFrame { RuinRect rect; float radii[4]; double time; uint32_t seed; const RuinEffectValue *inputs; size_t input_count; };
typedef float (*RuinEffectReach)(const RuinEffectValue *inputs, size_t count, void *data);
typedef RuinStatus (*RuinEffectPaint)(RuinFx *fx, const RuinEffectFrame *frame, void *data);
typedef void (*RuinEffectRelease)(void *data);
struct RuinExtent { float width; float height; };
struct RuinLayoutRoom { float width; float height; float available_width; float available_height; uint32_t available_width_kind; uint32_t available_height_kind; };
typedef RuinStatus (*RuinLayoutCallback)(RuinLayoutItems *items, const RuinLayoutRoom *room, RuinExtent *out, void *data);
typedef void (*RuinLayoutRelease)(void *data);
struct RuinVec3 { float x; float y; float z; };
struct RuinLength3d { float value; uint32_t unit; };
struct RuinCamera { RuinVec3 eye; RuinVec3 target; RuinVec3 up; float fov_deg; float near; };
struct RuinFit3d { uint32_t kind; RuinVec3 center; float radius; RuinVec3 size; uint64_t node; RuinLength3d margin; bool steady; float zoom; };
struct RuinStyle3d { bool fill_on; uint32_t fill; bool stroke_on; uint32_t stroke; RuinLength3d width; RuinLength3d dash_on; RuinLength3d dash_off; uint32_t cap; uint32_t join; uint64_t pick; };
struct RuinRound3d { uint32_t kind; RuinVec3 center; RuinLength3d radius; float from_deg; float sweep_deg; uint32_t orient; RuinVec3 normal; };
struct RuinShape3d { uint32_t kind; RuinVec3 a; RuinVec3 b; RuinVec3 c; RuinLength3d size; float from_deg; float sweep_deg; uint32_t orient; RuinVec3 normal; RuinVec3 across; RuinVec3 up; float taper; uint16_t cells_u; uint16_t cells_v; const RuinVec3 *points; size_t count; const char *text; size_t text_len; };
struct RuinTransform3d { RuinVec3 translate; float rotate[4]; RuinVec3 scale; };
struct RuinSize { uint32_t width; uint32_t height; };
struct RuinBufferWrite { RuinBuffer buffer; uint64_t offset; const uint8_t *data; size_t len; };
struct RuinAtlasWrite { uint32_t x; uint32_t y; uint32_t width; uint32_t height; uint32_t layer; const uint8_t *pixels; size_t len; };
struct RuinPass { int32_t bounds[4]; uint32_t offset[2]; uint32_t size[2]; float frame_origin[2]; uint32_t frame_size[2]; uint32_t target; uint32_t composited; uint32_t item_count; uint32_t globals_offset; };
struct RuinHostPlace { RuinNode node; uint32_t visible; uint32_t target_size[2]; float origin[2]; float rect[4]; float radii[4]; uint32_t scissor[4]; uint32_t target; };
struct RuinEffectPlace { uint32_t visible; uint32_t first; uint32_t end; uint32_t globals_offset; uint32_t scissor[4]; };
struct RuinBackdropCopy { uint32_t src[4]; uint32_t pass; uint32_t dst[2]; uint32_t covers; uint32_t first_pass; uint32_t end_pass; };
struct RuinColor { float r; float g; float b; float a; };
struct RuinView { uint32_t width; uint32_t height; float x; float y; };
struct RuinAtlasStats { uint32_t size; uint32_t limit; uint32_t layers; uint32_t max_layers; uint32_t pages; uint32_t used_pages; uint64_t masks; uint64_t evicted_pages; uint64_t clears; };
struct RuinFrameInfo { uint64_t stream; uint64_t sequence; uint64_t document; uint64_t update; uint32_t width; uint32_t height; float scale; RuinDamage damage; };
uint32_t ruin_abi_version(void);
RuinStr ruin_version(void);
RuinStr ruin_last_error(void);
RuinStatus ruin_last_status(void);
RuinDocument * ruin_document_from_html(const char *html, size_t len);
RuinDocument * ruin_document_open(const char *path, size_t len);
RuinStatus ruin_document_keep_state_from(RuinDocument *doc, RuinDocument *old);
void ruin_document_free(RuinDocument *doc);
RuinStatus ruin_document_set_stylesheet(RuinDocument *doc, const char *name, size_t name_len, const char *css, size_t css_len);
RuinStatus ruin_document_set_stylesheet_origin(RuinDocument *doc, const char *name, size_t name_len, const char *css, size_t css_len, uint32_t origin);
RuinStatus ruin_document_load_image(RuinDocument *doc, const char *src, size_t src_len, const uint8_t *bytes, size_t len);
RuinStatus ruin_document_set_image_rgba(RuinDocument *doc, const char *src, size_t src_len, uint32_t width, uint32_t height, const uint8_t *pixels);
RuinStatus ruin_document_remove_image(RuinDocument *doc, const char *src, size_t src_len);
RuinStatus ruin_document_set_time(RuinDocument *doc, double seconds);
bool ruin_document_is_animating(RuinDocument *doc);
RuinDamage ruin_document_update(RuinDocument *doc, uint32_t width, uint32_t height, float scale);
RuinStatus ruin_document_page_size(RuinDocument *doc, float *width, float *height);
RuinNode ruin_document_element(RuinDocument *doc, const char *id, size_t len);
RuinStatus ruin_document_set_text(RuinDocument *doc, RuinNode node, const char *text, size_t len);
RuinStatus ruin_document_set_class(RuinDocument *doc, RuinNode node, const char *name, size_t len, bool on);
RuinStatus ruin_document_set_attr(RuinDocument *doc, RuinNode node, const char *name, size_t name_len, const char *value, size_t value_len);
RuinStr ruin_document_value(RuinDocument *doc, RuinNode node);
RuinStatus ruin_document_element_rect(RuinDocument *doc, RuinNode node, RuinRect *out);
RuinStr ruin_document_copied(RuinDocument *doc);
RuinStr ruin_document_diagnostics(RuinDocument *doc);
RuinStatus ruin_document_render_cpu(RuinDocument *doc, RuinImage *out);
RuinStatus ruin_document_render_cpu_over(RuinDocument *doc, uint32_t background, RuinImage *out);
void ruin_image_free(RuinImage *image);
RuinStatus ruin_document_set_image_texture(RuinDocument *doc, RuinStr src, uint32_t width, uint32_t height, uint64_t texture, const uint8_t *reference, size_t reference_len);
RuinStatus ruin_document_set_input_user(RuinDocument *doc, uint32_t user);
RuinResponse ruin_document_pointer_move(RuinDocument *doc, float x, float y);
RuinResponse ruin_document_pointer_down(RuinDocument *doc, float x, float y, uint32_t button);
RuinResponse ruin_document_pointer_up(RuinDocument *doc, float x, float y, uint32_t button);
RuinResponse ruin_document_pointer_leave(RuinDocument *doc);
RuinResponse ruin_document_pointer_event(RuinDocument *doc, const RuinPointerEvent *event);
RuinResponse ruin_document_wheel(RuinDocument *doc, float dx, float dy);
RuinResponse ruin_document_wheel_lines(RuinDocument *doc, float dx, float dy);
RuinResponse ruin_document_key(RuinDocument *doc, const char *key, size_t key_len, const char *code, size_t code_len, bool down, bool repeat, uint32_t mods);
RuinResponse ruin_document_text(RuinDocument *doc, const char *text, size_t len);
RuinResponse ruin_document_blur(RuinDocument *doc);
RuinResponse ruin_document_pad_button(RuinDocument *doc, uint32_t index, bool down);
RuinResponse ruin_document_pad_axis(RuinDocument *doc, uint32_t index, float value);
bool ruin_inspector_available(void);
RuinStatus ruin_document_enable_inspector(RuinDocument *doc, bool enabled);
RuinDocument * ruin_document_inspector(RuinDocument *doc);
RuinNode ruin_document_inspected_node(RuinDocument *doc);
RuinStr ruin_document_inspector_take_source(RuinDocument *doc, uint32_t *line, uint32_t *column);
RuinResponse ruin_document_drag(RuinDocument *doc, uint32_t phase, float x, float y, const RuinDragItem *items, size_t count);
size_t ruin_document_dropped_count(RuinDocument *doc);
bool ruin_document_dropped_item(RuinDocument *doc, size_t index, RuinDragItem *item);
RuinStatus ruin_document_set_screen_density(RuinDocument *doc, float css_px_per_inch, uint32_t source);
float ruin_document_screen_density(RuinDocument *doc, uint32_t *source);
RuinStatus ruin_document_set_input_distances(RuinDocument *doc, float drag, float touch_slop, float multi_click);
RuinStatus ruin_document_set_touch_adjustment(RuinDocument *doc, bool on);
bool ruin_document_touch_adjustment(RuinDocument *doc);
float ruin_document_inches(RuinDocument *doc, float inches);
bool ruin_edid_size_mm(const uint8_t *edid, size_t len, float *mm);
RuinStatus ruin_document_set_update_timing(RuinDocument *doc, bool on);
bool ruin_document_update_timing(RuinDocument *doc);
RuinStatus ruin_document_update_timings(RuinDocument *doc, RuinUpdateTimings *out);
RuinStatus ruin_document_capture_next_frame(RuinDocument *doc);
RuinStatus ruin_document_save_frame_capture(RuinDocument *doc, const char *path, size_t len);
RuinStatus ruin_document_show_perf_overlay(RuinDocument *doc, bool shown);
bool ruin_document_perf_overlay_shown(RuinDocument *doc);
RuinStatus ruin_document_set_perf_overlay_key(RuinDocument *doc, const char *key, size_t len);
RuinStatus ruin_document_set_perf_overlay_budget(RuinDocument *doc, double seconds);
RuinDocument * ruin_document_perf_overlay(RuinDocument *doc);
RuinStatus ruin_document_save_perf_overlay(RuinDocument *doc, const char *path, size_t len);
RuinStatus ruin_document_set_media_preferences(RuinDocument *doc, RuinMediaPreferences preferences);
RuinMediaPreferences ruin_document_media_preferences(RuinDocument *doc);
RuinStatus ruin_document_set_system_accent(RuinDocument *doc, uint32_t light, uint32_t dark);
RuinStatus ruin_document_set_media_input(RuinDocument *doc, RuinMediaInput input);
RuinMediaInput ruin_document_media_input(RuinDocument *doc);
RuinStatus ruin_document_set_media_resolution(RuinDocument *doc, float dppx);
float ruin_document_media_resolution(RuinDocument *doc);
RuinStatus ruin_document_set_media_screen(RuinDocument *doc, RuinMediaScreen screen);
RuinMediaScreen ruin_document_media_screen(RuinDocument *doc);
RuinStatus ruin_document_set_screen_kind(RuinDocument *doc, RuinUpdateRate update, bool round);
RuinStatus ruin_document_set_env_variables(RuinDocument *doc, RuinEnvVariables variables);
RuinEnvVariables ruin_document_env_variables(RuinDocument *doc);
RuinStatus ruin_document_load_animation(RuinDocument *doc, const char *src, size_t src_len, const char *json, size_t json_len);
RuinStatus ruin_document_lottie_play(RuinDocument *doc, RuinNode node);
RuinStatus ruin_document_lottie_pause(RuinDocument *doc, RuinNode node);
RuinStatus ruin_document_lottie_seek(RuinDocument *doc, RuinNode node, float frame);
RuinStatus ruin_document_lottie_set_speed(RuinDocument *doc, RuinNode node, double speed);
RuinStatus ruin_document_lottie_play_segment(RuinDocument *doc, RuinNode node, float from, float to);
RuinStatus ruin_document_lottie_play_all(RuinDocument *doc, RuinNode node);
RuinStatus ruin_document_lottie_play_marker(RuinDocument *doc, RuinNode node, const char *name, size_t len);
float ruin_document_lottie_frame(RuinDocument *doc, RuinNode node);
RuinJobs * ruin_jobs_new(size_t threads, RuinJobsRun run, RuinJobsRelease release, void *data);
RuinJobs * ruin_jobs_serial(void);
void ruin_jobs_free(RuinJobs *jobs);
size_t ruin_jobs_threads(const RuinJobs *jobs);
RuinStatus ruin_document_set_jobs(RuinDocument *doc, const RuinJobs *jobs);
size_t ruin_document_jobs_threads(RuinDocument *doc);
RuinNode ruin_document_body(RuinDocument *doc);
RuinNode ruin_document_create_element(RuinDocument *doc, RuinNode parent, RuinNode before, const char *tag, size_t len, const RuinAttr *attrs, size_t count);
RuinNode ruin_document_create_text(RuinDocument *doc, RuinNode parent, RuinNode before, const char *text, size_t len);
RuinStatus ruin_document_insert_html(RuinDocument *doc, RuinNode parent, RuinNode before, const char *html, size_t len, RuinNode *out, size_t cap, size_t *count);
RuinStatus ruin_document_move(RuinDocument *doc, RuinNode node, RuinNode parent, RuinNode before);
RuinStatus ruin_document_remove(RuinDocument *doc, RuinNode node);
RuinNode ruin_document_insert_clone(RuinDocument *doc, RuinNode node, RuinNode parent, RuinNode before);
RuinTemplate ruin_document_template(RuinDocument *doc, const char *html, size_t len);
RuinNode ruin_document_insert_template(RuinDocument *doc, RuinTemplate source, RuinNode parent, RuinNode before);
RuinStatus ruin_document_drop_template(RuinDocument *doc, RuinTemplate source);
RuinNode ruin_document_parent(RuinDocument *doc, RuinNode node);
RuinNode ruin_document_first_child(RuinDocument *doc, RuinNode node);
RuinNode ruin_document_next_sibling(RuinDocument *doc, RuinNode node);
RuinStr ruin_document_tag(RuinDocument *doc, RuinNode node);
RuinClass ruin_document_class(RuinDocument *doc, const char *name, size_t len);
RuinStatus ruin_document_set_class_id(RuinDocument *doc, RuinNode node, RuinClass class_id, bool on);
RuinStatus ruin_document_has_class_id(RuinDocument *doc, RuinNode node, RuinClass class_id, bool *out_present);
RuinStr ruin_document_class_name(RuinDocument *doc, RuinClass class_id);
int32_t ruin_document_checked(RuinDocument *doc, RuinNode node);
bool ruin_document_set_checked(RuinDocument *doc, RuinNode node, bool checked);
RuinNode ruin_document_selected_option(RuinDocument *doc, RuinNode node);
bool ruin_document_select_option(RuinDocument *doc, RuinNode option);
int32_t ruin_document_option_selected(RuinDocument *doc, RuinNode option);
bool ruin_document_set_option_selected(RuinDocument *doc, RuinNode option, bool selected);
int32_t ruin_document_is_open(RuinDocument *doc, RuinNode node);
int32_t ruin_document_indeterminate(RuinDocument *doc, RuinNode node);
bool ruin_document_set_indeterminate(RuinDocument *doc, RuinNode node, bool on);
RuinNode ruin_document_target(RuinDocument *doc);
bool ruin_document_set_target(RuinDocument *doc, RuinNode node);
RuinFocusDomain * ruin_focus_domain_new(void);
void ruin_focus_domain_free(RuinFocusDomain *domain);
bool ruin_focus_domain_is_focused(const RuinFocusDomain *domain, uint32_t user);
RuinStatus ruin_document_join_focus_domain(RuinDocument *doc, const RuinFocusDomain *domain);
RuinNode ruin_document_focused(RuinDocument *doc, uint32_t user);
bool ruin_document_focus(RuinDocument *doc, uint32_t user, RuinNode node);
size_t ruin_document_transition_event_count(RuinDocument *doc);
bool ruin_document_transition_event(RuinDocument *doc, size_t index, RuinTransitionEvent *out);
RuinStatus ruin_document_set_event_log(RuinDocument *doc, bool on);
size_t ruin_document_event_count(RuinDocument *doc);
bool ruin_document_event(RuinDocument *doc, size_t index, RuinEvent *out);
RuinStatus ruin_document_fraction_in(RuinDocument *doc, RuinNode node, float x, float y, float *across, float *down);
size_t ruin_document_animation_event_count(RuinDocument *doc);
bool ruin_document_animation_event(RuinDocument *doc, size_t index, RuinAnimationEvent *out);
RuinStatus ruin_document_set_cues(RuinDocument *doc, bool on);
bool ruin_document_take_cue(RuinDocument *doc, RuinCue *out);
bool ruin_document_restart_animations(RuinDocument *doc, RuinNode node);
bool ruin_document_input_hints(RuinDocument *doc, uint32_t user, RuinInputHints *out);
bool ruin_document_input_hints_of(RuinDocument *doc, RuinNode node, RuinInputHints *out);
RuinStatus ruin_document_set_input_hints(RuinDocument *doc, RuinNode node, const RuinInputHints *hints);
RuinStatus ruin_document_set_keyboard_mode(RuinDocument *doc, uint32_t user, uint32_t mode);
uint32_t ruin_document_keyboard_mode(RuinDocument *doc, uint32_t user);
RuinStatus ruin_document_set_player_input(RuinDocument *doc, uint32_t mode);
uint32_t ruin_document_player_input(RuinDocument *doc);
uint32_t ruin_document_acting_as(RuinDocument *doc, uint32_t user);
RuinStatus ruin_document_set_acting_as(RuinDocument *doc, uint32_t user, uint32_t player);
uint32_t ruin_document_player_of(RuinDocument *doc, RuinNode node);
RuinStatus ruin_document_load_font(RuinDocument *doc, const char *src, size_t src_len, const uint8_t *bytes, size_t len);
RuinStatus ruin_document_add_font(RuinDocument *doc, const char *family, size_t family_len, const uint8_t *data, size_t data_len, uint16_t weight, uint16_t max_weight, bool italic);
RuinStatus ruin_document_set_system_fonts(RuinDocument *doc, bool on);
RuinResponse ruin_document_compose(RuinDocument *doc, const char *text, size_t len, size_t cursor_start, size_t cursor_end);
bool ruin_document_text_input(RuinDocument *doc, RuinTextInput *out);
RuinResponse ruin_document_commit_text(RuinDocument *doc, const char *value, size_t len, bool submit);
RuinStr ruin_document_cursor(RuinDocument *doc);
RuinStr ruin_key_name_glfw(int32_t key);
RuinStr ruin_key_name_sdl(uint32_t key);
RuinStr ruin_key_name_win32(uint32_t vk);
float ruin_screen_density_for_window(void *window, uint32_t *source);
RuinString * ruin_string_new(const char *text, size_t len);
void ruin_string_free(RuinString *text);
RuinStatus ruin_string_set(RuinString *text, const char *value, size_t len);
RuinStr ruin_string_get(RuinString *text);
RuinIm * ruin_im_new(RuinDocument *doc, RuinNode root);
void ruin_im_free(RuinIm *im);
RuinStatus ruin_im_frame(RuinIm *im, RuinDocument *doc, RuinBuild build, void *data);
RuinStr ruin_im_problems(RuinIm *im);
RuinStatus ruin_ui_props_view(RuinUi *ui, RuinPropsView *view, RuinBuild build, void *data);
RuinUiResponse ruin_ui_props_bar(RuinUi *ui, RuinPropsView *view);
RuinStatus ruin_ui_prop_row(RuinUi *ui, const RuinProp *prop, RuinBuild build, void *data, bool *reset);
RuinStatus ruin_ui_prop_node(RuinUi *ui, const RuinProp *prop, RuinBuild value, RuinBuild rows, void *data, bool *reset);
RuinStatus ruin_ui_prop_wide(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_prop_group_closed(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinSpinSpec ruin_ui_spin_defaults(void);
RuinUiResponse ruin_ui_spin(RuinUi *ui, RuinStr label, double *number, RuinSpinSpec spec);
RuinDragSpec ruin_ui_drag_defaults(void);
RuinUiResponse ruin_ui_text(RuinUi *ui, RuinStr text);
RuinUiResponse ruin_ui_button(RuinUi *ui, RuinStr text);
RuinUiResponse ruin_ui_html(RuinUi *ui, RuinStr text);
RuinUiResponse ruin_ui_checkbox(RuinUi *ui, RuinStr label, bool *current);
RuinUiResponse ruin_ui_toggle(RuinUi *ui, RuinStr label, bool *current);
RuinUiResponse ruin_ui_radio(RuinUi *ui, RuinStr label, int32_t *current, int32_t choice);
RuinUiResponse ruin_ui_slider(RuinUi *ui, RuinStr label, float *current, float min, float max);
RuinUiResponse ruin_ui_progress(RuinUi *ui, float fraction);
RuinUiResponse ruin_ui_space(RuinUi *ui, float height);
RuinUiResponse ruin_ui_separator(RuinUi *ui);
RuinUiResponse ruin_ui_input_text(RuinUi *ui, RuinStr label, RuinString *text);
RuinUiResponse ruin_ui_input_text_multiline(RuinUi *ui, RuinStr label, RuinString *text);
RuinUiResponse ruin_ui_search(RuinUi *ui, RuinStr label, RuinString *text);
RuinUiResponse ruin_ui_drag(RuinUi *ui, RuinStr label, float *current, RuinDragSpec spec);
RuinUiResponse ruin_ui_drag_int(RuinUi *ui, RuinStr label, int32_t *current, RuinDragSpec spec);
RuinUiResponse ruin_ui_vec2(RuinUi *ui, RuinStr label, float *current, RuinDragSpec spec);
RuinUiResponse ruin_ui_vec3(RuinUi *ui, RuinStr label, float *current, RuinDragSpec spec);
RuinUiResponse ruin_ui_vec4(RuinUi *ui, RuinStr label, float *current, RuinDragSpec spec);
RuinUiResponse ruin_ui_color3(RuinUi *ui, RuinStr label, float *current);
RuinUiResponse ruin_ui_color(RuinUi *ui, RuinStr label, float *current);
RuinUiResponse ruin_ui_plot_lines(RuinUi *ui, RuinStr label, const float *points, size_t count);
RuinUiResponse ruin_ui_combo(RuinUi *ui, RuinStr label, size_t *current, const RuinStr *items, size_t count);
RuinUiResponse ruin_ui_list_box(RuinUi *ui, RuinStr label, size_t *current, const RuinStr *items, size_t count);
RuinUiResponse ruin_ui_tabs(RuinUi *ui, RuinStr label, size_t *current, const RuinStr *items, size_t count);
RuinUiResponse ruin_ui_option(RuinUi *ui, RuinStr label, bool selected);
RuinUiResponse ruin_ui_tool(RuinUi *ui, RuinStr label, bool on);
RuinUiResponse ruin_ui_menu_item(RuinUi *ui, RuinStr label, RuinStr shortcut);
RuinUiResponse ruin_ui_menu_check(RuinUi *ui, RuinStr label, RuinStr shortcut, bool *current);
RuinStatus ruin_ui_class(RuinUi *ui, RuinStr classes);
RuinStatus ruin_ui_icon(RuinUi *ui, RuinStr icon);
RuinStatus ruin_ui_input_hints(RuinUi *ui, const RuinInputHints *hints);
RuinStatus ruin_ui_id(RuinUi *ui, uint64_t id);
RuinStatus ruin_ui_default_open(RuinUi *ui);
RuinStatus ruin_ui_at(RuinUi *ui, float x, float y);
RuinStatus ruin_ui_tool_separator(RuinUi *ui);
RuinStatus ruin_ui_row(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_group(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_app(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_pane(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_toolbar(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_status_bar(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_menu_bar(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_props(RuinUi *ui, RuinBuild build, void *data);
RuinStatus ruin_ui_grid(RuinUi *ui, uint16_t columns, RuinBuild build, void *data);
RuinStatus ruin_ui_scope(RuinUi *ui, uint64_t id, RuinBuild build, void *data);
RuinStatus ruin_ui_window(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_panel(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_collapsing(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_tree_node(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_prop(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_prop_group(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_tree_view(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_menu(RuinUi *ui, RuinStr label, RuinBuild build, void *data);
RuinStatus ruin_ui_split_h(RuinUi *ui, RuinStr id, float *fraction, RuinBuild build, void *data);
RuinStatus ruin_ui_split_v(RuinUi *ui, RuinStr id, float *fraction, RuinBuild build, void *data);
RuinStatus ruin_ui_combo_with(RuinUi *ui, RuinStr label, RuinStr preview, RuinBuild build, void *data);
RuinUiResponse ruin_ui_tree_item(RuinUi *ui, RuinStr label, bool selected, bool leaf, RuinBuild build, void *data);
RuinStatus ruin_ui_context_menu(RuinUi *ui, RuinNode on, RuinBuild build, void *data);
RuinUiResponse ruin_ui_list_box_multi(RuinUi *ui, RuinStr label, bool *selected, const RuinStr *items, size_t count);
RuinUiResponse ruin_ui_table(RuinUi *ui, RuinStr id, RuinColumn *columns, size_t count, RuinSort *sort, size_t rows, size_t *selected, RuinCellBuild build, void *data);
RuinStatus ruin_ui_log(RuinUi *ui, RuinStr id, const RuinLogLine *lines, size_t count);
RuinUiResponse ruin_ui_dock(RuinUi *ui, RuinStr id, RuinString *layout, RuinDockPanel panel, void *data);
RuinUiResponse ruin_ui_dock_with(RuinUi *ui, RuinStr id, RuinString *layout, const RuinDockOptions *options, RuinDockPanel panel, void *data);
RuinStatus ruin_ui_site(RuinUi *ui, RuinSite site);
RuinStatus ruin_document_set_site(RuinDocument *doc, RuinNode node, RuinSite site);
RuinStr ruin_document_site(RuinDocument *doc, RuinNode node, uint32_t *line, uint32_t *column);
bool ruin_document_set_value(RuinDocument *doc, RuinNode node, const char *text, size_t len);
RuinStr ruin_document_attr(RuinDocument *doc, RuinNode node, const char *name, size_t len);
RuinStr ruin_document_text_content(RuinDocument *doc, RuinNode node);
RuinStatus ruin_document_set_theme(RuinDocument *doc, const char *name, size_t len);
bool ruin_document_scroll_to(RuinDocument *doc, RuinNode node, float x, float y);
RuinStatus ruin_document_scroll_offset(RuinDocument *doc, RuinNode node, float *x, float *y);
RuinNode ruin_document_hit_test(RuinDocument *doc, float x, float y);
bool ruin_document_emit(RuinDocument *doc, RuinNode node, const char *name, size_t name_len, const char *detail, size_t detail_len);
bool ruin_document_set_custom_state(RuinDocument *doc, RuinNode node, const char *state, size_t len, bool on);
bool ruin_document_has_custom_state(RuinDocument *doc, RuinNode node, const char *state, size_t len);
RuinStr ruin_document_custom_property(RuinDocument *doc, RuinNode node, const char *name, size_t len);
RuinStatus ruin_document_register_property(RuinDocument *doc, const char *name, const char *syntax, bool inherits, const char *initial);
RuinStatus ruin_document_define_element(RuinDocument *doc, const char *name, const char *markup, const char *css, uint32_t flags);
bool ruin_document_is_defined(RuinDocument *doc, const char *name, size_t len);
RuinModel * ruin_model_new(RuinDocument *doc);
void ruin_model_free(RuinModel *model);
RuinStatus ruin_model_set(RuinModel *model, RuinStr name, RuinModelValue value);
RuinStatus ruin_model_get(RuinModel *model, RuinStr name, RuinModelValue *out);
RuinStatus ruin_model_bind(RuinModel *model, RuinDocument *doc, RuinNode root);
RuinStatus ruin_model_flush(RuinModel *model, RuinDocument *doc);
RuinStatus ruin_model_take_events(RuinModel *model, RuinDocument *doc);
RuinStatus ruin_model_locale_changed(RuinModel *model);
RuinStr ruin_model_problems(RuinModel *model);
RuinStatus ruin_model_function(RuinModel *model, RuinStr name, size_t arg_count, RuinFunction function, void *data);
RuinStatus ruin_model_function_changed(RuinModel *model, RuinStr name);
RuinStatus ruin_answer_set(RuinAnswer *answer, RuinModelValue value);
RuinStatus ruin_answer_text(RuinAnswer *answer, const char *text, size_t len);
RuinStatus ruin_answer_fail(RuinAnswer *answer, const char *message, size_t len);
RuinStatus ruin_model_handler(RuinModel *model, RuinStr name, size_t arg_count);
bool ruin_model_next_call(RuinModel *model, RuinCall *call);
RuinStr ruin_model_take_problems(RuinModel *model);
RuinStatus ruin_model_set_list(RuinModel *model, RuinStr name, const RuinStr *fields, size_t field_count, const RuinModelValue *values, size_t row_count);
RuinStatus ruin_model_set_list_value(RuinModel *model, RuinStr name, size_t row, RuinStr field, RuinModelValue value);
RuinStatus ruin_model_get_list_value(RuinModel *model, RuinStr name, size_t row, RuinStr field, RuinModelValue *out);
size_t ruin_model_list_len(RuinModel *model, RuinStr name);
RuinStatus ruin_model_set_record(RuinModel *model, RuinStr name, const RuinStr *fields, const RuinModelValue *values, size_t field_count);
RuinStatus ruin_model_set_translator(RuinModel *model, RuinTranslate translate, void *data);
RuinStatus ruin_translation_write(RuinTranslationOutput *output, const char *text, size_t len);
RuinStatus ruin_fx_line(RuinFx *fx, RuinFxPoint a, RuinFxPoint b, RuinFxStroke stroke);
RuinStatus ruin_fx_polyline(RuinFx *fx, const RuinFxPoint *points, const float *widths, size_t count, bool closed, RuinFxStroke stroke);
RuinStatus ruin_fx_disc(RuinFx *fx, RuinFxPoint center, float radius, RuinFxPaint paint);
RuinStatus ruin_fx_ring(RuinFx *fx, RuinFxPoint center, float radius, RuinFxStroke stroke);
RuinStatus ruin_fx_arc(RuinFx *fx, RuinFxPoint center, float radius, float start, float sweep, RuinFxStroke stroke);
RuinStatus ruin_fx_pie(RuinFx *fx, RuinFxPoint center, float radius, float start, float sweep, RuinFxPaint paint);
RuinStatus ruin_fx_rect(RuinFx *fx, RuinFxPoint origin, RuinFxPoint size, float radius, RuinFxPaint paint);
RuinStatus ruin_fx_rect_stroke(RuinFx *fx, RuinFxPoint origin, RuinFxPoint size, float radius, RuinFxStroke stroke);
RuinStatus ruin_document_set_effect_input(RuinDocument *doc, RuinNode node, RuinStr effect, RuinStr param, uint32_t kind, RuinEffectValue value);
RuinStatus ruin_document_clear_effect_input(RuinDocument *doc, RuinNode node, RuinStr effect, RuinStr param);
RuinStatus ruin_document_register_effect(RuinDocument *doc, RuinStr name, const RuinEffectParam *params, size_t count, RuinEffectReach reach, RuinEffectPaint paint, RuinEffectRelease release, void *data);
RuinStatus ruin_document_register_lightning(RuinDocument *doc, const char *name, size_t len);
bool ruin_document_unregister_effect(RuinDocument *doc, const char *name, size_t len);
size_t ruin_layout_items_count(RuinLayoutItems *items);
RuinStatus ruin_layout_items_input(RuinLayoutItems *items, size_t param, RuinEffectValue *out);
RuinStatus ruin_layout_items_item_input(RuinLayoutItems *items, size_t index, size_t param, RuinEffectValue *out);
RuinStatus ruin_layout_items_measure(RuinLayoutItems *items, size_t index, float width, RuinExtent *out);
RuinStatus ruin_layout_items_place(RuinLayoutItems *items, size_t index, float x, float y, float width);
RuinStatus ruin_document_define_layout(RuinDocument *doc, RuinStr name, const RuinEffectParam *params, size_t count, const RuinEffectParam *item_params, size_t item_count, RuinLayoutCallback layout, RuinLayoutRelease release, void *data);
RuinStatus ruin_document_define_radial_layout(RuinDocument *doc, const char *name, size_t len);
bool ruin_document_remove_layout(RuinDocument *doc, const char *name, size_t len);
RuinStatus ruin_view3d_set_camera(RuinDocument *doc, RuinNode node, RuinCamera camera);
RuinStatus ruin_view3d_fit(RuinDocument *doc, RuinNode node, RuinFit3d fit);
RuinStatus ruin_view3d_fit_points(RuinDocument *doc, RuinNode node, const RuinVec3 *points, size_t count, RuinFit3d fit);
RuinStatus ruin_view3d_camera(RuinDocument *doc, RuinNode node, RuinCamera *out_camera);
RuinStatus ruin_view3d_begin(RuinDocument *doc, RuinNode node);
RuinStatus ruin_view3d_style(RuinDocument *doc, RuinStyle3d style);
RuinStatus ruin_view3d_segment(RuinDocument *doc, RuinVec3 a, RuinVec3 b);
RuinStatus ruin_view3d_polyline(RuinDocument *doc, const RuinVec3 *points, size_t count, bool closed);
RuinStatus ruin_view3d_round(RuinDocument *doc, RuinRound3d round);
RuinStatus ruin_view3d_grid(RuinDocument *doc, RuinVec3 origin, RuinVec3 u, RuinVec3 v, uint16_t columns, uint16_t rows);
RuinStatus ruin_view3d_light(RuinDocument *doc, RuinVec3 toward);
RuinStatus ruin_view3d_sphere(RuinDocument *doc, RuinVec3 center, RuinLength3d radius);
RuinStatus ruin_view3d_hidden_lines(RuinDocument *doc, float share);
RuinStatus ruin_view3d_text(RuinDocument *doc, RuinVec3 at, const char *text, size_t len, RuinLength3d size, RuinVec3 across, RuinVec3 up);
RuinStatus ruin_view3d_capsule(RuinDocument *doc, RuinVec3 a, RuinVec3 b, RuinLength3d radius);
RuinStatus ruin_view3d_block(RuinDocument *doc, RuinVec3 center, RuinVec3 size, RuinVec3 across, RuinVec3 up, float taper);
RuinStatus ruin_view3d_arrow(RuinDocument *doc, RuinVec3 from, RuinVec3 to, RuinLength3d head);
RuinStatus ruin_view3d_end(RuinDocument *doc, bool *out_changed);
RuinStatus ruin_view3d_remove(RuinDocument *doc, RuinNode node);
RuinStatus ruin_view3d_pick(RuinDocument *doc, RuinNode node, float x, float y, uint64_t *out_pick);
RuinStatus ruin_view3d_pin(RuinDocument *doc, RuinNode label, RuinNode view, RuinVec3 point, float anchor_x, float anchor_y);
RuinStatus ruin_view3d_unpin(RuinDocument *doc, RuinNode label);
RuinStatus ruin_scene_add(RuinDocument *doc, RuinNode view, uint64_t parent, const RuinShape3d *shape, uint64_t *out_node);
RuinStatus ruin_scene_set_shape(RuinDocument *doc, RuinNode view, uint64_t node, const RuinShape3d *shape);
RuinStatus ruin_scene_remove(RuinDocument *doc, RuinNode view, uint64_t node);
RuinStatus ruin_scene_move(RuinDocument *doc, RuinNode view, uint64_t node, uint64_t parent);
RuinStatus ruin_scene_set_transform(RuinDocument *doc, RuinNode view, uint64_t node, RuinTransform3d transform);
RuinStatus ruin_scene_set_property(RuinDocument *doc, RuinNode view, uint64_t node, uint32_t layer, const char *name, size_t name_len, const char *value, size_t value_len);
RuinStatus ruin_scene_set_material(RuinDocument *doc, RuinNode view, const char *material, size_t material_len, const char *name, size_t name_len, const char *value, size_t value_len);
RuinStatus ruin_scene_use_material(RuinDocument *doc, RuinNode view, uint64_t node, const char *material, size_t len);
RuinStatus ruin_scene_set_name(RuinDocument *doc, RuinNode view, uint64_t node, const char *name, size_t len);
RuinStatus ruin_scene_find(RuinDocument *doc, RuinNode view, const char *name, size_t len, uint64_t *out_node);
RuinStatus ruin_scene_set_class(RuinDocument *doc, RuinNode view, uint64_t node, const char *name, size_t len, bool on);
RuinStatus ruin_scene_set_light(RuinDocument *doc, RuinNode view, RuinVec3 toward);
RuinStatus ruin_scene_pick(RuinDocument *doc, RuinNode view, float x, float y, uint64_t *out_node);
RuinStatus ruin_scene_states(RuinDocument *doc, RuinNode view, uint64_t node, uint32_t *out_states);
RuinStatus ruin_scene_pin(RuinDocument *doc, RuinNode label, RuinNode view, uint64_t node, RuinVec3 point, float anchor_x, float anchor_y);
RuinStatus ruin_scene_clear(RuinDocument *doc, RuinNode view);
RuinCore * ruin_core_new(uint32_t max_texture);
void ruin_core_free(RuinCore *core);
RuinStatus ruin_core_update(RuinCore *core, RuinDocument *doc);
uint64_t ruin_core_capacity(RuinCore *core, RuinBuffer buffer);
const RuinBufferWrite * ruin_core_writes(RuinCore *core, size_t *count);
uint32_t ruin_core_atlas_size(RuinCore *core);
uint32_t ruin_core_atlas_layers(RuinCore *core);
const RuinAtlasWrite * ruin_core_atlas_writes(RuinCore *core, size_t *count);
uint32_t ruin_core_image_atlas_size(RuinCore *core);
const RuinAtlasWrite * ruin_core_image_writes(RuinCore *core, size_t *count);
RuinStatus ruin_core_clear_writes(RuinCore *core);
bool ruin_core_is_prepared(RuinCore *core);
const RuinSize * ruin_core_targets(RuinCore *core, size_t *count);
uint32_t ruin_core_pass_count(RuinCore *core);
RuinStatus ruin_core_pass(RuinCore *core, uint32_t pass, RuinPass *out);
const RuinPassItem * ruin_core_pass_items(RuinCore *core, uint32_t pass, size_t *count);
const RuinPassItem * ruin_core_pass_items_batched(RuinCore *core, uint32_t pass, size_t *count);
const RuinPassItem * ruin_core_pass_items_bindless(RuinCore *core, uint32_t pass, size_t *count);
const RuinPassItem * ruin_core_pass_items_trimmed(RuinCore *core, uint32_t pass, size_t *count);
const RuinTrim * ruin_core_pass_trims(RuinCore *core, uint32_t pass, size_t *count);
const RuinRun * ruin_core_runs(RuinCore *core, uint32_t first, uint32_t end, size_t *count);
uint32_t ruin_core_instance_count(RuinCore *core);
const RuinImageSource * ruin_core_image_sources(RuinCore *core, size_t *count);
const RuinTextureSource * ruin_core_texture_sources(RuinCore *core, size_t *count);
RuinStatus ruin_core_host_place(RuinCore *core, uint32_t pass, uint32_t host, RuinHostPlace *out);
RuinStatus ruin_core_effect_place(RuinCore *core, uint32_t pass, uint32_t effect, RuinEffectPlace *out);
RuinStatus ruin_core_backdrop_copy(RuinCore *core, uint32_t pass, uint32_t backdrop, RuinBackdropCopy *out);
RuinColor ruin_core_canvas(RuinCore *core);
RuinStatus ruin_core_set_view(RuinCore *core, uint32_t width, uint32_t height, float x, float y);
RuinView ruin_core_view(RuinCore *core);
RuinStatus ruin_core_set_time(RuinCore *core, double seconds);
RuinStatus ruin_core_set_atlas_budget(RuinCore *core, uint64_t bytes);
RuinStatus ruin_core_set_image_atlas_budget(RuinCore *core, uint64_t bytes);
RuinStatus ruin_core_set_layer_budget(RuinCore *core, uint64_t texels);
RuinAtlasStats ruin_core_atlas_stats(RuinCore *core);
RuinAtlasStats ruin_core_image_atlas_stats(RuinCore *core);
RuinStatus ruin_core_forget_glyphs(RuinCore *core);
uint64_t ruin_core_uploaded(RuinCore *core);
RuinFrame * ruin_frame_new(void);
void ruin_frame_free(RuinFrame *frame);
RuinFrameRecorder * ruin_frame_recorder_new(void);
void ruin_frame_recorder_free(RuinFrameRecorder *recorder);
RuinStatus ruin_frame_info(const RuinFrame *frame, RuinFrameInfo *out);
RuinStatus ruin_document_record_frame(RuinDocument *doc, RuinFrameRecorder *recorder, RuinFrame *frame, bool full);
RuinStatus ruin_core_apply_frame(RuinCore *core, const RuinFrame *frame);
RuinStr ruin_shader_wgsl(void);
RuinStr ruin_shader_wgsl_core(void);
RuinStr ruin_shader_hlsl(void);
RuinStr ruin_shader_hlsl_bindings(void);
RuinStr ruin_fx_shader_wgsl(void);
RuinStr ruin_fx_shader_wgsl_core(void);
RuinStr ruin_fx_shader_hlsl(void);
RuinStr ruin_fx_shader_hlsl_bindings(void);
]]
return {
    RUIN_ABI_VERSION = 22,
    RUIN_OK = 0,
    RUIN_ERROR_NULL = 1,
    RUIN_ERROR_UTF8 = 2,
    RUIN_ERROR_IO = 3,
    RUIN_ERROR_RANGE = 4,
    RUIN_ERROR_PANIC = 5,
    RUIN_ERROR_STATE = 6,
    RUIN_ERROR_FORMAT = 7,
    RUIN_NUL = ffi.cast('size_t', -1),
    RUIN_BUFFER_INSTANCES = 0,
    RUIN_BUFFER_COLORS = 1,
    RUIN_BUFFER_COLDS = 2,
    RUIN_BUFFER_CLIPS = 3,
    RUIN_BUFFER_STOPS = 4,
    RUIN_BUFFER_XFORMS = 5,
    RUIN_BUFFER_GLOBALS = 6,
    RUIN_BUFFER_EFFECTS = 7,
    RUIN_BUFFER_EFFECT_GLOBALS = 8,
    RUIN_BUFFER_COUNT = 9,
    RUIN_INSTANCE_STRIDE = 32,
    RUIN_COLOR_STRIDE = 4,
    RUIN_COLD_STRIDE = 64,
    RUIN_TRACK_STRIDE = 128,
    RUIN_CLIP_STRIDE = 64,
    RUIN_STOP_STRIDE = 8,
    RUIN_XFORM_STRIDE = 64,
    RUIN_GLOBALS_SIZE = 32,
    RUIN_GLOBALS_STRIDE = 256,
    RUIN_FX_INSTANCE_STRIDE = 80,
    RUIN_FX_GLOBALS_SIZE = 32,
    RUIN_VERTICES_PER_INSTANCE = 4,
    RUIN_RING_VERTICES = 10,
    RUIN_RING_FIRST_VERTEX = 4,
    RUIN_FX_VERTICES_PER_INSTANCE = 6,
    RUIN_ATLAS_BUDGET = 67108864,
    RUIN_IMAGE_ATLAS_BUDGET = 67108864,
    RUIN_LAYER_BUDGET = 33554432,
    RUIN_ATLAS_PAGE = 256,
    RUIN_ATLAS_LAYER_ROWS = 4096,
    RUIN_GROUP_PAINT = 0,
    RUIN_GROUP_LAYER = 1,
    RUIN_BINDING_GLOBALS = 0,
    RUIN_BINDING_CLIPS = 1,
    RUIN_BINDING_STOPS = 2,
    RUIN_BINDING_ATLAS = 3,
    RUIN_BINDING_XFORMS = 4,
    RUIN_BINDING_COLDS = 5,
    RUIN_BINDING_IMAGES = 6,
    RUIN_BINDING_LAYER = 0,
    RUIN_BINDING_MASK_LAYER = 1,
    RUIN_FX_BINDING_GLOBALS = 0,
    RUIN_LOCATION_RECT = 0,
    RUIN_LOCATION_HEAD = 1,
    RUIN_LOCATION_COLOR = 2,
    RUIN_KIND_FILL = 0,
    RUIN_KIND_LINEAR = 1,
    RUIN_KIND_RADIAL = 2,
    RUIN_KIND_BORDER = 3,
    RUIN_KIND_SHADOW = 4,
    RUIN_KIND_INSET = 5,
    RUIN_KIND_GLYPH = 6,
    RUIN_KIND_LAYER = 7,
    RUIN_KIND_HOST = 8,
    RUIN_KIND_MASKED = 9,
    RUIN_KIND_CONIC = 10,
    RUIN_KIND_IMAGE = 11,
    RUIN_KIND_BLUR = 12,
    RUIN_KIND_FIELD = 13,
    RUIN_KIND_PATH = 14,
    RUIN_KIND_BARE_GLYPH = 16,
    RUIN_KIND_MASK = 65535,
    RUIN_KIND_TRACK_SHIFT = 16,
    RUIN_BORDER_DASHED = 1,
    RUIN_BORDER_ONE_COLOR = 16,
    RUIN_BORDER_DOTTED = 32,
    RUIN_GRADIENT_REPEATING = 1,
    RUIN_GRADIENT_TILED = 2,
    RUIN_GRADIENT_TILE_X = 4,
    RUIN_GRADIENT_TILE_Y = 8,
    RUIN_GRADIENT_TILE_GAPS = 16,
    RUIN_FILL_JOIN_TOP = 32,
    RUIN_GRADIENT_RAMP = 512,
    RUIN_BLUR_DOWN = 1,
    RUIN_BLUR_SHRINK = 2,
    RUIN_BLUR_GROW = 4,
    RUIN_BLUR_GATED = 8,
    RUIN_BLUR_FLOOR = 16,
    RUIN_BLUR_CEIL = 32,
    RUIN_BLUR_LEVEL_SHIFT = 8,
    RUIN_LAYER_MATRIX = 1,
    RUIN_LAYER_TINT = 2,
    RUIN_LAYER_GROW = 8,
    RUIN_LAYER_TRITONE = 16,
    RUIN_MASKED_LUMINANCE = 1,
    RUIN_MASKED_INVERTED = 2,
    RUIN_CLIP_FADES = 1,
    RUIN_IMAGE_NEAREST = 1,
    RUIN_IMAGE_REPEAT_X = 2,
    RUIN_IMAGE_REPEAT_Y = 4,
    RUIN_IMAGE_JOIN_TOP = 8,
    RUIN_IMAGE_CUT = 128,
    RUIN_IMAGE_PIXELATED = 512,
    RUIN_IMAGE_GLYPH = 1024,
    RUIN_IMAGE_GAPS = 256,
    RUIN_SHADOW_SEAM_UNDERLAY = 1,
    RUIN_TRACK_ANIMATION = 65536,
    RUIN_TRACK_RADIUS = 131072,
    RUIN_TRACK_BINDING = 262144,
    RUIN_TRACK_SHADOW = 524288,
    RUIN_TRACK_DISCRETE = 1048576,
    RUIN_TRACK_FILTER = 2097152,
    RUIN_TRACK_FILTER_TINT = 4194304,
    RUIN_TRACK_BORDER_COLOR = 8388608,
    RUIN_TRACK_BORDER_SIDE_SHIFT = 24,
    RUIN_ITEM_INSTANCES = 0,
    RUIN_ITEM_LAYER = 1,
    RUIN_ITEM_MASKED = 2,
    RUIN_ITEM_HOST = 3,
    RUIN_ITEM_EFFECT = 4,
    RUIN_ITEM_BACKDROP = 5,
    RUIN_ITEM_IMAGE = 6,
    RUIN_ITEM_TRIMMED = 7,
    RUIN_NO_PASS = 4294967295,
    RUIN_SHADING_PLAIN = 0,
    RUIN_SHADING_SHAPED = 1,
    RUIN_SHADING_PAGE = 2,
    RUIN_SHADING_PATH = 3,
    RUIN_SHADING_FILTER = 4,
    RUIN_SHADING_CLIPPED = 5,
    RUIN_SHADING_CLIPPED_FILTER = 6,
    RUIN_NO_NODE = 0,
    RUIN_DAMAGE_NONE = 0,
    RUIN_DAMAGE_PAINT = 1,
    RUIN_DAMAGE_SPLICE = 2,
    RUIN_DAMAGE_FULL = 3,
    RUIN_DAMAGE_ERROR = 4294967295,
    RUIN_OUTCOME_IGNORED = 0,
    RUIN_OUTCOME_FOCUSED = 1,
    RUIN_OUTCOME_PRESSED = 2,
    RUIN_OUTCOME_ACTIVATED = 3,
    RUIN_OUTCOME_EDITED = 4,
    RUIN_OUTCOME_CARET = 5,
    RUIN_OUTCOME_SUBMITTED = 6,
    RUIN_OUTCOME_COPIED = 7,
    RUIN_OUTCOME_CUT = 8,
    RUIN_OUTCOME_PASTE = 9,
    RUIN_OUTCOME_SCROLLED = 10,
    RUIN_OUTCOME_DROPPED = 11,
    RUIN_OUTCOME_BLOCKED = 12,
    RUIN_OUTCOME_OTHER = 255,
    RUIN_ORIGIN_USER_AGENT = 0,
    RUIN_ORIGIN_USER = 1,
    RUIN_ORIGIN_AUTHOR = 2,
    RUIN_BUTTON_PRIMARY = 0,
    RUIN_BUTTON_SECONDARY = 1,
    RUIN_BUTTON_MIDDLE = 2,
    RUIN_BUTTON_BACK = 3,
    RUIN_BUTTON_FORWARD = 4,
    RUIN_POINTER_MOUSE = 0,
    RUIN_POINTER_TOUCH = 1,
    RUIN_POINTER_PEN = 2,
    RUIN_POINTER_ERASER = 3,
    RUIN_POINTER_OTHER = 4,
    RUIN_PHASE_MOVE = 0,
    RUIN_PHASE_DOWN = 1,
    RUIN_PHASE_UP = 2,
    RUIN_PHASE_LEAVE = 3,
    RUIN_PHASE_CANCEL = 4,
    RUIN_MOD_SHIFT = 1,
    RUIN_MOD_CTRL = 2,
    RUIN_MOD_ALT = 4,
    RUIN_MOD_META = 8,
    RUIN_MOD_ALT_GRAPH = 16,
    RUIN_WHEEL_LINE = 40.0,
    RUIN_DRAG_ENTER = 0,
    RUIN_DRAG_OVER = 1,
    RUIN_DRAG_LEAVE = 2,
    RUIN_DRAG_DROP = 3,
    RUIN_DRAG_FILE = 0,
    RUIN_DRAG_TEXT = 1,
    RUIN_DRAG_URL = 2,
    RUIN_DRAG_OTHER = 3,
    RUIN_DENSITY_UNKNOWN = 0,
    RUIN_DENSITY_GUESSED = 1,
    RUIN_DENSITY_MEASURED = 2,
    RUIN_COLOR_SCHEME_LIGHT = 0,
    RUIN_COLOR_SCHEME_DARK = 1,
    RUIN_CONTRAST_NO_PREFERENCE = 0,
    RUIN_CONTRAST_MORE = 1,
    RUIN_CONTRAST_LESS = 2,
    RUIN_CONTRAST_CUSTOM = 3,
    RUIN_POINTER_NONE = 0,
    RUIN_POINTER_COARSE = 1,
    RUIN_POINTER_FINE = 2,
    RUIN_DISPLAY_MODE_STANDALONE = 0,
    RUIN_DISPLAY_MODE_BROWSER = 1,
    RUIN_DISPLAY_MODE_MINIMAL_UI = 2,
    RUIN_DISPLAY_MODE_FULLSCREEN = 3,
    RUIN_DISPLAY_MODE_PICTURE_IN_PICTURE = 4,
    RUIN_DISPLAY_MODE_WINDOW_CONTROLS_OVERLAY = 5,
    RUIN_UPDATE_FAST = 0,
    RUIN_UPDATE_SLOW = 1,
    RUIN_UPDATE_NONE = 2,
    RUIN_NO_TEMPLATE = 0,
    RUIN_EVENT_ACTIVATED = 0,
    RUIN_EVENT_EDITED = 1,
    RUIN_EVENT_SUBMITTED = 2,
    RUIN_EVENT_FOCUSED = 3,
    RUIN_EVENT_PRESS = 4,
    RUIN_EVENT_DRAG = 5,
    RUIN_EVENT_RELEASE = 6,
    RUIN_EVENT_DRAG_START = 7,
    RUIN_EVENT_DRAG_ENTER = 8,
    RUIN_EVENT_DRAG_LEAVE = 9,
    RUIN_EVENT_DROP = 10,
    RUIN_EVENT_DRAG_END = 11,
    RUIN_EVENT_KEY = 12,
    RUIN_EVENT_CONTEXT_MENU = 13,
    RUIN_EVENT_TEXT = 14,
    RUIN_EVENT_TOUCH_ADJUSTED = 15,
    RUIN_EVENT_WHEEL = 16,
    RUIN_EVENT_SCENE = 17,
    RUIN_EVENT_NAV_BLOCKED = 18,
    RUIN_EVENT_CUSTOM = 19,
    RUIN_SCENE_PRESS = 0,
    RUIN_SCENE_DRAG = 1,
    RUIN_SCENE_RELEASE = 2,
    RUIN_SCENE_CLICK = 3,
    RUIN_SCENE_CONTEXT_MENU = 4,
    RUIN_SCENE_WHEEL = 5,
    RUIN_SCENE_OTHER = 255,
    RUIN_NAV_TAB = 0,
    RUIN_NAV_OTHER = 255,
    RUIN_NAV_ENTER = 1,
    RUIN_NAV_SPACE = 2,
    RUIN_NAV_UP = 3,
    RUIN_NAV_DOWN = 4,
    RUIN_NAV_LEFT = 5,
    RUIN_NAV_RIGHT = 6,
    RUIN_NAV_BACKSPACE = 7,
    RUIN_NAV_DELETE = 8,
    RUIN_NAV_HOME = 9,
    RUIN_NAV_END = 10,
    RUIN_NAV_ESCAPE = 11,
    RUIN_NAV_SELECT_ALL = 12,
    RUIN_NAV_PAGE_UP = 13,
    RUIN_NAV_PAGE_DOWN = 14,
    RUIN_NAV_WORD_LEFT = 15,
    RUIN_NAV_WORD_RIGHT = 16,
    RUIN_NAV_BACKSPACE_WORD = 17,
    RUIN_NAV_DELETE_WORD = 18,
    RUIN_NAV_COPY = 19,
    RUIN_NAV_CUT = 20,
    RUIN_NAV_PASTE = 21,
    RUIN_NAV_CONTEXT_MENU = 22,
    RUIN_EVENT_OTHER = 255,
    RUIN_ANIMATION_START = 0,
    RUIN_ANIMATION_ITERATION = 1,
    RUIN_ANIMATION_END = 2,
    RUIN_ANIMATION_CANCEL = 3,
    RUIN_ANIMATION_OTHER = 255,
    RUIN_TRANSITION_RUN = 0,
    RUIN_TRANSITION_START = 1,
    RUIN_TRANSITION_END = 2,
    RUIN_TRANSITION_CANCEL = 3,
    RUIN_TRANSITION_OTHER = 255,
    RUIN_PSEUDO_NONE = 0,
    RUIN_PSEUDO_BEFORE = 1,
    RUIN_PSEUDO_AFTER = 2,
    RUIN_PSEUDO_MARKER = 3,
    RUIN_PSEUDO_BEFORE_MARKER = 4,
    RUIN_PSEUDO_AFTER_MARKER = 5,
    RUIN_CUE_MOVE = 0,
    RUIN_CUE_BLOCKED = 1,
    RUIN_CUE_CONFIRM = 2,
    RUIN_CUE_CHANGE = 3,
    RUIN_CUE_OPEN = 4,
    RUIN_CUE_CLOSE = 5,
    RUIN_CUE_OTHER = 255,
    RUIN_INPUT_MODE_NONE = 0,
    RUIN_INPUT_MODE_TEXT = 1,
    RUIN_INPUT_MODE_DECIMAL = 2,
    RUIN_INPUT_MODE_NUMERIC = 3,
    RUIN_INPUT_MODE_TEL = 4,
    RUIN_INPUT_MODE_SEARCH = 5,
    RUIN_INPUT_MODE_EMAIL = 6,
    RUIN_INPUT_MODE_URL = 7,
    RUIN_INPUT_MODE_NUMBER = 8,
    RUIN_ENTER_KEY_DEFAULT = 0,
    RUIN_ENTER_KEY_ENTER = 1,
    RUIN_ENTER_KEY_DONE = 2,
    RUIN_ENTER_KEY_GO = 3,
    RUIN_ENTER_KEY_NEXT = 4,
    RUIN_ENTER_KEY_PREVIOUS = 5,
    RUIN_ENTER_KEY_SEARCH = 6,
    RUIN_ENTER_KEY_SEND = 7,
    RUIN_CAPITALIZE_DEFAULT = 0,
    RUIN_CAPITALIZE_NONE = 1,
    RUIN_CAPITALIZE_SENTENCES = 2,
    RUIN_CAPITALIZE_WORDS = 3,
    RUIN_CAPITALIZE_CHARACTERS = 4,
    RUIN_KEYBOARD_HOST = 0,
    RUIN_KEYBOARD_ON_SCREEN = 1,
    RUIN_PLAYER_INPUT_SHARED = 0,
    RUIN_PLAYER_INPUT_FOLLOW = 1,
    RUIN_PLAYER_INPUT_OWNER = 2,
    RUIN_NO_SELECTION = ffi.cast('size_t', -1),
    RUIN_LOG_DEBUG = 0,
    RUIN_LOG_INFO = 1,
    RUIN_LOG_WARN = 2,
    RUIN_LOG_ERROR = 3,
    RUIN_DOCK_CLOSABLE = 1,
    RUIN_DOCK_FLOATABLE = 2,
    RUIN_DOCK_AUTO_HIDE = 4,
    RUIN_DOCK_MOVABLE = 8,
    RUIN_DOCK_REORDERABLE = 16,
    RUIN_DOCK_DEFAULT = 26,
    RUIN_DOCK_ACTION_CLOSE = 1,
    RUIN_DOCK_ACTION_CLOSE_OTHERS = 2,
    RUIN_DOCK_ACTION_CLOSE_LEFT = 4,
    RUIN_DOCK_ACTION_CLOSE_RIGHT = 8,
    RUIN_DOCK_ACTION_CLOSE_ALL = 16,
    RUIN_DOCK_ACTION_FLOAT = 32,
    RUIN_DOCK_ACTION_AUTO_HIDE = 64,
    RUIN_DEFINE_FOCUSABLE = 1,
    RUIN_DEFINE_CAPTURE = 2,
    RUIN_VALUE_BOOL = 0,
    RUIN_VALUE_NUMBER = 1,
    RUIN_VALUE_STRING = 2,
    RUIN_FX_CAP_ROUND = 0,
    RUIN_FX_CAP_BUTT = 1,
    RUIN_FX_CAP_SQUARE = 2,
    RUIN_EFFECT_NUMBER = 0,
    RUIN_EFFECT_LENGTH = 1,
    RUIN_EFFECT_COLOR = 2,
    RUIN_LAYOUT_DEFINITE = 0,
    RUIN_LAYOUT_MIN_CONTENT = 1,
    RUIN_LAYOUT_MAX_CONTENT = 2,
    RUIN_LENGTH3D_PX = 0,
    RUIN_LENGTH3D_WORLD = 1,
    RUIN_LENGTH3D_VIEW = 2,
    RUIN_HIDDEN_LINES = 0.3,
    RUIN_ROUND3D_RING = 0,
    RUIN_ROUND3D_ARC = 1,
    RUIN_ROUND3D_DISC = 2,
    RUIN_ROUND3D_SECTOR = 3,
    RUIN_ORIENT3D_GROUND = 0,
    RUIN_ORIENT3D_NORMAL = 1,
    RUIN_ORIENT3D_FACING = 2,
    RUIN_FIT3D_NONE = 0,
    RUIN_FIT3D_SCENE = 1,
    RUIN_FIT3D_SPHERE = 2,
    RUIN_FIT3D_BLOCK = 3,
    RUIN_FIT3D_NODE = 4,
    RUIN_SHAPE3D_GROUP = 0,
    RUIN_SCENE_OWN = 0,
    RUIN_SCENE_OVERRIDES = 1,
    RUIN_SCENE_HOVER = 2,
    RUIN_SCENE_ACTIVE = 3,
    RUIN_SCENE_HOVERED = 1,
    RUIN_SCENE_PRESSED = 2,
    RUIN_SHAPE3D_SEGMENT = 1,
    RUIN_SHAPE3D_POLYLINE = 2,
    RUIN_SHAPE3D_POLYGON = 3,
    RUIN_SHAPE3D_RING = 4,
    RUIN_SHAPE3D_ARC = 5,
    RUIN_SHAPE3D_DISC = 6,
    RUIN_SHAPE3D_SECTOR = 7,
    RUIN_SHAPE3D_GRID = 8,
    RUIN_SHAPE3D_ARROW = 9,
    RUIN_SHAPE3D_SPHERE = 10,
    RUIN_SHAPE3D_CAPSULE = 11,
    RUIN_SHAPE3D_BLOCK = 12,
    RUIN_SHAPE3D_TEXT = 13,
}
