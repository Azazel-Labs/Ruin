// Plays the game in melonDS's core with no window: `play GAME PICTURES`. PICTURES is what examples/pictures.rs writes:
// what's done in each frame, and a number for the picture that both screens should show then. It fails if a picture is
// wrong, or if more than a few are late, or if a note doesn't sound. The emulator starts it without anything of
// Nintendo's: its BIOS is a free one and its settings are made up. `FILM=folder` saves every other picture, `SOUND=file`
// what's heard, as 16-bit samples for two ears at 48,000 a second, and `LOG=1` shows what the emulator says.
#include "Args.h"
#include "NDS.h"
#include "NDSCart.h"
#include "Platform.h"
#include <chrono>
#include <cmath>
#include <condition_variable>
#include <cstdarg>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <mutex>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

using namespace melonDS;

// What the emulator asks of the computer it runs on. The game has no files, network, microphone or camera.
namespace melonDS::Platform {
struct FileHandle {};
struct DynamicLibrary {};
struct AACDecoder {};
struct Thread { std::thread run; };
struct Mutex { std::mutex lock; };
struct Semaphore {
	std::mutex lock;
	std::condition_variable up;
	int count = 0;
};

static bool stopped;
void SignalStop(StopReason why, void*) { printf("the console stopped: %d\n", why), stopped = true; }
void Log(LogLevel level, const char* format, ...) {
	static const bool all = getenv("LOG");
	if (!all && level < LogLevel::Error && !strstr(format, "%s\n")) return;
	va_list args;
	va_start(args, format);
	vprintf(format, args);
	va_end(args);
}

std::string GetLocalFilePath(const std::string& name) { return name; }
FileHandle* OpenFile(const std::string&, FileMode) { return nullptr; }
FileHandle* OpenLocalFile(const std::string&, FileMode) { return nullptr; }
bool FileExists(const std::string&) { return false; }
bool LocalFileExists(const std::string&) { return false; }
bool CheckFileWritable(const std::string&) { return false; }
bool CheckLocalFileWritable(const std::string&) { return false; }
bool CloseFile(FileHandle*) { return true; }
bool IsEndOfFile(FileHandle*) { return true; }
bool FileReadLine(char*, int, FileHandle*) { return false; }
u64 FilePosition(FileHandle*) { return 0; }
bool FileSeek(FileHandle*, s64, FileSeekOrigin) { return false; }
void FileRewind(FileHandle*) {}
u64 FileRead(void*, u64, u64, FileHandle*) { return 0; }
bool FileFlush(FileHandle*) { return false; }
u64 FileWrite(const void*, u64, u64, FileHandle*) { return 0; }
u64 FileWriteFormatted(FileHandle*, const char*, ...) { return 0; }
u64 FileLength(FileHandle*) { return 0; }

Thread* Thread_Create(std::function<void()> f) { return new Thread {std::thread(f)}; }
void Thread_Free(Thread* t) { delete t; }
void Thread_Wait(Thread* t) { t->run.join(); }
Semaphore* Semaphore_Create() { return new Semaphore; }
void Semaphore_Free(Semaphore* s) { delete s; }
void Semaphore_Reset(Semaphore* s) {
	std::lock_guard held(s->lock);
	s->count = 0;
}
void Semaphore_Wait(Semaphore* s) {
	std::unique_lock held(s->lock);
	s->up.wait(held, [&] { return s->count > 0; });
	s->count--;
}
bool Semaphore_TryWait(Semaphore* s, int ms) {
	std::unique_lock held(s->lock);
	if (!s->up.wait_for(held, std::chrono::milliseconds(ms), [&] { return s->count > 0; })) return false;
	s->count--;
	return true;
}
void Semaphore_Post(Semaphore* s, int count) {
	std::lock_guard held(s->lock);
	s->count += count;
	s->up.notify_all();
}
Mutex* Mutex_Create() { return new Mutex; }
void Mutex_Free(Mutex* m) { delete m; }
void Mutex_Lock(Mutex* m) { m->lock.lock(); }
void Mutex_Unlock(Mutex* m) { m->lock.unlock(); }
bool Mutex_TryLock(Mutex* m) { return m->lock.try_lock(); }
void Sleep(u64) {}
u64 GetMSCount() { return 0; }
u64 GetUSCount() { return 0; }

void WriteNDSSave(const u8*, u32, u32, u32, void*) {}
void WriteGBASave(const u8*, u32, u32, u32, void*) {}
void WriteFirmware(const Firmware&, u32, u32, void*) {}
void WriteDateTime(int, int, int, int, int, int, void*) {}
void MP_Begin(void*) {}
void MP_End(void*) {}
int MP_SendPacket(u8*, int, u64, void*) { return 0; }
int MP_RecvPacket(u8*, u64*, void*) { return 0; }
int MP_SendCmd(u8*, int, u64, void*) { return 0; }
int MP_SendReply(u8*, int, u64, u16, void*) { return 0; }
int MP_SendAck(u8*, int, u64, void*) { return 0; }
int MP_RecvHostPacket(u8*, u64*, void*) { return 0; }
u16 MP_RecvReplies(u8*, u64, u16, void*) { return 0; }
int Net_SendPacket(u8*, int, void*) { return 0; }
int Net_RecvPacket(u8*, void*) { return 0; }
void Camera_Start(int, void*) {}
void Camera_Stop(int, void*) {}
void Camera_CaptureFrame(int, u32*, int, int, bool, void*) {}
void Mic_Start(void*) {}
void Mic_Stop(void*) {}
int Mic_ReadInput(s16*, int, void*) { return 0; }
AACDecoder* AAC_Init() { return nullptr; }
void AAC_DeInit(AACDecoder*) {}
bool AAC_Configure(AACDecoder*, int, int) { return false; }
bool AAC_DecodeFrame(AACDecoder*, const void*, int, void*, int) { return false; }
bool Addon_KeyDown(KeyType, void*) { return false; }
void Addon_RumbleStart(u32, void*) {}
void Addon_RumbleStop(void*) {}
float Addon_MotionQuery(MotionQueryType, void*) { return 0; }
DynamicLibrary* DynamicLibrary_Load(const char*) { return nullptr; }
void DynamicLibrary_Unload(DynamicLibrary*) {}
void* DynamicLibrary_LoadFunction(DynamicLibrary*, const char*) { return nullptr; }
}

enum { W = 256, H = 192, GAP = 12, MOST_LATE = 8, MOST_KEPT = 6, RATE = 48000, HEARD = RATE / 5 };
static std::unique_ptr<NDS> console;
static std::vector<s16> sound;
static int bad;

static u32 pixel(int screen, int i) {
	return console->GPU.Framebuffer[console->GPU.FrontBuffer][screen][i];
}

// FNV-1a of both screens' colors, as examples/pictures.rs has it. Blue is the lowest byte.
static u32 number() {
	u32 n = 0x811c9dc5;
	for (int i = 0; i < 2 * W * H; i++) {
		u32 c = pixel(i / (W * H), i % (W * H));
		n = (n ^ ((c >> 19 & 31) | (c >> 11 & 31) << 5 | (c >> 3 & 31) << 10 | 0x8000)) * 0x01000193;
	}
	return n;
}

// The two screens one above the other.
static void save(const std::string& path) {
	std::ofstream f(path, std::ios::binary);
	f << "P6 " << W << " " << 2 * H + GAP << " 255\n";
	for (int row = 0; row < 2 * H + GAP; row++) {
		for (int i = 0; i < W; i++) {
			int at = row < H ? row : row - H - GAP;
			u32 c = at < 0 ? 0x202024 : pixel(row >= H, at * W + i);
			// The console has 32 steps of each color, and the last of them is as bright as it gets.
			char rgb[3] = {char((c >> 19 & 31) * 255 / 31), char((c >> 11 & 31) * 255 / 31), char((c >> 3 & 31) * 255 / 31)};
			f.write(rgb, 3);
		}
	}
}

static u32 frame(u32 held, int x, int y) {
	console->SetKeyMask(~held & 0xfff);
	if (x < 0) console->ReleaseScreen();
	else console->TouchScreen(x, y);
	console->RunFrame();
	s16 heard[2 * 1024];
	while (int n = console->SPU.ReadOutput(heard, 1024)) sound.insert(sound.end(), heard, heard + 2 * n);
	if (Platform::stopped) exit(1);
	return number();
}

// How much of a frequency there was in the last moments.
static double loud(double hz) {
	double c = 0, s = 0;
	for (int i = 0; i < HEARD; i++) {
		double v = sound[sound.size() - 2 * HEARD + 2 * i], at = 2 * M_PI * hz * i / RATE;
		c += v * cos(at), s += v * sin(at);
	}
	return 2 * std::hypot(c, s) / HEARD;
}

static void hear(size_t note, const std::vector<double>& pitches) {
	size_t loudest = 0;
	for (size_t i = 0; i < pitches.size(); i++) {
		if (loud(pitches[i]) > loud(pitches[loudest])) loudest = i;
	}
	double how = loud(pitches[loudest]);
	printf("note %zu sounds as note %zu, this loud: %.0f\n", note, loudest, how);
	if (loudest != note || how < 100) bad = 1, puts("  that's wrong");
}

int main(int argc, char** argv) {
	setvbuf(stdout, nullptr, _IONBF, 0);
	if (argc != 3) return puts("play GAME PICTURES"), 1;
	std::ifstream f(argv[1], std::ios::binary);
	std::vector<char> game((std::istreambuf_iterator<char>(f)), {});
	if (game.empty()) return puts("no GAME"), 1;
	console = std::make_unique<NDS>(NDSArgs {});
	auto cart = NDSCart::ParseROM((const u8*) game.data(), game.size());
	if (!cart) return puts("the emulator doesn't take it for a game"), 1;
	console->Reset();
	console->SetNDSCart(std::move(cart));
	console->SetupDirectBoot("xylophone.nds");
	console->Start();

	std::ifstream pictures(argv[2]);
	std::string line, word;
	const char* film = getenv("FILM");
	std::vector<u32> expected, shown;
	size_t from = 0;
	std::vector<std::string> steps;
	std::string step = "start";
	while (std::getline(pictures, line)) {
		std::istringstream in(line);
		in >> word;
		if (word == "step") {
			std::getline(in >> std::ws, step);
			printf("%s\n", step.c_str());
		} else if (word == "hear") {
			size_t note;
			in >> note;
			std::vector<double> pitches;
			for (double p; in >> p;) pitches.push_back(p);
			hear(note, pitches);
		} else if (word == "shot") {
			in >> word;
			save("out/" + word + ".ppm");
		} else if (word == "frame") {
			u32 held, what;
			int x, y;
			in >> held >> x >> y >> std::hex >> what;
			if (expected.empty()) {
				int n = 0;
				while (frame(0, -1, -1) != what && ++n < 240) {}
				printf("the first picture took %d frames\n", n);
				if (n == 240) return save("out/stuck.ppm"), puts("  or never came: see out/stuck.ppm"), 1;
				from = sound.size() / 2;
			}
			expected.push_back(what), steps.push_back(step);
			shown.push_back(frame(held, x, y));
			if (film && shown.size() % 2) {
				char name[32];
				snprintf(name, sizeof name, "/%04zu.ppm", shown.size() / 2);
				save(film + std::string(name));
				// For scripts/webp-anim.py, which shows where the stylus is.
				if (x >= 0) std::ofstream(film + std::string("/fingers.txt"), std::ios::app)
					<< shown.size() / 2 << " " << x << " " << H + GAP + y << "\n";
			}
		}
	}

	// How many pictures after a button is pressed it shows: always the same number, if none is late.
	size_t least = ~0, late = 0;
	for (size_t l = 0; l < MOST_LATE; l++) {
		size_t wrong = 0;
		for (size_t i = 0; i + l < shown.size(); i++) wrong += expected[i] != shown[i + l];
		if (wrong < least) least = wrong, late = l;
	}
	size_t kept = 0, wrong = 0;
	for (size_t i = 0; i + late < shown.size(); i++) {
		if (expected[i] == shown[i + late]) continue;
		// Where much is new at once, the last picture may stay for one more turn.
		if (i && shown[i + late] == expected[i - 1] && (i < 2 || expected[i - 1] == shown[i + late - 1])) kept++;
		else if (wrong++ < 12) printf("  picture %zu is wrong, in \"%s\"\n", i, steps[i].c_str());
	}
	printf("%zu pictures, %zu of them wrong and %zu a turn late; a button shows %zu pictures later\n", shown.size(), wrong,
		kept, late);
	if (wrong || kept > MOST_KEPT) bad = 1;

	// The first chip's stack is in its quick memory, and goes down from here.
	int top = 0x3b80, low = top;
	for (int i = top, unused = 0; i > 0 && unused < 256; i--) {
		if (console->ARM9.DTCM[i - 1]) low = i - 1, unused = 0;
		else unused++;
	}
	printf("the stack: %d bytes at most\n", top - low);
	if (const char* to = getenv("SOUND")) {
		std::ofstream(to, std::ios::binary).write((const char*) (sound.data() + from * 2), (sound.size() - from * 2) * 2);
	}
	return bad;
}
