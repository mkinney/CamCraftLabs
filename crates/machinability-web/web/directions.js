// The tool directions value that the page sends to the checker (CamCraftLabs#261, #328): the CLI's
// --directions names of machinability::settings::parse_directions. Our own code. Kept apart from
// app.js so that the Node test sends exactly what the page sends.

// choice: the value of the "Tool directions" <select>; rotary: "a" or "b"; reclamp: true or false.
// The 4-axis choice adds the rotary axis and the re-clamp of its ends; the others are sent as is.
export function directionsValue(choice, rotary, reclamp) {
  if (choice !== "4axis") return choice;
  return `4axis-${rotary}${reclamp ? "-reclamp" : ""}`;
}
