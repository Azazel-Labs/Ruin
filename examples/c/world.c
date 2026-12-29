/*
 * A 3D view from C, the way an engine fills one: ground made of voxels that a click digs into, trees and houses kept as
 * models and drawn many times, and a pond that's a mesh. The page around it is markup.
 *
 * Build it as main.c says, with examples/c/world.c in its place. Run it as `ruin-world` to check it, or
 * `ruin-world out-dir` to also write its two pictures there as PPM images.
 */
#include "ruin.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { WIDTH = 960, HEIGHT = 600, WIDE = 64, HIGH = 24, DEEP = 64, HOUSES = 5, TREES = 26 };

#define GRASS 0xff4a9f6fu
#define SOIL 0xff3f6186u
#define STONE 0xff948f8bu
#define WHITE 0xffffffffu

static const char PAGE[] =
    "<style>body{margin:0;height:100vh;background:linear-gradient(#7fb2dc,#d9ecf5);color:#fff;font:14px sans-serif}"
    "#stage{position:absolute;inset:0;overflow:clip}"
    "#card{position:absolute;left:20px;top:20px;padding:12px 16px;background:#14202ccc;border-radius:10px}"
    "#card b{display:block;font-size:18px}"
    ".name{position:absolute;padding:3px 9px;background:#14202ccc;border-radius:9px;font-size:12px}</style>"
    "<body><div id=stage><div id=mill class=name>The mill</div></div>"
    "<div id=card><b>A village in C</b><span id=note>Click the ground to dig</span></div></body>";

static RuinVec3 vec(float x, float y, float z) {
    RuinVec3 v;
    v.x = x, v.y = y, v.z = z;
    return v;
}

/* Upright at a point, turned `turn` radians and `size` times as big. */
static RuinTransform3d place(RuinVec3 at, float turn, float size) {
    RuinTransform3d t;
    t.translate = at;
    t.rotate[0] = t.rotate[2] = 0;
    t.rotate[1] = sinf(turn / 2), t.rotate[3] = cosf(turn / 2);
    t.scale = vec(size, size, size);
    return t;
}

/* The shapes after it are filled with `color`, and have no outline. */
static void fill(RuinDocument *doc, uint32_t color) {
    RuinStyle3d style;
    memset(&style, 0, sizeof style);
    style.fill_on = true;
    style.fill = color;
    assert(ruin_view3d_style(doc, style) == RUIN_OK);
}

static void block(RuinDocument *doc, RuinVec3 center, RuinVec3 size, float taper) {
    const RuinVec3 square = {0, 0, 0};
    assert(ruin_view3d_block(doc, center, size, square, square, taper) == RUIN_OK);
}

static float height(float x, float z) {
    float bank = sqrtf((x - 7) * (x - 7) + (z - 6) * (z - 6));
    float pond = bank < 6 ? 2.6f * (1 - bank / 6) : 0;
    return 1.3f * sinf(x * 0.21f) * cosf(z * 0.17f) + 0.6f * sinf(x * 0.5f + z * 0.3f) - pond;
}

/* The ground, 32 units on a side: a corner more than cells each way, x first, then y, then z. */
static RuinVoxels *make_ground(void) {
    const size_t count = (size_t)(WIDE + 1) * (HIGH + 1) * (DEEP + 1);
    float *depths = (float *)malloc(count * sizeof *depths);
    uint32_t *colors = (uint32_t *)malloc(count * sizeof *colors);
    RuinVoxelGrid3d grid = {{WIDE, HIGH, DEEP}, 0.5f, {-16, -8, -16}, true};
    RuinVoxelBox3d all = {{0, 0, 0}, {WIDE + 1, HIGH + 1, DEEP + 1}};
    RuinVoxels *ground = ruin_voxels_new(&grid);
    size_t i = 0;
    int x, y, z;
    assert(ground && depths && colors);
    for (z = 0; z <= DEEP; ++z)
        for (y = 0; y <= HIGH; ++y)
            for (x = 0; x <= WIDE; ++x, ++i) {
                float down = height(-16 + x * 0.5f, -16 + z * 0.5f) - (-8 + y * 0.5f);
                depths[i] = down;
                colors[i] = down < 0.8f ? GRASS : down < 3 ? SOIL : STONE;
            }
    assert(ruin_voxels_write(ground, all, depths, colors, count) == RUIN_OK);
    free(depths);
    free(colors);
    return ground;
}

/* How high the ground is now: a ray straight down. */
static float ground_at(RuinVoxels *ground, float x, float z) {
    RuinVoxelHit3d hit;
    assert(ruin_voxels_hit(ground, vec(x, 50, z), vec(0, -1, 0), &hit) == RUIN_OK);
    return hit.hit ? hit.at.y : -8;
}

static RuinModel3d *make_house(RuinDocument *doc, RuinNode stage) {
    assert(ruin_model3d_begin(doc, stage) == RUIN_OK);
    fill(doc, 0xffd6e4eeu);
    block(doc, vec(0, 0.7f, 0), vec(2.4f, 2, 1.8f), 0);
    fill(doc, 0xff3c4fb0u);
    block(doc, vec(0, 2.2f, 0), vec(2.9f, 1, 2.2f), 1);
    fill(doc, 0xff2b3a52u);
    block(doc, vec(0, 0.5f, 0.92f), vec(0.5f, 1.1f, 0.05f), 0);
    return ruin_model3d_end(doc);
}

static RuinModel3d *make_tree(RuinDocument *doc, RuinNode stage) {
    const RuinLength3d trunk = {0.12f, RUIN_LENGTH3D_WORLD}, crown = {0.75f, RUIN_LENGTH3D_WORLD};
    assert(ruin_model3d_begin(doc, stage) == RUIN_OK);
    fill(doc, 0xff33507au);
    assert(ruin_view3d_capsule(doc, vec(0, -0.4f, 0), vec(0, 1.1f, 0), trunk) == RUIN_OK);
    fill(doc, 0xff3a7a3fu);
    assert(ruin_view3d_sphere(doc, vec(0, 1.6f, 0), crown) == RUIN_OK);
    fill(doc, 0xff47904bu);
    assert(ruin_view3d_sphere(doc, vec(0.35f, 2.1f, 0.1f), crown) == RUIN_OK);
    return ruin_model3d_end(doc);
}

/* The pond's surface: a fan of triangles, deeper blue in the middle, and half clear. */
static RuinMesh3d *make_pond(void) {
    enum { ROUND = 40 };
    RuinVec3 points[ROUND + 1], normals[ROUND + 1];
    uint32_t colors[ROUND + 1], indices[ROUND * 3];
    RuinMeshData3d data;
    int i;
    memset(&data, 0, sizeof data);
    points[0] = vec(0, 0, 0);
    colors[0] = 0xe0a05a20u;
    for (i = 0; i <= ROUND; ++i) normals[i] = vec(0, 1, 0);
    for (i = 0; i < ROUND; ++i) {
        float a = i * 6.2831853f / ROUND;
        points[i + 1] = vec(5 * cosf(a), 0, 5 * sinf(a));
        colors[i + 1] = 0xb0d8b070u;
        indices[i * 3] = 0;
        indices[i * 3 + 1] = (uint32_t)i + 1;
        indices[i * 3 + 2] = (uint32_t)(i + 1) % ROUND + 1;
    }
    data.points = points, data.point_count = ROUND + 1;
    data.indices = indices, data.index_count = ROUND * 3;
    data.colors = colors;
    data.normals = normals;
    return ruin_mesh3d_new(&data);
}

typedef struct World {
    RuinNode stage;
    RuinVoxels *ground;
    RuinModel3d *house, *tree;
    RuinMesh3d *pond;
} World;

/* A frame of the view. Everything in it is kept, so this is a few dozen lines to record however much there is. */
static RuinChange draw(RuinDocument *doc, const World *w) {
    static const float HOUSE[HOUSES][3] = {{-9, -5, 0.4f}, {-5, -9, -0.3f}, {-10, 2, 1.2f}, {-3, -3, 0.1f}, {2, -10, -0.5f}};
    RuinChange changed;
    int i;
    assert(ruin_view3d_begin(doc, w->stage) == RUIN_OK);
    assert(ruin_view3d_voxels(doc, w->ground, place(vec(0, 0, 0), 0, 1), 1) == RUIN_OK);
    for (i = 0; i < HOUSES; ++i) {
        RuinStyle3d pick;
        float x = HOUSE[i][0], z = HOUSE[i][1];
        memset(&pick, 0, sizeof pick);
        pick.pick = (uint64_t)i + 1; /* A click on a house says which. */
        assert(ruin_view3d_style(doc, pick) == RUIN_OK);
        assert(ruin_view3d_model(doc, w->house, place(vec(x, ground_at(w->ground, x, z), z), HOUSE[i][2], 1), 1) == RUIN_OK);
    }
    fill(doc, WHITE);
    for (i = 0; i < TREES; ++i) {
        float x = fmodf(i * 7.31f, 28) - 14, z = fmodf(i * 11.7f + 3, 28) - 14, y = ground_at(w->ground, x, z);
        /* None in the pond, nor by the houses. */
        if (y > -0.9f && (x > 0 || z > 4 || x < -12))
            assert(ruin_view3d_model(doc, w->tree, place(vec(x, y, z), (float)i, 0.8f + i % 4 * 0.15f), 1) == RUIN_OK);
    }
    fill(doc, WHITE);
    {
        /* The pond's mesh, put where it lies by a model of it alone. */
        RuinModel3d *water;
        assert(ruin_model3d_begin(doc, w->stage) == RUIN_OK);
        fill(doc, WHITE);
        assert(ruin_view3d_mesh(doc, w->pond) == RUIN_OK);
        water = ruin_model3d_end(doc);
        assert(ruin_view3d_model(doc, water, place(vec(7, -1.1f, 6), 0, 1), 1) == RUIN_OK);
        ruin_model3d_free(water); /* The view keeps what it draws. */
    }
    changed = ruin_view3d_end(doc);
    assert(changed != RUIN_CHANGE_FAILED);
    assert(ruin_document_update(doc, WIDTH, HEIGHT, 1) != RUIN_DAMAGE_ERROR);
    return changed;
}

/* Writes what the page looks like to `dir`/`name`. */
static void write_picture(RuinDocument *doc, const char *dir, const char *name) {
    RuinImage image;
    assert(ruin_document_render_cpu(doc, &image) == RUIN_OK);
    if (dir) {
        char path[512];
        size_t i;
        FILE *f;
        snprintf(path, sizeof path, "%s/%s", dir, name);
        f = fopen(path, "wb");
        assert(f);
        fprintf(f, "P6\n%u %u\n255\n", image.width, image.height);
        for (i = 0; i < image.len; i += 4) fwrite(image.pixels + i, 1, 3, f);
        fclose(f);
    }
    ruin_image_free(&image);
}

int main(int argc, char **argv) {
    const char *dir = argc > 1 ? argv[1] : NULL;
    RuinDocument *doc = ruin_document_from_html(ruin_str(PAGE));
    RuinCamera camera = {{19, 17, 25}, {0, -1.5f, 0}, {0, 1, 0}, 42, 0.5f, 0};
    RuinVoxelHit3d before, hit;
    RuinVec3 eye, way;
    RuinModelInfo3d info;
    uint64_t picked;
    int i;
    World w;
    assert(doc && ruin_abi_version() == RUIN_ABI_VERSION);
    w.stage = ruin_document_element(doc, RUIN_STR("stage"));
    assert(ruin_view3d_set_camera(doc, w.stage, camera));
    assert(ruin_view3d_set_samples(doc, w.stage, 4));
    w.ground = make_ground();
    w.house = make_house(doc, w.stage);
    w.tree = make_tree(doc, w.stage);
    w.pond = make_pond();
    assert(w.house && w.tree && w.pond);
    assert(ruin_model3d_info(w.house, &info) == RUIN_OK && info.max.y > 2.6f);
    assert(ruin_view3d_pin(doc, ruin_document_element(doc, RUIN_STR("mill")), w.stage,
                           vec(-3, ground_at(w.ground, -3, -3) + 3.2f, -3), 0.5f, 1) == RUIN_CHANGED);

    assert(draw(doc, &w) == RUIN_CHANGED);
    assert(draw(doc, &w) == RUIN_UNCHANGED); /* The same again repaints nothing. */
    write_picture(doc, dir, "world.ppm");
    assert(ruin_view3d_pick(doc, w.stage, 5, 5, &picked) == RUIN_OK && picked == 0);

    /* The player holds the button on the ground: a hole where each click lands. */
    assert(ruin_view3d_ray(doc, w.stage, WIDTH / 2, HEIGHT / 2 + 40, &eye, &way) == RUIN_OK);
    assert(ruin_voxels_hit(w.ground, eye, way, &before) == RUIN_OK && before.hit);
    for (i = 0; i < 3; ++i) {
        assert(ruin_voxels_hit(w.ground, eye, way, &hit) == RUIN_OK && hit.hit);
        assert(ruin_voxels_dig(w.ground, hit.at, 2.2f) == RUIN_OK);
    }
    assert(ruin_voxels_hit(w.ground, eye, way, &hit) == RUIN_OK);
    assert(!hit.hit || hit.distance > before.distance + 3);
    assert(draw(doc, &w) == RUIN_CHANGED);
    write_picture(doc, dir, "world-dug.ppm");

    ruin_mesh3d_free(w.pond);
    ruin_model3d_free(w.tree);
    ruin_model3d_free(w.house);
    ruin_voxels_free(w.ground);
    ruin_document_free(doc);
    puts("world: ok");
    return 0;
}
