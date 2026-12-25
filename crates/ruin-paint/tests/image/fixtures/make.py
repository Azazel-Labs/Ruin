# Makes the image fixtures, and what each decodes to by Pillow, as raw straight-alpha RGBA (`<name>.rgba`):
# the decoders are checked against an implementation that isn't theirs. Run from anywhere:
#
#   python crates/ruin-paint/tests/image/fixtures/make.py
#
# Needs Pillow 11 or later. The BC files are written by hand (random blocks, seeded), and Pillow decodes them; but
# bc6h.bin, which imagecodecs does (that's bcdec), as Pillow makes 8 bits of its half floats. Without it, it's left alone.
import os
import random
import struct

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
rng = random.Random(7)


def out(name):
    return os.path.join(HERE, name)


def expect(name, image):
    with open(out(name + ".rgba"), "wb") as f:
        f.write(image.convert("RGBA").tobytes())


# A 13 by 11 picture, odd sizes so no row is a whole number of blocks, with alpha from opaque to clear.
W, H = 13, 11
base = Image.new("RGBA", (W, H))
for y in range(H):
    for x in range(W):
        base.putpixel((x, y), (x * 19 % 256, y * 23 % 256, (x * y * 7) % 256, 255 if x < 6 else (y * 25) % 256))

files = {
    "rgba.png": (base, {}),
    "rgb.png": (base.convert("RGB"), {}),
    "gray.png": (base.convert("L"), {}),
    "gray_alpha.png": (base.convert("LA"), {}),
    "palette.png": (base.convert("RGB").convert("P", palette=Image.ADAPTIVE, colors=16), {"transparency": 3}),
    "rgba.qoi": (base, {}),
    "rgb.bmp": (base.convert("RGB"), {}),
    "palette.bmp": (base.convert("RGB").convert("P", palette=Image.ADAPTIVE, colors=16), {}),
    "mono.bmp": (base.convert("1"), {}),
    "rgba.tga": (base, {"compression": None}),
    "rgba_rle.tga": (base, {"compression": "tga_rle"}),
    "rgb.tga": (base.convert("RGB"), {}),
    "gray.tga": (base.convert("L"), {}),
    "palette.tga": (base.convert("RGB").convert("P", palette=Image.ADAPTIVE, colors=16), {}),
    "rgba.dds": (base, {}),
}
for name, (image, options) in files.items():
    image.save(out(name), **options)
    expect(name, Image.open(out(name)))

# 16 bits a channel, which the decoder takes down to 8.
Image.frombytes("I;16", (W, H), bytes(rng.randrange(256) for _ in range(W * H * 2))).save(out("gray16.png"))
expect("gray16.png", Image.open(out("gray16.png")).point(lambda v: v / 256).convert("L"))


def dds(name, fourcc, w, h, blocks, dx10=None):
    flags = 0x1 | 0x2 | 0x4 | 0x1000 | 0x80000
    linear = len(blocks)
    header = struct.pack("<4sIIIIIII", b"DDS ", 124, flags, h, w, linear, 0, 1)
    header += b"\0" * 44
    header += struct.pack("<II4sIIIII", 32, 0x4, fourcc, 0, 0, 0, 0, 0)
    header += struct.pack("<IIIII", 0x1000, 0, 0, 0, 0)
    if dx10 is not None:
        header += struct.pack("<IIIII", dx10, 3, 0, 1, 0)
    with open(out(name), "wb") as f:
        f.write(header + blocks)
    expect(name, Image.open(out(name)))


def random_blocks(n, size):
    return bytes(rng.randrange(256) for _ in range(n * size))


dds("bc1.dds", b"DXT1", 16, 16, random_blocks(16, 8))
dds("bc2.dds", b"DXT3", 16, 16, random_blocks(16, 16))
dds("bc3.dds", b"DXT5", 16, 16, random_blocks(16, 16))
dds("bc4.dds", b"ATI1", 16, 16, random_blocks(16, 8))
dds("bc5.dds", b"ATI2", 16, 16, random_blocks(16, 16))

# BC7: 16 random blocks of each mode, the mode's bit set and the bits below it clear.
bc7 = bytearray()
for mode in range(8):
    for _ in range(16):
        block = bytearray(random_blocks(1, 16))
        block[0] = (block[0] & ~((2 << mode) - 1) | (1 << mode)) & 0xFF
        bc7 += block
dds("bc7.dds", b"DX10", 64, 32, bytes(bc7), dx10=98)
# Not a whole number of blocks each way: the last column and row are cut.
dds("bc7_cut.dds", b"DX10", 30, 14, bytes(bc7[: 8 * 4 * 16]), dx10=98)


def ktx2(name, vk_format, w, h, level, transfer=2):
    dfd = struct.pack("<IIHHBBBB", 44, 0, 2, 40, 1, 1, transfer, 0) + b"\0" * 32
    index_end = 80 + 24
    dfd_at = index_end
    level_at = (dfd_at + len(dfd) + 15) // 16 * 16
    header = b"\xabKTX 20\xbb\r\n\x1a\n"
    header += struct.pack("<IIIIIIIII", vk_format, 1, w, h, 0, 0, 1, 1, 0)
    header += struct.pack("<IIIIQQ", dfd_at, len(dfd), 0, 0, 0, 0)
    header += struct.pack("<QQQ", level_at, len(level), len(level))
    data = header + dfd
    data += b"\0" * (level_at - len(data)) + level
    with open(out(name), "wb") as f:
        f.write(data)


ktx2("rgba.ktx2", 43, W, H, base.tobytes())
ktx2("bc7.ktx2", 145, 64, 32, bytes(bc7))

# JPEG, GIF and WebP. Lossy files are checked within a few levels of Pillow's decoding, the rest exactly.
smooth = Image.new("RGB", (37, 29))
for y in range(29):
    for x in range(37):
        smooth.putpixel((x, y), (x * 6, y * 8, 255 - x * 3 - y * 2))
lossy = {
    "baseline.jpg": (smooth, {"quality": 95}),
    "progressive.jpg": (smooth, {"quality": 95, "progressive": True}),
    "gray.jpg": (smooth.convert("L"), {"quality": 95}),
    "full.jpg": (smooth, {"quality": 95, "subsampling": 0}),
    "cmyk.jpg": (smooth.convert("CMYK"), {"quality": 95}),
    "lossy.webp": (smooth, {"quality": 95}),
    "lossy_alpha.webp": (base, {"quality": 95}),
}
exact = {
    "lossless.webp": (base, {"lossless": True}),
    "lossless_rgb.webp": (base.convert("RGB"), {"lossless": True}),
    "palette.gif": (base.convert("RGB").convert("P", palette=Image.ADAPTIVE, colors=16), {"transparency": 3}),
}
for name, (image, options) in {**lossy, **exact}.items():
    image.save(out(name), **options)
    expect(name, Image.open(out(name)))

# An animation: the first frame is what's shown. The second differs, so showing it would fail.
frames = [Image.new("RGB", (W, H), c).convert("P") for c in ((200, 30, 40), (20, 30, 200))]
frames[0].save(out("animated.gif"), save_all=True, append_images=frames[1:], duration=100, loop=0)
expect("animated.gif", Image.open(out("animated.gif")))
frames = [Image.new("RGBA", (W, H), c) for c in ((200, 30, 40, 255), (20, 30, 200, 255))]
frames[0].save(out("animated.webp"), save_all=True, append_images=frames[1:], duration=100, lossless=True)
expect("animated.webp", Image.open(out("animated.webp")))

# A GIF whose one frame covers part of its screen: the rest is clear, as browsers show it (Pillow paints it the
# background color instead, so the test checks this one itself).
part = Image.new("RGB", (5, 4), (10, 200, 30)).convert("P")
with open(out("offset.gif"), "wb") as f:
    screen = struct.pack("<6sHHBBB", b"GIF89a", W, H, 0x80, 0, 0) + bytes([10, 200, 30, 0, 0, 0])
    image = struct.pack("<BHHHHB", 0x2C, 3, 2, 5, 4, 0)
    # LZW, minimum code size 2: clear, then 20 pixels of index 0 as single codes, then end.
    codes, bits = [4] + [0] * 20 + [5], []
    width, next_code = 3, 6
    for k, code in enumerate(codes):
        bits += [(code >> b) & 1 for b in range(width)]
        if 0 < k < len(codes) - 1:
            next_code += 1
            if next_code == (1 << width) + 1 and width < 12:
                width += 1
    data = bytes(sum(bit << i for i, bit in enumerate(bits[n : n + 8])) for n in range(0, len(bits), 8))
    f.write(screen + image + bytes([2, len(data)]) + data + b"\0;")

# Each EXIF orientation, which a browser applies: what Pillow's exif_transpose shows.
from PIL import ImageOps  # noqa: E402

for o in range(1, 9):
    exif = Image.Exif()
    exif[0x0112] = o
    base.save(out(f"orient{o}.png"), exif=exif.tobytes())
    expect(f"orient{o}.png", ImageOps.exif_transpose(Image.open(out(f"orient{o}.png"))))
exif = Image.Exif()
exif[0x0112] = 6
smooth.save(out("orient6.jpg"), quality=95, exif=exif.tobytes())
expect("orient6.jpg", ImageOps.exif_transpose(Image.open(out("orient6.jpg"))))

# Six random blocks in each of BC6H's modes and in a code that's none, then their halves.
try:
    import imagecodecs
except ImportError:
    print("bc6h.bin is as it was: imagecodecs isn't installed")
else:
    blocks = b""
    for mode in [0, 1, 2, 6, 10, 14, 18, 22, 26, 30, 3, 7, 11, 15, 19]:
        for _ in range(6):
            block = bytearray(rng.randbytes(16))
            block[0] = block[0] & (0xFC if mode < 2 else 0xE0) | mode
            blocks += block
    count = len(blocks) // 16
    rows = imagecodecs.bcn_decode(blocks, 6, shape=(4, 4 * count, 3))
    halves = rows.reshape(4, count, 4, 3).transpose(1, 0, 2, 3).astype("<f2").tobytes()
    with open(out("bc6h.bin"), "wb") as f:
        f.write(blocks + halves)
