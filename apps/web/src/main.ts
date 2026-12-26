import * as THREE from "three";
import { createTrack } from "./track";
import { readInput } from "./input";

// The renderer draws onto a <canvas> element
const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setPixelRatio(window.devicePixelRatio);
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.domElement.style.display = "block";
document.body.style.margin = "0";
document.querySelector("#app")!.appendChild(renderer.domElement);

// The scene holds everything in the 3D world
const scene = new THREE.Scene();
scene.background = new THREE.Color(0x202428);

// Camera: field of view, aspect ratio, nearest and farthest visible distance
const camera = new THREE.PerspectiveCamera(
  60,
  window.innerWidth / window.innerHeight,
  0.1,
  500,
);
camera.position.set(11, 3, 6); // x = right, y = up, z = toward you
camera.lookAt(11, 0.5, -2);

// Lights: soft fill from all around, plus one directional "lamp"
scene.add(new THREE.HemisphereLight(0xffffff, 0x444444, 1.5));
const lamp = new THREE.DirectionalLight(0xffffff, 1.5);
lamp.position.set(5, 10, 3);
scene.add(lamp);

// A mesh is a shape (geometry) plus a surface (material)
const floor = new THREE.Mesh(
  new THREE.PlaneGeometry(40, 60),
  new THREE.MeshStandardMaterial({ color: 0x777777, roughness: 0.9 }),
);
floor.rotation.x = -Math.PI / 2; // planes start upright, so lay it flat
scene.add(floor);
scene.add(createTrack());
const kart = new THREE.Mesh(
  new THREE.BoxGeometry(1.2, 0.5, 1.8), // width, height, length
  new THREE.MeshStandardMaterial({ color: 0xcc2222 }),
);
kart.position.set(11, 0.25, 0); // half its height, so it sits on the floor
scene.add(kart);

// Keep the picture correct when the window changes size
window.addEventListener("resize", () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
});

// Temporary on-screen readout to test the keyboard
const readout = document.createElement("div");
readout.style.cssText =
  "position:fixed;top:12px;left:12px;color:white;font:18px monospace";
document.body.appendChild(readout);

// Redraw every frame
renderer.setAnimationLoop(() => {
  const { throttle, steer } = readInput();
  readout.textContent = `throttle: ${throttle}  steer: ${steer}`;
  renderer.render(scene, camera);
});