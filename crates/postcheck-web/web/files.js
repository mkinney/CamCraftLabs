// The size limit of a program file. Original code, the same as the nc-lint page's (CamCraftLabs#379).

// Largest file that the page reads, in MB of 1024 x 1024 bytes: the same as src/abi.rs
// MAX_PROGRAM_BYTES (tests/input.rs compares them).
export const MAX_FILE_MB = 64;

// What the page says for a file over the limit, or null. The size comes from the file's entry, so
// the page asks this before it reads any of the file.
export function tooLarge(file) {
  if (file.size <= MAX_FILE_MB * 1024 * 1024) return null;
  return `${file.name} is larger than ${MAX_FILE_MB} MB, the most this page reads. It was not read.`;
}
