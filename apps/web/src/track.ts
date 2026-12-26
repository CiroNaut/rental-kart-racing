import * as THREE from "three";

export function createTrack(): THREE.Group {
  const group = new THREE.Group();

  // Oval road: an outer ellipse with a smaller ellipse cut out
  const shape = new THREE.Shape();
  shape.absellipse(0, 0, 14, 22, 0, Math.PI * 2, false, 0);
  const hole = new THREE.Path();
  hole.absellipse(0, 0, 8, 16, 0, Math.PI * 2, true, 0);
  shape.holes.push(hole);

  const road = new THREE.Mesh(
    new THREE.ShapeGeometry(shape, 64),
    new THREE.MeshStandardMaterial({ color: 0x333333 }),
  );
  road.rotation.x = -Math.PI / 2;
  road.position.y = 0.01; // just above the floor, to avoid flickering
  group.add(road);

  // Tyre barriers on both road edges. Sizes must match the Rust track.rs
  const tyres = new THREE.MeshStandardMaterial({ color: 0x111111 });
  for (const [a, b] of [
    [14, 22],
    [8, 16],
  ]) {
    const points = Array.from({ length: 64 }, (_, i) => {
      const t = (i / 64) * Math.PI * 2;
      return new THREE.Vector3(a * Math.cos(t), 0.3, b * Math.sin(t));
    });
    const curve = new THREE.CatmullRomCurve3(points, true);
    const geometry = new THREE.TubeGeometry(curve, 200, 0.3, 8, true);
    group.add(new THREE.Mesh(geometry, tyres));
  }

  // Warehouse walls: width, depth, x, z
  const wallMaterial = new THREE.MeshStandardMaterial({ color: 0x8a94a0 });
  const walls = [
    [40, 0.5, 0, -30],
    [40, 0.5, 0, 30],
    [0.5, 60, -20, 0],
    [0.5, 60, 20, 0],
  ];
  for (const [width, depth, x, z] of walls) {
    const wall = new THREE.Mesh(
      new THREE.BoxGeometry(width, 4, depth),
      wallMaterial,
    );
    wall.position.set(x, 2, z);
    group.add(wall);
  }

  return group;
}