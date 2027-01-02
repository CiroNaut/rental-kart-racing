import * as THREE from "three";
import { createTrack } from "./track";
import { readInput } from "./input";
import init, { Kart } from "./wasm/kart_physics.js";

const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setPixelRatio(window.devicePixelRatio);
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.domElement.style.display = "block";
document.body.style.margin = "0";
document.querySelector("#app")!.appendChild(renderer.domElement);

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x202428);

const camera = new THREE.PerspectiveCamera(
  60,
  window.innerWidth / window.innerHeight,
  0.1,
  500,
);

scene.add(new THREE.HemisphereLight(0xffffff, 0x444444, 1.5));
const lamp = new THREE.DirectionalLight(0xffffff, 1.5);
lamp.position.set(5, 10, 3);
scene.add(lamp);

const floor = new THREE.Mesh(
  new THREE.PlaneGeometry(40, 60),
  new THREE.MeshStandardMaterial({ color: 0x777777, roughness: 0.9 }),
);
floor.rotation.x = -Math.PI / 2;
scene.add(floor);
scene.add(createTrack());

const kart = new THREE.Mesh(
  new THREE.BoxGeometry(1.2, 0.5, 1.8),
  new THREE.MeshStandardMaterial({ color: 0xcc2222 }),
);
scene.add(kart);

// A dark "nose" so we can see which way the kart faces
const nose = new THREE.Mesh(
  new THREE.BoxGeometry(0.6, 0.3, 0.3),
  new THREE.MeshStandardMaterial({ color: 0x111111 }),
);
nose.position.set(0, 0, -1.0);
kart.add(nose); // a child moves and turns with its parent

window.addEventListener("resize", () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
});

const readout = document.createElement("div");
readout.style.cssText =
  "position:fixed;top:12px;left:12px;color:white;font:18px monospace";
document.body.appendChild(readout);

const STEP = 1 / 60; // physics always advances in equal slices

async function start() {
  await init(); // load the .wasm file before using Rust
  const physics = new Kart(11, 0);
  let previous = performance.now();
  let unsimulated = 0;
  let cameraHeading = 0;

  renderer.setAnimationLoop(() => {
    const now = performance.now();
    // Cap the gap so a paused tab doesn't make the kart jump
    const elapsed = Math.min((now - previous) / 1000, 0.1);
    unsimulated += elapsed;
    previous = now;

    const { throttle, steer } = readInput();
    while (unsimulated >= STEP) {
      physics.update(throttle, steer, STEP);
      unsimulated -= STEP;
    }

    // Copy the Rust state onto the 3D object
    const { x, z, heading, speed } = physics;
    kart.position.set(x, 0.25, z);
    kart.rotation.y = heading;

    // Chase camera: 6 m behind, 3 m up, looking just ahead of the kart
    // The camera eases after the kart, taking the shortest way round
    const turn = heading - cameraHeading;
    cameraHeading +=
      Math.atan2(Math.sin(turn), Math.cos(turn)) * (1 - Math.exp(-8 * elapsed));
    const sin = Math.sin(cameraHeading);
    const cos = Math.cos(cameraHeading);
    camera.position.set(x + sin * 6, 3, z + cos * 6);
    camera.lookAt(x - sin * 2, 0.5, z - cos * 2);

    const wait = physics.stuck_seconds();
    readout.textContent =
      wait > 0
        ? `Stuck! Track attendant arrives in ${Math.ceil(wait)}`
        : `${Math.round(speed * 3.6)} km/h`;
    renderer.render(scene, camera);
  });
}

start();