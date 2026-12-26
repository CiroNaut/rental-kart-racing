// Tracks which keys are currently held down
const held = new Set<string>();

window.addEventListener("keydown", (event) => {
  if (event.code.startsWith("Arrow")) event.preventDefault(); // no page scrolling
  held.add(event.code);
});
window.addEventListener("keyup", (event) => held.delete(event.code));
// If the window loses focus we never see "keyup", so release everything
window.addEventListener("blur", () => held.clear());

function isDown(...codes: string[]): number {
  return codes.some((code) => held.has(code)) ? 1 : 0;
}

export function readInput() {
  return {
    throttle: isDown("KeyW", "ArrowUp") - isDown("KeyS", "ArrowDown"),
    steer: isDown("KeyA", "ArrowLeft") - isDown("KeyD", "ArrowRight"),
  };
}