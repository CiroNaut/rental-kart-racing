import init, { add } from "./wasm/kart_physics.js";

async function start() {
  await init(); // load the .wasm file before calling Rust
  const result = add(2, 3);
  document.querySelector<HTMLDivElement>("#app")!.textContent =
    `Rust says 2 + 3 = ${result}`;
}

start();