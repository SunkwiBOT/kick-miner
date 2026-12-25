// ! Every picture of an app's logo, drawn from its one source, `ui/public/logo.svg`: a drawing of
// whole-pixel rectangles, its `viewBox` the drawing's exact box.
//
//   node vendor/miner-kit/ui/app-icons.mjs                      from the app: every file of its own
//   node app-icons.mjs <logo.svg> icon <pixels> <out.png>       one square icon
//   node app-icons.mjs <logo.svg> logo <pixels wide> <out.png>  one logo, cropped to the drawing
//
// A logo is cropped to its drawing. An icon is square because its format is: the drawing touches the
// left and right edges and is centred in height. Three icons alone keep a margin, as small as their
// cut allows: Android cuts a maskable icon to its shape, down to a circle of 80 % of its width; iOS
// rounds the corners of an apple-touch-icon; Discord cuts an avatar to a circle. The first two also
// get the page's own background, since transparency shows there as black or white.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { deflateSync } from "node:zlib";

const MASKABLE_SAFE_RADIUS = 0.4;
// ! iOS rounds a corner over 22.37 % of the icon's width.
const TOUCH_CORNER = 0.2237;

const ICONS = {
  "src-tauri/icons/16x16.png": 16,
  "src-tauri/icons/24x24.png": 24,
  "src-tauri/icons/32x32.png": 32,
  "src-tauri/icons/48x48.png": 48,
  "src-tauri/icons/64x64.png": 64,
  "src-tauri/icons/128x128.png": 128,
  "src-tauri/icons/128x128@2x.png": 256,
  "src-tauri/icons/512x512.png": 512,
  "src-tauri/icons/icon.png": 512,
  "ui/public/favicon.png": 32,
  "ui/public/icon-192.png": 192,
  "ui/public/app-icon.png": 512,
};
const BRAND_ICONS = { "icon.png": 256, "icon@2x.png": 512 };
const LOGOS = { "miner-core/assets/notify-test/logo.png": 256 };
const ICO_SIZES = [16, 24, 32, 48, 64, 256];
const AVATAR = "ui/public/avatar.png";
const ICNS = {
  ic07: 128,
  ic08: 256,
  ic09: 512,
  ic10: 1024,
  ic11: 32,
  ic12: 64,
  ic13: 256,
  ic14: 512,
};

const attribute = (tag, name) => tag.match(new RegExp(`\\s${name}="([^"]+)"`))?.[1];
const colour = (hex) => [1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16));

export const readMark = (path) => {
  const svg = readFileSync(path, "utf8");
  const [left, top, width, height] = attribute(svg, "viewBox").split(" ").map(Number);
  const rects = svg.match(/<rect\s[^>]*>/g).map((tag) => ({
    x: Number(attribute(tag, "x")) - left,
    y: Number(attribute(tag, "y")) - top,
    width: Number(attribute(tag, "width")),
    height: Number(attribute(tag, "height")),
    rgb: colour(attribute(tag, "fill")),
  }));
  const touches =
    Math.min(...rects.map((r) => r.x)) === 0 &&
    Math.min(...rects.map((r) => r.y)) === 0 &&
    Math.max(...rects.map((r) => r.x + r.width)) === width &&
    Math.max(...rects.map((r) => r.y + r.height)) === height;

  if (!touches) {
    throw new Error(`${path}: its viewBox is not the drawing's exact box`);
  }

  return { width, height, rects };
};

// ! Where each grid line falls: whole pixels, and the same widths from both sides when the size is no
// multiple of the grid (24 px), so that a symmetric drawing stays symmetric.
const gridLines = (cells, length) =>
  Array.from({ length: cells + 1 }, (_, line) =>
    line * 2 <= cells
      ? Math.round((line * length) / cells)
      : length - Math.round(((cells - line) * length) / cells),
  );

const draw = (mark, width, height, drawn, background) => {
  const pixels = Buffer.alloc(width * height * 4);
  const fill = (left, top, right, bottom, [red, green, blue]) => {
    for (let y = top; y < bottom; y += 1) {
      for (let x = left; x < right; x += 1) {
        pixels.writeUInt32BE(
          ((red << 24) | (green << 16) | (blue << 8) | 255) >>> 0,
          (y * width + x) * 4,
        );
      }
    }
  };
  const tall = Math.round((drawn * mark.height) / mark.width);
  const left = Math.round((width - drawn) / 2);
  const top = Math.round((height - tall) / 2);
  const columns = gridLines(mark.width, drawn);
  const rows = gridLines(mark.height, tall);

  if (background) {
    fill(0, 0, width, height, colour(background));
  }

  for (const r of mark.rects) {
    fill(
      left + columns[r.x],
      top + rows[r.y],
      left + columns[r.x + r.width],
      top + rows[r.y + r.height],
      r.rgb,
    );
  }

  return png(width, height, pixels);
};

const CRC_TABLE = Uint32Array.from({ length: 256 }, (_, byte) => {
  let value = byte;

  for (let bit = 0; bit < 8; bit += 1) {
    value = value & 1 ? 0xedb88320 ^ (value >>> 1) : value >>> 1;
  }

  return value >>> 0;
});

const crc32 = (data) => {
  let value = 0xffffffff;

  for (const byte of data) {
    value = CRC_TABLE[(value ^ byte) & 255] ^ (value >>> 8);
  }

  return (value ^ 0xffffffff) >>> 0;
};

const uint32 = (value) => {
  const bytes = Buffer.alloc(4);

  bytes.writeUInt32BE(value);

  return bytes;
};

const png = (width, height, pixels) => {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, "latin1"), data]);

    return Buffer.concat([uint32(data.length), body, uint32(crc32(body))]);
  };
  const rows = Buffer.alloc(height * (width * 4 + 1));

  for (let y = 0; y < height; y += 1) {
    pixels.copy(rows, y * (width * 4 + 1) + 1, y * width * 4, (y + 1) * width * 4);
  }

  return Buffer.concat([
    Buffer.from("89504e470d0a1a0a", "hex"),
    chunk("IHDR", Buffer.concat([uint32(width), uint32(height), Buffer.from([8, 6, 0, 0, 0])])),
    chunk("IDAT", deflateSync(rows, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
};

export const icon = (mark, size) => draw(mark, size, size, size);

export const logo = (mark, width) =>
  draw(mark, width, Math.round((width * mark.height) / mark.width), width);

// ! The largest whole number of pixels per grid pixel whose corners all stay in the shape.
const inside = (mark, size, background, holds) => {
  let scale = Math.floor(size / mark.width);

  while (!holds((scale * mark.width) / 2, (scale * mark.height) / 2)) {
    scale -= 1;
  }

  return draw(mark, size, size, scale * mark.width, background);
};

const maskableIcon = (mark, size, background) =>
  inside(mark, size, background, (x, y) => Math.hypot(x, y) <= MASKABLE_SAFE_RADIUS * size);

const avatar = (mark, size) => inside(mark, size, null, (x, y) => Math.hypot(x, y) <= size / 2);

const touchIcon = (mark, size, background) => {
  const corner = TOUCH_CORNER * size;
  const straight = size / 2 - corner;

  return inside(
    mark,
    size,
    background,
    (x, y) => Math.hypot(Math.max(x - straight, 0), Math.max(y - straight, 0)) <= corner,
  );
};

const ico = (mark) => {
  const images = ICO_SIZES.map((size) => icon(mark, size));
  const head = Buffer.alloc(6 + 16 * images.length);
  let offset = head.length;

  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(images.length, 4);

  for (const [index, image] of images.entries()) {
    const at = 6 + 16 * index;

    head.writeUInt8(ICO_SIZES[index] % 256, at);
    head.writeUInt8(ICO_SIZES[index] % 256, at + 1);
    head.writeUInt16LE(1, at + 4);
    head.writeUInt16LE(32, at + 6);
    head.writeUInt32LE(image.length, at + 8);
    head.writeUInt32LE(offset, at + 12);
    offset += image.length;
  }

  return Buffer.concat([head, ...images]);
};

const icns = (mark) => {
  const chunk = (type, data) =>
    Buffer.concat([Buffer.from(type, "latin1"), uint32(data.length + 8), data]);
  const images = Object.entries(ICNS).map(([type, size]) => chunk(type, icon(mark, size)));
  const contents = chunk("TOC ", Buffer.concat(images.map((image) => image.subarray(0, 8))));

  return chunk("icns", Buffer.concat([contents, ...images]));
};

const appPictures = (root) => {
  const mark = readMark(join(root, "ui/public/logo.svg"));
  const manifest = JSON.parse(readFileSync(join(root, "ui/public/manifest.webmanifest"), "utf8"));
  const component = readdirSync(join(root, "custom_components")).find((name) =>
    existsSync(join(root, "custom_components", name, "manifest.json")),
  );

  if (!component) {
    throw new Error("custom_components/ holds no integration (a folder with a manifest.json)");
  }

  const brand = Object.entries(BRAND_ICONS).map(([name, size]) => [
    `custom_components/${component}/brand/${name}`,
    size,
  ]);

  return new Map([
    ...[...Object.entries(ICONS), ...brand].map(([path, size]) => [path, icon(mark, size)]),
    ...Object.entries(LOGOS).map(([path, width]) => [path, logo(mark, width)]),
    [AVATAR, avatar(mark, 256)],
    ["src-tauri/icons/icon.ico", ico(mark)],
    ["src-tauri/icons/icon.icns", icns(mark)],
    ["ui/public/apple-touch-icon.png", touchIcon(mark, 180, manifest.background_color)],
    ["ui/public/icon-maskable-512.png", maskableIcon(mark, 512, manifest.background_color)],
  ]);
};

const save = (path, data) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, data);
};

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [source, shape, pixels, out] = process.argv.slice(2);

  if (source) {
    save(out, { icon, logo }[shape](readMark(source), Number(pixels)));
  } else {
    for (const [path, data] of appPictures(process.cwd())) {
      save(join(process.cwd(), path), data);
    }
  }
}
