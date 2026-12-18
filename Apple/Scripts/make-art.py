#!/usr/bin/env python3
"""Draws the Apple apps' brand art from the Dolisty mark (the brand book's
geometry, _Assets/dolisty-icon.svg), so nothing here is hand-exported:

  * the iPhone and iPad app icon (full-bleed red, iOS rounds it),
  * the Mac app icon in every size (the macOS rounded square with its
    margin and shadow),
  * the disk image's background (1x and 2x) and volume icon.

    python3 Apple/Scripts/make-art.py      (needs Pillow)
"""
import io
import json
import os
import struct

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

here = os.path.dirname(os.path.abspath(__file__))
apple = os.path.dirname(here)
root = os.path.dirname(apple)
fonts = os.path.join(root, 'Native', 'assets', 'fonts')

RED = (232, 50, 31)
RED_TOP = (241, 78, 58)
RED_BOTTOM = (214, 40, 22)
INK = (28, 23, 24)
PAPER = (246, 243, 243)
SS = 4  # supersampling


def mark(size, color=(255, 255, 255, 255)):
    """The mark (ring with a gap, and the tick) on a transparent square,
    in the 120-unit box of the SVG."""
    big = size * SS
    k = big / 120.0
    ring = Image.new('L', (big, big), 0)
    d = ImageDraw.Draw(ring)
    cx, cy, r, w = 56 * k, 70 * k, 34 * k, 12 * k
    d.ellipse([cx - r - w / 2, cy - r - w / 2, cx + r + w / 2, cy + r + w / 2], fill=255)
    d.ellipse([cx - r + w / 2, cy - r + w / 2, cx + r - w / 2, cy + r - w / 2], fill=0)
    gap = Image.new('L', (big, big), 255)
    ImageDraw.Draw(gap).line([(64 * k, 66 * k), (98 * k, 4.8 * k)], fill=0, width=int(23 * k))
    ring = ImageChops.multiply(ring, gap)
    tick = Image.new('L', (big, big), 0)
    td = ImageDraw.Draw(tick)
    pts = [(40 * k, 63 * k), (54 * k, 84 * k), (94 * k, 12 * k)]
    td.line(pts, fill=255, width=int(w), joint='curve')
    for x, y in pts:
        td.ellipse([x - w / 2, y - w / 2, x + w / 2, y + w / 2], fill=255)
    alpha = ImageChops.lighter(ring, tick).resize((size, size), Image.LANCZOS)
    out = Image.new('RGBA', (size, size), color[:3] + (0,))
    out.putalpha(alpha)
    return out


def gradient(size, top, bottom):
    g = Image.new('RGB', (1, 256))
    for y in range(256):
        t = y / 255
        g.putpixel((0, y), tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(3)))
    return g.resize((size, size), Image.BICUBIC)


def place_mark(canvas, box, size):
    """The icon's mark: the SVG's translate(19 17) scale(.7) inside `box`."""
    x0, y0, s = box
    m = mark(int(size * 0.7))
    canvas.alpha_composite(m, (int(x0 + 19 / 120 * s), int(y0 + 17 / 120 * s)))


def ios_icon():
    s = 1024
    im = gradient(s, RED_TOP, RED_BOTTOM).convert('RGBA')
    place_mark(im, (0, 0, s), s)
    return im.convert('RGB')  # iOS icons have no transparency


def mac_icon(s=1024):
    """Apple's macOS icon grid: an 824-point rounded square, 100 in from
    the edges, with a soft drop shadow."""
    big = s * SS
    inset, body, radius = 100 / 1024, 824 / 1024, 185 / 1024
    shape = Image.new('L', (big, big), 0)
    ImageDraw.Draw(shape).rounded_rectangle(
        [big * inset, big * inset, big * (inset + body), big * (inset + body)], radius=big * radius, fill=255)
    shape = shape.resize((s, s), Image.LANCZOS)
    shadow = Image.new('RGBA', (s, s), (0, 0, 0, 0))
    sh = shape.point(lambda v: v * 0.32)
    shadow.putalpha(sh.filter(ImageFilter.GaussianBlur(s * 0.012)))
    shadow = ImageChops.offset(shadow, 0, int(s * 0.01))
    face = gradient(s, RED_TOP, RED_BOTTOM).convert('RGBA')
    # A faint highlight along the top edge.
    hl = Image.new('L', (s, s), 0)
    ImageDraw.Draw(hl).rectangle([0, 0, s, int(s * (inset + 0.012))], fill=60)
    hl = hl.filter(ImageFilter.GaussianBlur(s * 0.01))
    face = Image.composite(Image.new('RGBA', (s, s), (255, 255, 255, 255)), face, hl)
    face.putalpha(shape)
    out = Image.new('RGBA', (s, s), (0, 0, 0, 0))
    out.alpha_composite(shadow)
    out.alpha_composite(face)
    m_shadow = Image.new('RGBA', (s, s), (0, 0, 0, 0))
    place_mark(m_shadow, (s * inset, s * inset, s * body), s * body)
    a = m_shadow.getchannel('A').point(lambda v: v * 0.25).filter(ImageFilter.GaussianBlur(s * 0.006))
    dark = Image.new('RGBA', (s, s), (90, 10, 0, 0))
    dark.putalpha(ImageChops.offset(a, 0, int(s * 0.006)))
    out.alpha_composite(dark)
    place_mark(out, (s * inset, s * inset, s * body), s * body)
    return out


def png(im):
    b = io.BytesIO()
    im.save(b, 'PNG', optimize=True)
    return b.getvalue()


def packbits(channel):
    """The icns run-length coding of one 8-bit channel."""
    out, lit, i, n = bytearray(), bytearray(), 0, len(channel)
    while i < n:
        run = 1
        while i + run < n and run < 130 and channel[i + run] == channel[i]:
            run += 1
        if run >= 3:
            if lit:
                out += bytes([len(lit) - 1]) + lit
                lit = bytearray()
            out += bytes([run + 0x7D, channel[i]])
            i += run
        else:
            lit.append(channel[i])
            i += 1
            if len(lit) == 128:
                out += bytes([127]) + lit
                lit = bytearray()
    if lit:
        out += bytes([len(lit) - 1]) + lit
    return bytes(out)


def argb(im):
    """An ic04/ic05 entry: 'ARGB', then each channel run-length coded. The
    trailing zero byte keeps Apple silicon from dropping the last run."""
    a, r, g, b = (im.getchannel(c).tobytes() for c in 'ARGB')
    return b'ARGB' + packbits(a) + packbits(r) + packbits(g) + packbits(b) + b'\x00'


def icon_at(master, px):
    """The icon at `px` pixels: a large one is scaled from the master, a
    small one drawn at twice its size first so the mark stays crisp."""
    src = master if px >= 256 else mac_icon(max(px * 2, 64))
    return src.resize((px, px), Image.LANCZOS)


def write_icns(path, master):
    """An .icns laid out the way iconutil writes one: PNGs from 32 to 1024
    pixels, and the 16 and 32 pixel (1x) icons as ARGB. icp4, icp5 and
    icp6 are 24-bit RGB slots (icp6 is 48 pixels), not PNGs; PNGs in them
    are what Finder, Launchpad and the app switcher drew as a glitch."""
    entries = [(b'ic12', png(icon_at(master, 64))), (b'ic07', png(icon_at(master, 128))),
               (b'ic13', png(icon_at(master, 256))), (b'ic08', png(icon_at(master, 256))),
               (b'ic04', argb(icon_at(master, 16))), (b'ic14', png(icon_at(master, 512))),
               (b'ic09', png(icon_at(master, 512))), (b'ic05', argb(icon_at(master, 32))),
               (b'ic10', png(icon_at(master, 1024))), (b'ic11', png(icon_at(master, 32)))]
    toc = b''.join(tag + struct.pack('>I', len(data) + 8) for tag, data in entries)
    body = b'TOC ' + struct.pack('>I', len(toc) + 8) + toc
    body += b''.join(tag + struct.pack('>I', len(data) + 8) + data for tag, data in entries)
    with open(path, 'wb') as f:
        f.write(b'icns' + struct.pack('>I', len(body) + 8) + body)


def font(name, size):
    return ImageFont.truetype(os.path.join(fonts, name), size)


def dmg_background(scale):
    """660 x 400 points: the logo, the app on the left, an arrow, the
    Applications folder on the right (create-dmg places the icons)."""
    w, h = 660 * scale, 400 * scale
    im = Image.new('RGBA', (w, h), PAPER + (255,))
    d = ImageDraw.Draw(im)
    # A red band at the top with the mark and the name.
    band = 92 * scale
    d.rectangle([0, 0, w, band], fill=RED + (255,))
    m = mark(56 * scale)
    im.alpha_composite(m, (34 * scale, 18 * scale))
    d.text((100 * scale, 46 * scale), 'Dolisty', font=font('BricolageGrotesque-Bold.ttf', 34 * scale),
           fill=(255, 255, 255), anchor='lm')
    d.text((w - 34 * scale, 46 * scale), 'The to-do list where finishing feels like something.',
           font=font('InstrumentSans-Regular.ttf', 13 * scale), fill=(255, 235, 230), anchor='rm')
    # The arrow between the two icons (at x 170 and 490, y 230).
    y = 230 * scale
    x0, x1 = 262 * scale, 398 * scale
    d.line([(x0, y), (x1 - 14 * scale, y)], fill=RED + (255,), width=6 * scale)
    d.polygon([(x1, y), (x1 - 22 * scale, y - 14 * scale), (x1 - 22 * scale, y + 14 * scale)], fill=RED + (255,))
    d.text((w / 2, 350 * scale), 'Drag Dolisty to Applications to install it',
           font=font('InstrumentSans-SemiBold.ttf', 14 * scale), fill=INK, anchor='mm')
    return im.convert('RGB')


def main():
    # The iPhone's icon, and the same on the Apple Watch (which rounds it).
    for platform, kind in (('iOS', 'ios'), ('Watch', 'watchos')):
        icon_set = os.path.join(apple, platform, 'Assets.xcassets', 'AppIcon.appiconset')
        os.makedirs(icon_set, exist_ok=True)
        ios_icon().save(os.path.join(icon_set, 'icon-1024.png'))
        with open(os.path.join(icon_set, 'Contents.json'), 'w') as f:
            json.dump({'images': [{'filename': 'icon-1024.png', 'idiom': 'universal', 'platform': kind, 'size': '1024x1024'}],
                       'info': {'author': 'xcode', 'version': 1}}, f, indent=2)

    master = mac_icon(1024)
    mac_set = os.path.join(apple, 'macOS', 'Assets.xcassets', 'AppIcon.appiconset')
    os.makedirs(mac_set, exist_ok=True)
    images = []
    for size in (16, 32, 128, 256, 512):
        for scale in (1, 2):
            px = size * scale
            name = 'icon-%d@%dx.png' % (size, scale)
            icon_at(master, px).save(os.path.join(mac_set, name), optimize=True)
            images.append({'filename': name, 'idiom': 'mac', 'scale': '%dx' % scale, 'size': '%dx%d' % (size, size)})
    with open(os.path.join(mac_set, 'Contents.json'), 'w') as f:
        json.dump({'images': images, 'info': {'author': 'xcode', 'version': 1}}, f, indent=2)

    for platform in ('iOS', 'Watch', 'macOS'):
        cat = os.path.join(apple, platform, 'Assets.xcassets')
        with open(os.path.join(cat, 'Contents.json'), 'w') as f:
            json.dump({'info': {'author': 'xcode', 'version': 1}}, f, indent=2)
        accent = os.path.join(cat, 'AccentColor.colorset')
        os.makedirs(accent, exist_ok=True)
        comps = {'alpha': '1.000', 'red': '0xE8', 'green': '0x32', 'blue': '0x1F'}
        dark = {'alpha': '1.000', 'red': '0xFF', 'green': '0x5B', 'blue': '0x47'}
        with open(os.path.join(accent, 'Contents.json'), 'w') as f:
            json.dump({'colors': [
                {'color': {'color-space': 'srgb', 'components': comps}, 'idiom': 'universal'},
                {'appearances': [{'appearance': 'luminosity', 'value': 'dark'}],
                 'color': {'color-space': 'srgb', 'components': dark}, 'idiom': 'universal'}],
                'info': {'author': 'xcode', 'version': 1}}, f, indent=2)

    dmg = os.path.join(apple, 'Scripts', 'dmg')
    os.makedirs(dmg, exist_ok=True)
    dmg_background(1).save(os.path.join(dmg, 'background.png'), optimize=True)
    dmg_background(2).save(os.path.join(dmg, 'background@2x.png'), optimize=True)
    write_icns(os.path.join(dmg, 'VolumeIcon.icns'), master)

    # The Mac app (the Rust desktop app, Native/packaging/macos) uses the
    # same icon and the same volume icon.
    mac = os.path.join(root, 'Native', 'packaging', 'macos')
    write_icns(os.path.join(mac, 'Dolisty.icns'), master)
    write_icns(os.path.join(mac, 'dmg', 'VolumeIcon.icns'), master)
    print('Wrote the app icons, the accent colour and the disk image art.')


if __name__ == '__main__':
    main()
