/**
 * Realistic style.
 *
 * While the camera moves, the picture is one pass with the light of the sky
 * from an environment map. When it stops, many passes are averaged. Each pass
 * has the sun at another point of its disc, one other direction of the sky
 * that casts shadows, and another point on the camera lens. The mean has soft
 * shadows, sky light that does not reach the inside of a flower, smooth edges
 * and depth of field.
 */

import * as THREE from 'three';
import { FullScreenQuad } from 'three/examples/jsm/postprocessing/Pass.js';
import { Ground } from './ground';
import { PlantMaterial } from './plantMaterial';
import { Tissue } from './tissue';

const PASSES = 96;
/** The first passes are too rough to show. */
const FIRST_SHOWN = 12;
/** Size of the sun, in radians. Larger than the real one, as with thin haze. */
const SUN_RADIUS = 0.035;
const LENS_RADIUS = 0.035;

const GARDEN_VERTEX = /* glsl */ `
varying vec3 vDirection;
void main() {
	vDirection = position;
	gl_Position = projectionMatrix * modelViewMatrix * vec4( position, 1.0 );
}`;

/** Sky, trees out of focus and a lawn. */
const GARDEN_FRAGMENT = /* glsl */ `
uniform vec3 sky;
uniform vec3 ground;
uniform vec3 sunDirection;
varying vec3 vDirection;

float hash( vec2 p ) { return fract( sin( dot( p, vec2( 127.1, 311.7 ) ) ) * 43758.5453 ); }
float noise( vec2 p ) {
	vec2 i = floor( p ), f = fract( p );
	f = f * f * ( 3.0 - 2.0 * f );
	return mix( mix( hash( i ), hash( i + vec2( 1, 0 ) ), f.x ),
		mix( hash( i + vec2( 0, 1 ) ), hash( i + vec2( 1, 1 ) ), f.x ), f.y );
}

void main() {
	vec3 d = normalize( vDirection );
	// A line around the circle, so that the noise has no seam.
	vec2 around = normalize( d.xz + 1e-5 ) * 3.0;
	float leaves = noise( around * 1.7 + vec2( 0.0, d.y * 9.0 ) );
	float height = 0.1 + 0.3 * noise( around + 7.0 );

	vec3 zenith = sky * vec3( 0.72, 0.84, 1.0 );
	vec3 color = mix( sky * 1.2, zenith, smoothstep( 0.0, 0.9, d.y ) );
	float sun = max( dot( d, sunDirection ), 0.0 );
	color += vec3( 1.0, 0.86, 0.62 ) * ( 1.2 * pow( sun, 24.0 ) + 0.35 * pow( sun, 4.0 ) );

	vec3 trees = mix( vec3( 0.03, 0.06, 0.025 ), vec3( 0.26, 0.34, 0.12 ), leaves );
	// Gaps in the leaves, out of focus: bright discs.
	vec2 grid = vec2( atan( d.z, d.x ) * 9.549, d.y * 14.0 );
	for ( float layer = 0.0; layer < 2.0; layer ++ ) {
		vec2 cell = grid * ( 1.0 + 0.6 * layer ) + 5.3 * layer;
		vec2 id = floor( cell );
		vec2 center = 0.3 + 0.4 * vec2( hash( id ), hash( id + 9.1 ) );
		float size = 0.14 + 0.16 * hash( id + 3.7 );
		float disc = 1.0 - smoothstep( size * 0.85, size, length( cell - id - center ) );
		trees += disc * step( 0.62, hash( id + 6.3 ) ) * vec3( 0.5, 0.52, 0.26 ) * hash( id + 1.9 );
	}
	color = mix( trees, color, smoothstep( height - 0.12, height + 0.12, d.y ) );

	// Lawn with patches of light, brighter in the distance.
	float far = smoothstep( - 0.75, 0.0, d.y );
	vec2 place = d.xz / max( - d.y, 0.12 );
	float patches = smoothstep( 0.25, 0.8, 0.65 * noise( place * 2.3 + 3.0 ) + 0.35 * noise( place * 6.0 ) );
	vec3 lawn = mix( vec3( 0.018, 0.03, 0.014 ), vec3( 0.11, 0.15, 0.055 ), 0.65 * patches + 0.35 * far );
	lawn *= ground / max( max( ground.r, max( ground.g, ground.b ) ), 1e-3 ) * 0.4 + 0.7;
	color = mix( lawn, color, smoothstep( - 0.08, 0.05, d.y ) );
	gl_FragColor = vec4( color, 1.0 );
}`;

/** Diffuse light from all sides, and the picture behind the plant. */
class Garden {
	private generator: THREE.PMREMGenerator;
	private scene = new THREE.Scene();
	private uniforms = {
		sky: { value: new THREE.Color() },
		ground: { value: new THREE.Color() },
		sunDirection: { value: new THREE.Vector3() }
	};
	private dome = new THREE.Mesh(
		new THREE.SphereGeometry(10, 64, 32),
		new THREE.ShaderMaterial({
			side: THREE.BackSide,
			uniforms: this.uniforms,
			vertexShader: GARDEN_VERTEX,
			fragmentShader: GARDEN_FRAGMENT
		})
	);
	private target: THREE.WebGLRenderTarget | null = null;
	private key = '';
	samples: SkySample[] = [];

	constructor(
		private renderer: THREE.WebGLRenderer,
		sunDirection: THREE.Vector3
	) {
		this.generator = new THREE.PMREMGenerator(renderer);
		this.uniforms.sunDirection.value.copy(sunDirection);
		this.scene.add(this.dome);
	}

	texture(sky: string, ground: string): THREE.Texture {
		const key = sky + ground;
		if (!this.target || key !== this.key) {
			this.key = key;
			this.uniforms.sky.value.set(sky);
			this.uniforms.ground.value.set(ground);
			this.target?.dispose();
			this.target = this.generator.fromScene(this.scene, 0.01, 0.1, 100);
			this.samples = this.sample(PASSES);
		}
		return this.target.texture;
	}

	/**
	 * Directions of the sky. Bright parts get more of them, and each one has
	 * the color that makes the sum correct.
	 */
	private sample(count: number): SkySample[] {
		const [width, height] = [64, 32];
		const map = new THREE.WebGLRenderTarget(width, height, { type: THREE.FloatType });
		const flat = new FullScreenQuad(
			new THREE.ShaderMaterial({
				uniforms: this.uniforms,
				vertexShader: `varying vec3 vDirection; varying vec2 vPlace;
					void main() { vPlace = uv; vDirection = vec3( 0.0 ); gl_Position = vec4( position.xy, 0.0, 1.0 ); }`,
				fragmentShader: GARDEN_FRAGMENT.replace(
					'varying vec3 vDirection;',
					'varying vec2 vPlace;'
				).replace(
					'normalize( vDirection )',
					`vec3(
						sin( vPlace.y * 3.14159265 ) * cos( vPlace.x * 6.2831853 ),
						- cos( vPlace.y * 3.14159265 ),
						sin( vPlace.y * 3.14159265 ) * sin( vPlace.x * 6.2831853 ) )`
				)
			})
		);
		this.renderer.setRenderTarget(map);
		flat.render(this.renderer);
		const pixels = new Float32Array(width * height * 4);
		this.renderer.readRenderTargetPixels(map, 0, 0, width, height, pixels);
		this.renderer.setRenderTarget(null);
		map.dispose();
		(flat.material as THREE.Material).dispose();
		flat.dispose();

		const cellAngle = ((2 * Math.PI) / width) * (Math.PI / height);
		const sums: number[] = [];
		let total = 0;
		for (let i = 0; i < width * height; i++) {
			const polar = ((Math.floor(i / width) + 0.5) / height) * Math.PI;
			const light = pixels[4 * i] + pixels[4 * i + 1] + pixels[4 * i + 2];
			total += light * Math.sin(polar);
			sums.push(total);
		}
		return Array.from({ length: count }, (_, k) => {
			const [u, v] = evenly(k, 0.13);
			const cell = Math.max(
				sums.findIndex((s) => s >= u * total),
				0
			);
			const polar = ((Math.floor(cell / width) + v) / height) * Math.PI;
			const azimuth = (((cell % width) + evenly(k, 0.57)[0]) / width) * 2 * Math.PI;
			const rgb = [0, 1, 2].map((c) => pixels[4 * cell + c]);
			// Radiance / density, where density = light / (total * cell angle).
			const scale = (total * cellAngle) / Math.max(rgb[0] + rgb[1] + rgb[2], 1e-6);
			return {
				direction: new THREE.Vector3(
					Math.sin(polar) * Math.cos(azimuth),
					-Math.cos(polar),
					Math.sin(polar) * Math.sin(azimuth)
				),
				color: new THREE.Color().setRGB(rgb[0] * scale, rgb[1] * scale, rgb[2] * scale)
			};
		});
	}

	dispose() {
		this.target?.dispose();
		this.generator.dispose();
		this.dome.geometry.dispose();
		this.dome.material.dispose();
	}
}

interface SkySample {
	direction: THREE.Vector3;
	/** Radiance divided by the probability density of the direction. */
	color: THREE.Color;
}

/** Points in the unit square that fill it evenly (R2 sequence). */
const evenly = (i: number, offset = 0): [number, number] => [
	(0.5 + offset + i * 0.7548776662466927) % 1,
	(0.5 + offset + i * 0.5698402909980532) % 1
];

/** From the unit square to the unit disc. */
const onDisc = ([u, v]: [number, number]): [number, number] => {
	const r = Math.sqrt(u);
	return [r * Math.cos(2 * Math.PI * v), r * Math.sin(2 * Math.PI * v)];
};

export interface RealisticView {
	scene: THREE.Scene;
	camera: THREE.PerspectiveCamera;
	sun: THREE.DirectionalLight;
	/** Distance from the camera that is in focus. */
	focus: number;
	/** 0 = all is sharp. */
	depthBlur: number;
	/** Factor for the light of the garden. */
	skyIntensity: number;
}

/** Made at the first use, so the stylized view does not pay for it. */
export class RealisticStyle {
	readonly material: PlantMaterial;
	readonly ground: Ground;
	private tissue: Tissue;
	private garden: Garden;
	private skyLight = new THREE.DirectionalLight();
	private pass = 0;
	private frame = new THREE.WebGLRenderTarget(1, 1, { type: THREE.HalfFloatType, samples: 4 });
	private mean = new THREE.WebGLRenderTarget(1, 1, {
		type: THREE.HalfFloatType,
		depthBuffer: false
	});
	private blend = new FullScreenQuad(
		new THREE.MeshBasicMaterial({
			map: this.frame.texture,
			transparent: true,
			depthTest: false,
			depthWrite: false
		})
	);
	private show = new FullScreenQuad(
		new THREE.MeshBasicMaterial({ map: this.mean.texture, depthTest: false, depthWrite: false })
	);

	constructor(
		private renderer: THREE.WebGLRenderer,
		sunDirection: THREE.Vector3
	) {
		this.tissue = new Tissue(renderer);
		this.ground = new Ground(renderer);
		this.material = new PlantMaterial(this.tissue);
		this.garden = new Garden(renderer, sunDirection);
		this.skyLight.castShadow = true;
		this.skyLight.shadow.mapSize.set(1024, 1024);
	}

	/** Texture of the garden, for the reflections and the background. */
	environment(sky: string, ground: string): THREE.Texture {
		return this.garden.texture(sky, ground);
	}

	resize() {
		const size = this.renderer.getDrawingBufferSize(new THREE.Vector2());
		this.frame.setSize(size.x, size.y);
		this.mean.setSize(size.x, size.y);
	}

	/** One pass, for a camera that moves. */
	renderDraft({ scene, camera }: RealisticView) {
		this.pass = 0;
		this.material.setSkyFromMap(true);
		this.renderer.render(scene, camera);
	}

	/** Add one pass to the mean and show it. Returns false when it is done. */
	refine(view: RealisticView): boolean {
		if (this.pass >= PASSES) return false;
		const { scene, camera, sun } = view;
		const { renderer, pass } = this;
		const size = this.frame;

		const sunPosition = sun.position.clone();
		const radius = sun.position.distanceTo(sun.target.position);
		const [sx, sy] = onDisc(evenly(pass, 0.31));
		sun.position.add(
			sideways(sun.position, sun.target.position, sx, sy).multiplyScalar(radius * SUN_RADIUS)
		);

		const sky = this.garden.samples[pass];
		this.skyLight.color.copy(sky.color);
		this.skyLight.intensity = view.skyIntensity;
		this.skyLight.target = sun.target;
		this.skyLight.position.copy(sun.target.position).addScaledVector(sky.direction, radius);
		this.skyLight.shadow.camera.copy(sun.shadow.camera);
		this.skyLight.shadow.normalBias = 2 * sun.shadow.normalBias;
		scene.add(this.skyLight);
		this.material.setSkyFromMap(false);

		// Move the camera on the lens and shift the picture, so that points at
		// the distance of the focus stay in place.
		const eye = camera.position.clone();
		const distance = Math.max(view.focus, camera.near * 2);
		const [lx, ly] = onDisc(evenly(pass, 0.77)).map(
			(c) => c * LENS_RADIUS * view.depthBlur * distance
		);
		const axis = (n: number) => new THREE.Vector3().setFromMatrixColumn(camera.matrixWorld, n);
		camera.position.addScaledVector(axis(0), lx).addScaledVector(axis(1), ly);
		const pixels =
			size.height / 2 / (Math.tan(THREE.MathUtils.degToRad(camera.fov / 2)) * distance);
		const [jx, jy] = evenly(pass);
		camera.setViewOffset(
			size.width,
			size.height,
			jx - 0.5 - lx * pixels,
			jy - 0.5 + ly * pixels,
			size.width,
			size.height
		);

		renderer.shadowMap.needsUpdate = true;
		renderer.setRenderTarget(this.frame);
		renderer.render(scene, camera);

		(this.blend.material as THREE.MeshBasicMaterial).opacity = 1 / (pass + 1);
		renderer.setRenderTarget(this.mean);
		const autoClear = renderer.autoClear;
		renderer.autoClear = false;
		this.blend.render(renderer);
		renderer.autoClear = autoClear;
		renderer.setRenderTarget(null);

		camera.position.copy(eye);
		camera.clearViewOffset();
		camera.updateMatrixWorld();
		sun.position.copy(sunPosition);
		scene.remove(this.skyLight);
		renderer.shadowMap.needsUpdate = true;

		this.pass += 1;
		if (this.pass >= FIRST_SHOWN) this.show.render(renderer);
		return this.pass < PASSES;
	}

	dispose() {
		this.material.dispose();
		this.tissue.dispose();
		this.ground.dispose();
		this.garden.dispose();
		this.skyLight.dispose();
		this.frame.dispose();
		this.mean.dispose();
		for (const quad of [this.blend, this.show]) {
			(quad.material as THREE.Material).dispose();
			quad.dispose();
		}
	}
}

/** Vector of length `(x, y)` at a right angle to the line from `a` to `b`. */
function sideways(a: THREE.Vector3, b: THREE.Vector3, x: number, y: number): THREE.Vector3 {
	const line = a.clone().sub(b).normalize();
	const u = new THREE.Vector3(line.z, 0, -line.x).normalize();
	const v = line.clone().cross(u);
	return u.multiplyScalar(x).add(v.multiplyScalar(y));
}
