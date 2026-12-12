// A small zip writer for the tests of intent.js (CamCraftLabs#396): it makes a design container
// with a plugin's data.json, as SolidCraft saves one, stored or Deflate. Test code only; the page
// does not load it. Original code; the format is PKWARE's APPNOTE (local headers, central
// directory, end record). Node 20 or later.

import { deflateRawSync } from "node:zlib";

const CRC = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});

function crc32(bytes) {
  let c = 0xffffffff;
  for (const b of bytes) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

const le = (n, size) => {
  const b = Buffer.alloc(size);
  if (size === 2) b.writeUInt16LE(n);
  else b.writeUInt32LE(n);
  return b;
};

// entries: [{name, data (string or bytes), deflate (bool)}]. Gives the zip's bytes.
export function makeZip(entries) {
  const parts = [];
  const central = [];
  let offset = 0;
  for (const e of entries) {
    const data = Buffer.from(e.data);
    const packed = e.deflate ? deflateRawSync(data) : data;
    const name = Buffer.from(e.name);
    const method = e.deflate ? 8 : 0;
    const common = [le(20, 2), le(0, 2), le(method, 2), le(0, 2), le(0, 2), le(crc32(data), 4), le(packed.length, 4), le(data.length, 4), le(name.length, 2), le(0, 2)];
    const local = Buffer.concat([le(0x04034b50, 4), ...common, name, packed]);
    central.push(Buffer.concat([le(0x02014b50, 4), le(20, 2), ...common, le(0, 2), le(0, 2), le(0, 2), le(0, 4), le(offset, 4), name]));
    parts.push(local);
    offset += local.length;
  }
  const dir = Buffer.concat(central);
  const end = Buffer.concat([le(0x06054b50, 4), le(0, 2), le(0, 2), le(entries.length, 2), le(entries.length, 2), le(dir.length, 4), le(offset, 4), le(0, 2)]);
  return new Uint8Array(Buffer.concat([...parts, dir, end]));
}

// The zip `bytes` (one with no comment, as SolidCraft writes it) with more entries after its own.
export function addEntries(bytes, entries) {
  const [a, b] = [Buffer.from(bytes), Buffer.from(makeZip(entries))];
  // {n, size, at}: the count, the length and the place of the central directory.
  const end = (z) => ({ n: z.readUInt16LE(z.length - 12), size: z.readUInt32LE(z.length - 10), at: z.readUInt32LE(z.length - 6) });
  const [ea, eb] = [end(a), end(b)];
  const added = Buffer.from(b.subarray(eb.at, eb.at + eb.size));
  for (let i = 0; i < added.length; i += 46 + added.readUInt16LE(i + 28)) added.writeUInt32LE(added.readUInt32LE(i + 42) + ea.at, i + 42);
  const dir = Buffer.concat([a.subarray(ea.at, ea.at + ea.size), added]);
  const n = le(ea.n + eb.n, 2);
  const tail = Buffer.concat([le(0x06054b50, 4), le(0, 2), le(0, 2), n, n, le(dir.length, 4), le(ea.at + eb.at, 4), le(0, 2)]);
  return new Uint8Array(Buffer.concat([a.subarray(0, ea.at), b.subarray(0, eb.at), dir, tail]));
}
