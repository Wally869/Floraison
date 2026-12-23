/** Three.js scene. It renders only when something changed. */

import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { GLTFExporter } from 'three/examples/jsm/exporters/GLTFExporter.js';
import type { ViewerSettings } from '$lib/state.svelte';
import { refine } from './organs';
import { RealisticStyle, type RealisticView } from './realistic';
import type { MeshArrays } from '$lib/workers/generation.worker';

const SCREENSHOT_SIZE = 2048;
/** From the model to the camera. */
const VIEW_DIRECTION = new THREE.Vector3(0.35, 0.5, 1).normalize();
/** Space around the model. 1 = its bounding sphere touches the window. */
const MARGIN = 1.2;
/** Sunlight is warmer than the light of the sky. */
const WARM = new THREE.Color(1, 0.93, 0.82);
/** The color of a sun that is near the horizon. */
const LOW_SUN = new THREE.Color(1, 0.62, 0.34);

export class Viewer {
	private scene = new THREE.Scene();
	private camera = new THREE.PerspectiveCamera(40, 1, 0.1, 1000);
	private renderer: THREE.WebGLRenderer;
	private controls: OrbitControls;
	private hemisphere = new THREE.HemisphereLight();
	private key = new THREE.DirectionalLight();
	private fill = new THREE.DirectionalLight();
	private axes = new THREE.AxesHelper(10);
	private ground = new THREE.Mesh(
		new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2),
		// The offset keeps petals that lie on the ground in front of it.
		new THREE.ShadowMaterial({
			opacity: 0.3,
			depthWrite: false,
			polygonOffset: true,
			polygonOffsetFactor: 1,
			polygonOffsetUnits: 4
		})
	);
	private material = new THREE.MeshStandardMaterial({
		vertexColors: true,
		// Petals are single sheets, visible from both sides.
		side: THREE.DoubleSide,
		roughness: 0.6
	});
	private model = new THREE.Mesh<THREE.BufferGeometry, THREE.Material>(undefined, this.material);
	private mesh: MeshArrays | null = null;
	private plain = new THREE.BufferGeometry();
	private fine: THREE.BufferGeometry | null = null;
	private realistic: RealisticStyle | null = null;
	private isRealistic = false;
	private depthBlur = 0;
	/** From the plant to the sun. */
	private sunDirection = new THREE.Vector3(0, 1, 0);
	private focus = 0;
	private refineRequest = 0;
	private capturing = false;
	private resizeObserver: ResizeObserver;
	private frameRequest = 0;
	/** Distance at which the complete model is visible. 0 = not framed yet. */
	private fitDistance = 0;

	constructor(
		private canvas: HTMLCanvasElement,
		private onturn: (azimuth: number) => void
	) {
		this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
		this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
		// Unlike ACES, this curve keeps the hue and saturation of the petals.
		this.renderer.toneMapping = THREE.NeutralToneMapping;
		this.renderer.shadowMap.type = THREE.PCFSoftShadowMap;
		// The shadows change only with the model and the sun.
		this.renderer.shadowMap.autoUpdate = false;

		// Stamens, pistils and receptacles are matt. Glossy ones look like plastic.
		this.material.onBeforeCompile = (shader) => {
			shader.vertexShader = shader.vertexShader
				.replace('void main() {', 'attribute float surface;\nvarying float vMatt;\nvoid main() {')
				.replace(
					'#include <begin_vertex>',
					'#include <begin_vertex>\nvMatt = surface < 0.5 || surface > 4.5 ? 1.0 : 0.0;'
				);
			shader.fragmentShader = shader.fragmentShader
				.replace('void main() {', 'varying float vMatt;\nvoid main() {')
				.replace(
					'#include <roughnessmap_fragment>',
					'#include <roughnessmap_fragment>\nroughnessFactor = mix( roughnessFactor, 0.95, vMatt );'
				);
		};

		this.key.castShadow = true;
		this.key.shadow.mapSize.set(2048, 2048);
		this.key.shadow.normalBias = 0.03;
		this.ground.receiveShadow = true;
		this.model.castShadow = true;
		this.model.receiveShadow = true;
		this.scene.add(
			this.hemisphere,
			this.key,
			this.key.target,
			this.fill,
			this.axes,
			this.ground,
			this.model
		);

		this.controls = new OrbitControls(this.camera, canvas);
		this.controls.enableDamping = true;
		this.controls.addEventListener('change', this.invalidate);

		this.resizeObserver = new ResizeObserver(() => this.resize());
		this.resizeObserver.observe(canvas.parentElement ?? canvas);
	}

	/** Request a new image. More than one call per frame has no cost. */
	private invalidate = () => {
		this.frameRequest ||= requestAnimationFrame(() => {
			this.frameRequest = 0;
			// With damping, this sends "change" until the motion stops.
			this.controls.update();
			const degrees = THREE.MathUtils.radToDeg(this.controls.getAzimuthalAngle());
			this.onturn((degrees + 360) % 360);
			this.render();
		});
	};

	/** One picture without refinement. */
	private draw() {
		cancelAnimationFrame(this.refineRequest);
		if (this.realistic && this.isRealistic) this.realistic.renderDraft(this.realisticView);
		else this.renderer.render(this.scene, this.camera);
	}

	private render() {
		// The canvas has the size of the file at this time.
		if (this.capturing) return;
		this.draw();
		if (!this.isRealistic) return;
		this.focus = 0;
		const refine = () => {
			this.focus ||= this.findFocus();
			if (this.realistic?.refine(this.realisticView)) {
				this.refineRequest = requestAnimationFrame(refine);
			}
		};
		// A call to `render` stops the refinement, so it waits for a still camera.
		this.refineRequest = requestAnimationFrame(refine);
	}

	/** Distance to the part of the plant in the middle of the picture. */
	private findFocus(): number {
		const ray = new THREE.Raycaster();
		// The middle can be a gap between two petals.
		const places = [0, 0.08, -0.08].flatMap((x) => [0, 0.08, -0.08].map((y) => [x, y]));
		for (const [x, y] of places) {
			ray.setFromCamera(new THREE.Vector2(x, y), this.camera);
			const hit = ray.intersectObject(this.model)[0];
			if (hit) return hit.distance;
		}
		return this.camera.position.distanceTo(this.controls.target);
	}

	private get realisticView(): RealisticView {
		return {
			scene: this.scene,
			camera: this.camera,
			sun: this.key,
			focus: this.focus,
			depthBlur: this.depthBlur,
			skyIntensity: this.scene.environmentIntensity
		};
	}

	private setSize(width: number, height: number) {
		this.renderer.setSize(width, height, false);
		this.realistic?.resize();
		this.camera.aspect = width / height;
		this.camera.updateProjectionMatrix();
	}

	private resize() {
		const { clientWidth, clientHeight } = this.canvas.parentElement ?? this.canvas;
		if (!clientWidth || !clientHeight || this.capturing) return;
		this.setSize(clientWidth, clientHeight);
		this.invalidate();
	}

	setMesh(mesh: MeshArrays, reframe: boolean) {
		const before = this.bounds.center;
		this.plain.dispose();
		this.fine?.dispose();
		this.fine = null;
		this.mesh = mesh;
		this.plain = toGeometry(mesh);
		this.showGeometry();
		this.fitLight();
		if (reframe) {
			this.frame(true);
		} else {
			// Follow the center of the model. The view of the user stays the same.
			const shift = this.bounds.center.clone().sub(before);
			this.controls.target.add(shift);
			this.camera.position.add(shift);
		}
		this.invalidate();
	}

	private get bounds(): THREE.Sphere {
		return this.plain.boundingSphere ?? new THREE.Sphere(new THREE.Vector3(), 1);
	}

	/** The realistic style has a finer mesh, made when it is necessary. */
	private showGeometry() {
		if (this.isRealistic && !this.fine && this.mesh) {
			const fine = refine(this.mesh);
			this.fine = toGeometry(fine);
			this.fine.setAttribute('organ', new THREE.BufferAttribute(fine.organs, 2));
		}
		this.model.geometry = this.isRealistic && this.fine ? this.fine : this.plain;
	}

	/** Fit the shadow volume and the ground to the model. */
	private fitLight() {
		const { center, radius } = this.bounds;
		this.key.target.position.copy(center);
		this.key.position.copy(center).addScaledVector(this.sunDirection, radius * 3);
		this.fill.position.set(-1, 0.6, -1);
		const shadow = this.key.shadow.camera;
		shadow.left = shadow.bottom = -radius * 1.05;
		shadow.right = shadow.top = radius * 1.05;
		shadow.near = radius;
		shadow.far = radius * 6;
		shadow.updateProjectionMatrix();

		this.setShadowBias();
		this.realistic?.material.setModelRadius(radius);

		const floor = this.plain.boundingBox?.min.y ?? 0;
		this.ground.position.set(center.x, floor, center.z);
		this.ground.scale.setScalar(radius * 8);
		this.realistic?.ground.place(this.ground.position, radius * 6);
		this.renderer.shadowMap.needsUpdate = true;
	}

	/**
	 * Show the complete model. With `keepView`, the direction and the zoom that
	 * the user has set stay. Without it, they go back to the default.
	 */
	frame(keepView = false) {
		const { center, radius } = this.bounds;
		const half = THREE.MathUtils.degToRad(this.camera.fov / 2);
		// A narrow window limits the horizontal field of view.
		const limit = Math.min(half, Math.atan(Math.tan(half) * this.camera.aspect));
		const fit = (radius / Math.sin(limit)) * MARGIN;
		const offset = this.camera.position.clone().sub(this.controls.target);
		const keep = keepView && this.fitDistance > 0;
		const direction = keep ? offset.clone().normalize() : VIEW_DIRECTION;
		const distance = keep ? (offset.length() / this.fitDistance) * fit : fit;
		this.fitDistance = fit;
		this.controls.target.copy(center);
		this.controls.minDistance = radius * 0.1;
		this.controls.maxDistance = fit * 4;
		this.camera.position.copy(center).addScaledVector(direction, distance);
		this.camera.near = radius * 0.02;
		this.camera.far = fit * 12;
		this.camera.updateProjectionMatrix();
		this.invalidate();
	}

	applySettings(s: ViewerSettings) {
		this.setStyle(s);
		this.hemisphere.color.set(s.skyColor);
		this.hemisphere.groundColor.set(s.groundColor);
		// The garden light replaces these two in the realistic style.
		this.hemisphere.intensity = this.isRealistic ? 0 : s.ambientIntensity;
		this.fill.intensity = this.isRealistic ? 0 : 0.8;
		this.key.color.set(s.directionalColor);
		if (this.isRealistic) {
			const high = THREE.MathUtils.smoothstep(s.sun.realistic.height, 5, 38);
			this.key.color.multiply(LOW_SUN.clone().lerp(WARM, high));
		}
		this.key.intensity = s.directionalIntensity * (this.isRealistic ? 3.5 : 1);
		this.renderer.toneMappingExposure = s.exposure;
		this.axes.visible = s.showAxes;
		this.material.wireframe = s.wireframe;
		if (this.realistic) this.realistic.material.wireframe = s.wireframe;
		if (this.renderer.shadowMap.enabled !== s.shadows) {
			this.renderer.shadowMap.enabled = s.shadows;
			this.renderer.shadowMap.needsUpdate = true;
			this.material.needsUpdate = true;
			if (this.realistic) this.realistic.material.needsUpdate = true;
		}
		const moss = this.isRealistic && s.garden;
		this.ground.visible = s.shadows && !moss;
		if (this.realistic) this.realistic.ground.mesh.visible = moss;
		this.invalidate();
	}

	/** The realistic style moves the shadow lookup by some texels of the map. */
	private setShadowBias() {
		this.key.shadow.normalBias = this.isRealistic ? 0.004 * this.bounds.radius : 0.03;
	}

	private setStyle(s: ViewerSettings) {
		this.isRealistic = s.style === 'realistic';
		const { angle, height } = s.sun[s.style];
		this.sunDirection.setFromSphericalCoords(
			1,
			THREE.MathUtils.degToRad(90 - height),
			THREE.MathUtils.degToRad(angle)
		);
		if (this.isRealistic && !this.realistic) {
			this.realistic = new RealisticStyle(this.renderer);
			this.realistic.resize();
			this.scene.add(this.realistic.ground.mesh);
			this.realistic.material.setModelRadius(this.bounds.radius);
		}
		this.showGeometry();
		this.fitLight();
		this.depthBlur = s.depthBlur;
		const plain = new THREE.Color(s.backgroundColor);
		if (this.realistic && this.isRealistic) {
			const garden = this.realistic.environment(s.skyColor, s.groundColor, this.sunDirection);
			this.model.material = this.realistic.material;
			this.scene.environment = garden;
			this.scene.environmentIntensity = 0.55 * s.ambientIntensity;
			this.scene.background = s.garden ? garden : plain;
			this.scene.backgroundBlurriness = 0.06;
		} else {
			this.model.material = this.material;
			this.scene.environment = null;
			this.scene.background = plain;
		}
	}

	/** Square PNG of the current view. */
	async screenshot(): Promise<Blob> {
		if (this.capturing) throw new Error('A picture is already in progress');
		this.capturing = true;
		const ratio = this.renderer.getPixelRatio();
		try {
			this.renderer.setPixelRatio(1);
			this.setSize(SCREENSHOT_SIZE, SCREENSHOT_SIZE);
			this.draw();
			if (this.realistic && this.isRealistic) {
				this.focus = this.findFocus();
				while (this.realistic.refine(this.realisticView)) {
					// Do not block the page during the passes.
					await new Promise((resolve) => setTimeout(resolve));
				}
			}
			// toBlob copies the pixels before it returns, so the size can go back now.
			return await new Promise<Blob>((resolve, reject) =>
				this.canvas.toBlob(
					(b) => (b ? resolve(b) : reject(new Error('The browser did not make the image'))),
					'image/png'
				)
			);
		} finally {
			this.capturing = false;
			this.renderer.setPixelRatio(ratio);
			this.resize();
		}
	}

	/** Binary glTF file of the model. */
	async glb(): Promise<Blob> {
		// Other programs do not know the realistic shader or its attribute.
		const geometry = this.plain.clone().deleteAttribute('surface');
		const model = new THREE.Mesh(geometry, this.material);
		const data = await new GLTFExporter().parseAsync(model, { binary: true });
		return new Blob([data as ArrayBuffer], { type: 'model/gltf-binary' });
	}

	dispose() {
		cancelAnimationFrame(this.frameRequest);
		cancelAnimationFrame(this.refineRequest);
		this.resizeObserver.disconnect();
		this.controls.dispose();
		this.plain.dispose();
		this.fine?.dispose();
		this.material.dispose();
		this.realistic?.dispose();
		this.renderer.dispose();
	}
}

function toGeometry(mesh: MeshArrays): THREE.BufferGeometry {
	const geometry = new THREE.BufferGeometry();
	geometry.setAttribute('position', new THREE.BufferAttribute(mesh.positions, 3));
	geometry.setAttribute('normal', new THREE.BufferAttribute(mesh.normals, 3));
	geometry.setAttribute('uv', new THREE.BufferAttribute(mesh.uvs, 2));
	geometry.setAttribute('color', new THREE.BufferAttribute(mesh.colors, 3));
	geometry.setAttribute('surface', new THREE.BufferAttribute(mesh.surfaces, 1));
	geometry.setIndex(new THREE.BufferAttribute(mesh.indices, 1));
	geometry.computeBoundingBox();
	geometry.computeBoundingSphere();
	return geometry;
}
