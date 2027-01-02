// Plays a cartridge in mGBA with no window: `play ROM FRAMES STEPS`. STEPS is tests/steps.txt, and FRAMES has a number for
// each picture that examples/frames.rs says it should show. Prints how long the console worked in each frame, and fails if
// a picture is late, half drawn or wrong, or a frame has no time left.
// `FILM=folder` saves every other picture, and `PROFILE=file` says how many cycles each address of the program took, in
// all of it or, with `STEP=name`, a step or the "start". `BIOS=file` starts through that, as a console does, rather than
// at the cartridge: mGBA then checks the cartridge's logo too, and says when it's wrong.
#include <mgba/core/config.h>
#include <mgba/core/core.h>
#include <mgba/core/log.h>
#include <mgba/core/timing.h>
#include <mgba/internal/arm/arm.h>
#include <mgba-util/vfs.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { W = 240, H = 160, MOST_FRAMES = 1 << 16, MOST_LATE = 8 };
// The end of the quick memory, which the stack fills from its top down.
enum { LOW = 0x03004800, TOP = 0x03007f00, UNUSED = 0x5a5a5a5a };
static const char* const KEYS[] = {"a", "b", "select", "start", "right", "left", "up", "down", "r", "l"};

static struct mCore* core;
static mColor pixels[W * H];
static unsigned expected[MOST_FRAMES], shown[MOST_FRAMES], count, frames;
// Where the program was last, and before it last jumped.
static unsigned at[2];
static int through_bios;

static void quiet(struct mLogger* l, int category, enum mLogLevel level, const char* format, va_list args) {
	(void) l;
	// What a BIOS that isn't Nintendo's does is its own business: only the cartridge is checked.
	if (strstr(format, "BIOS checksum") || (through_bios && at[0] < 0x4000)) return;
	if (level & (mLOG_FATAL | mLOG_ERROR | mLOG_GAME_ERROR | mLOG_WARN)) {
		printf("[%s] ", mLogCategoryName(category));
		vprintf(format, args);
		printf("\n  near %08x, from %08x\n", at[0], at[1]);
		exit(1);
	}
}

static double ms(double cycles) {
	return cycles / 16777.216;
}

enum { ROM_SIZE = 1 << 20, IWRAM_SIZE = 1 << 15 };
static unsigned* spent;
static int counting;

// Plays one frame, and gives how many cycles the console worked for. It stops the processor while it waits.
static unsigned play(void) {
	struct ARMCore* cpu = core->cpu;
	unsigned before = core->frameCounter(core), worked = 0;
	while (core->frameCounter(core) == before) {
		unsigned pc = cpu->gprs[15];
		if (pc - at[0] > 4) at[1] = at[0];
		at[0] = pc;
		int from = mTimingCurrentTime(core->timing);
		core->step(core);
		int cost = mTimingCurrentTime(core->timing) - from;
		// An instruction takes tens of cycles. One that takes more is where it stops until the next picture.
		if (cost > 500) continue;
		// A BIOS may wait for the next picture by looking again and again.
		if (through_bios && pc < 0x4000) continue;
		worked += cost;
		if (counting && pc >> 24 == 8 && (pc & 0xffffff) < ROM_SIZE) spent[(pc & 0xffffff) / 2] += cost;
		if (counting && pc >> 24 == 3) spent[(ROM_SIZE + (pc & (IWRAM_SIZE - 1))) / 2] += cost;
	}
	return worked;
}

// FNV-1a of the picture's colors, as examples/frames.rs has it.
static unsigned number(void) {
	unsigned n = 0x811c9dc5;
	for (int i = 0; i < W * H; i++) {
		unsigned c = pixels[i];
		n = (n ^ ((c >> 3 & 31) | (c >> 11 & 31) << 5 | (c >> 19 & 31) << 10)) * 0x01000193;
	}
	return n;
}

static void save(const char* path) {
	FILE* f = fopen(path, "wb");
	if (!f) exit(1);
	fprintf(f, "P6 %d %d 255\n", W, H);
	for (int i = 0; i < W * H; i++) {
		unsigned c = pixels[i];
		// Red is the lowest byte.
		unsigned char rgb[3] = {c, c >> 8, c >> 16};
		fwrite(rgb, 1, 3, f);
	}
	fclose(f);
}

int main(int argc, char** argv) {
	if (argc != 4) return puts("play ROM FRAMES STEPS"), 1;
	struct mLogger logger = {.log = quiet};
	mLogSetDefaultLogger(&logger);
	core = mCoreFind(argv[1]);
	if (!core || !core->init(core)) return puts("not a cartridge"), 1;
	mCoreInitConfig(core, NULL);
	core->setVideoBuffer(core, pixels, W);
	if (!mCoreLoadFile(core, argv[1])) return puts("can't load it"), 1;
	const char* bios = getenv("BIOS");
	if (bios) {
		struct VFile* file = VFileOpen(bios, O_RDONLY);
		if (!file || !core->loadBIOS(core, file, 0)) return puts("can't load the BIOS"), 1;
		core->opts.skipBios = false;
	}
	// A BIOS shows its own pictures first.
	unsigned longest = bios ? 1200 : 120;
	FILE* f = fopen(argv[2], "r");
	if (!f) return puts("no FRAMES"), 1;
	while (count < MOST_FRAMES && fscanf(f, "%x", &expected[count]) == 1) count++;
	fclose(f);
	if (!count) return puts("FRAMES is empty"), 1;
	if (getenv("PROFILE") && !(spent = calloc((ROM_SIZE + IWRAM_SIZE) / 2, sizeof *spent))) return 1;
	const char *film = getenv("FILM"), *step = getenv("STEP");
	counting = spent && (!step || !strcmp(step, "start"));
	char path[1024];
	core->reset(core);
	through_bios = bios != NULL;
	for (unsigned i = LOW; i < TOP; i += 4) core->busWrite32(core, i, UNUSED);

	// Until the first picture.
	do {
		play();
	} while (number() != expected[0] && ++frames < longest);
	if (frames == longest) {
		save("out/stuck.ppm");
		return printf("the first picture isn't what it should be, or never came: see out/stuck.ppm, and pc %08x\n",
			((struct ARMCore*) core->cpu)->gprs[15]), 1;
	}
	printf("%-12s %6.1f ms\n", "start", frames * 16.74);
	int bad = 0;
	if (frames > 12 && !bios) bad = 1, puts("  that's too slow");
	frames = 0;

	char line[256];
	if (!(f = fopen(argv[3], "r"))) return puts("no STEPS"), 1;
	while (fgets(line, sizeof line, f)) {
		char name[32], key[16];
		int n;
		if (*line == '#' || sscanf(line, "%31s %15s %d", name, key, &n) != 3) continue;
		unsigned held = 0;
		for (unsigned k = 0; k < 10; k++) held |= (unsigned) !strcmp(key, KEYS[k]) << k;
		core->setKeys(core, held);
		counting = spent && (!step || !strcmp(step, name));
		double sum = 0;
		unsigned most = 0;
		for (int i = 0; i < n && frames < MOST_FRAMES; i++) {
			unsigned w = play();
			sum += w;
			if (w > most) most = w;
			if (film && frames % 2 == 0) snprintf(path, sizeof path, "%s/%04u.ppm", film, frames / 2), save(path);
			shown[frames++] = number();
		}
		printf("%-12s %4d frames, the longest %5.2f ms, the usual %5.2f ms\n", name, n, ms(most), ms(sum / n));
		// It's 16.74 ms from one picture to the next.
		if (ms(most) > 16.7) bad = 1, puts("  that's more than there is");
	}
	fclose(f);

	// How many pictures after a button is pressed it shows, always the same number if none is late.
	unsigned late = 0, least = ~0u;
	for (unsigned l = 0; l < MOST_LATE; l++) {
		unsigned wrong = 0;
		for (unsigned i = 0; i < count && i + l < frames; i++) wrong += expected[i] != shown[i + l];
		if (wrong < least) least = wrong, late = l;
	}
	printf("%u pictures, %u of them late or wrong; a button shows %u pictures later\n", count, least, late);
	for (unsigned i = 0, said = 0; least && i < count && i + late < frames && said < 8; i++) {
		if (expected[i] != shown[i + late]) printf("  picture %u\n", i), said++;
	}
	unsigned low = LOW;
	while (low < TOP && core->busRead32(core, low) == UNUSED) low += 4;
	// A BIOS clears the memory first.
	if (!bios) printf("the stack: %u bytes at most\n", TOP - low);
	if (spent && (f = fopen(getenv("PROFILE"), "w"))) {
		for (unsigned i = 0; i < (ROM_SIZE + IWRAM_SIZE) / 2; i++) {
			unsigned at = i * 2 < ROM_SIZE ? 0x08000000 + i * 2 : 0x03000000 + i * 2 - ROM_SIZE;
			if (spent[i]) fprintf(f, "%08x %u\n", at, spent[i]);
		}
		fclose(f);
	}
	return bad || least;
}
