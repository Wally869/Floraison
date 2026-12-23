/**
 * Detail maps of petals and leaves, calculated once on the GPU.
 *
 * `blades` has some petals and some leaves, one for each layer, from the base
 * (y = 0) to the tip: slope of the surface (RG), thickness (B), veins (A).
 * `skin` is a small pattern that repeats: slope (RG), fine cells (B) and
 * uneven pigment (A).
 */

import * as THREE from 'three';
import { FullScreenQuad } from 'three/examples/jsm/postprocessing/Pass.js';

export const PETAL_LAYERS = 4;
export const LEAF_LAYERS = 3;
const SIZE = 1024;
const SKIN_SIZE = 512;

export const VERTEX = /* glsl */ `
varying vec2 vPlace;
void main() { vPlace = uv; gl_Position = vec4( position.xy, 0.0, 1.0 ); }`;

export const NOISE = /* glsl */ `
varying vec2 vPlace;
uniform float seed;

vec2 hash2( vec2 p ) {
	p += seed * 17.31;
	return fract( sin( vec2( dot( p, vec2( 127.1, 311.7 ) ), dot( p, vec2( 269.5, 183.3 ) ) ) ) * 43758.5453 );
}
/* Smooth noise, -1 to 1. It repeats after "period" cells. */
float wave( vec2 p, vec2 period ) {
	vec2 i = floor( p ), f = fract( p );
	vec2 w = f * f * f * ( f * ( f * 6.0 - 15.0 ) + 10.0 );
	#define CORNER( o ) dot( hash2( mod( i + o, period ) ) * 2.0 - 1.0, f - o )
	return 1.4 * mix( mix( CORNER( vec2( 0, 0 ) ), CORNER( vec2( 1, 0 ) ), w.x ),
		mix( CORNER( vec2( 0, 1 ) ), CORNER( vec2( 1, 1 ) ), w.x ), w.y );
}
/* Distance to the border between irregular cells. */
float cellBorder( vec2 p, vec2 period ) {
	vec2 i = floor( p ), f = fract( p );
	float first = 8.0, second = 8.0;
	for ( int y = - 1; y <= 1; y ++ ) for ( int x = - 1; x <= 1; x ++ ) {
		vec2 o = vec2( x, y );
		float d = length( o + 0.15 + 0.7 * hash2( mod( i + o, period ) ) - f );
		if ( d < first ) { second = first; first = d; } else second = min( second, d );
	}
	return second - first;
}
`;

const NO_PERIOD = 'vec2( 4096.0 )';

/** Each one gives height (x), thickness (y) and veins (z). */
const PETAL = /* glsl */ `
uniform sampler2D veins;
vec3 tissue( vec2 p ) {
	float x = 2.0 * p.x - 1.0;
	vec2 drawn = texture2D( veins, p ).rg;
	float vein = clamp( drawn.r + 0.6 * drawn.g, 0.0, 1.0 );
	// Long folds between the veins, stronger near the base.
	float folds = wave( vec2( x * 9.0 + wave( p * 3.0, ${NO_PERIOD} ), p.y * 1.6 ), ${NO_PERIOD} );
	float ribs = wave( vec2( x * 34.0, p.y * 3.0 ), ${NO_PERIOD} );
	float crumple = wave( p * vec2( 5.0, 6.0 ) + wave( p * 9.0, ${NO_PERIOD} ), ${NO_PERIOD} );
	float height = 0.011 * folds + 0.0012 * ribs + 0.012 * crumple - 0.0042 * drawn.r - 0.0018 * drawn.g;
	float middle = exp( - 26.0 * x * x ) * ( 1.0 - 0.8 * p.y );
	float thick = 0.62 + 0.5 * middle + 0.55 * pow( 1.0 - p.y, 3.0 );
	thick *= 1.0 - 0.45 * smoothstep( 0.72, 1.0, max( abs( x ), p.y ) );
	thick *= 1.0 + 0.12 * folds + 0.1 * ribs + 0.42 * vein;
	return vec3( height, thick, vein );
}`;

const LEAF = /* glsl */ `
float ridge( float d, float width ) { return exp( - d * d / ( width * width ) ); }
vec3 tissue( vec2 p ) {
	float x = 2.0 * p.x - 1.0;
	float side = abs( x );
	vec2 warp = vec2( wave( p * 7.0, ${NO_PERIOD} ), wave( p * 7.0 + 31.0, ${NO_PERIOD} ) );
	float midrib = ridge( x + 0.012 * warp.x, 0.045 * ( 1.1 - p.y ) + 0.006 );
	// Side veins leave the midrib and bend to the tip.
	float count = 8.0 + 3.0 * hash2( vec2( 3.0, 9.0 ) ).x;
	float along = p.y * count - 2.1 * pow( side, 1.35 ) + 0.16 * warp.y + ( x > 0.0 ? 0.45 : 0.0 );
	float fromVein = abs( fract( along ) - 0.5 ) * 2.0;
	float secondary = ridge( 1.0 - fromVein, 0.13 * ( 1.25 - side ) ) * smoothstep( 1.0, 0.86, side );
	// Third order: ladders between the side veins. Then a fine net.
	float ladder = cellBorder( vec2( side * 13.0, along * 2.0 ) + 0.5 * warp, ${NO_PERIOD} );
	float net = cellBorder( p * vec2( 46.0, 62.0 ) + warp, ${NO_PERIOD} );
	float third = 1.0 - smoothstep( 0.0, 0.16, ladder );
	float fine = 1.0 - smoothstep( 0.0, 0.2, net );
	float vein = clamp( midrib + 0.75 * secondary + 0.32 * third + 0.16 * fine, 0.0, 1.0 );
	// The tissue swells between the veins.
	float swell = ( 1.0 - fromVein * fromVein ) * smoothstep( 0.0, 0.2, side );
	float height = 0.013 * swell + 0.003 * smoothstep( 0.0, 0.5, ladder ) + 0.0009 * smoothstep( 0.0, 0.5, net )
		- 0.02 * midrib + 0.01 * wave( p * vec2( 4.0, 5.0 ), ${NO_PERIOD} );
	float thick = 0.9 + 0.12 * warp.x + 0.6 * midrib + 0.3 * secondary;
	return vec3( height, thick, vein );
}`;

const SLOPE_MAIN = /* glsl */ `
void main() {
	const float e = 1.0 / ${SIZE}.0;
	vec3 here = tissue( vPlace );
	vec2 slope = vec2( tissue( vPlace + vec2( e, 0.0 ) ).x, tissue( vPlace + vec2( 0.0, e ) ).x )
		- vec2( tissue( vPlace - vec2( e, 0.0 ) ).x, tissue( vPlace - vec2( 0.0, e ) ).x );
	gl_FragColor = vec4( 0.5 + 0.5 * clamp( slope / ( 2.0 * e ), - 1.0, 1.0 ), 0.5 * here.y, here.z );
}`;

const SKIN = /* glsl */ `
float height( vec2 p ) {
	float cells = smoothstep( 0.0, 0.5, cellBorder( p * 56.0, vec2( 56.0 ) ) );
	float creases = abs( wave( p * 9.0, vec2( 9.0 ) ) ) + 0.5 * abs( wave( p * 21.0, vec2( 21.0 ) ) );
	return 0.0035 * cells + 0.011 * creases;
}
void main() {
	const float e = 1.0 / ${SKIN_SIZE}.0;
	vec2 slope = vec2( height( vPlace + vec2( e, 0.0 ) ), height( vPlace + vec2( 0.0, e ) ) )
		- vec2( height( vPlace - vec2( e, 0.0 ) ), height( vPlace - vec2( 0.0, e ) ) );
	float cells = smoothstep( 0.0, 0.5, cellBorder( vPlace * 56.0, vec2( 56.0 ) ) );
	float patches = 0.0, size = 1.0;
	for ( float f = 3.0; f < 50.0; f *= 2.0 ) {
		size *= 0.62;
		patches += size * wave( vPlace * f, vec2( f ) );
	}
	gl_FragColor = vec4( 0.5 + 0.5 * clamp( slope / ( 2.0 * e ), - 1.0, 1.0 ), cells, 0.5 + 0.5 * patches );
}`;

/** Repeatable random numbers (mulberry32). */
function random(seed: number): () => number {
	return () => {
		seed = (seed + 0x6d2b79f5) | 0;
		let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
}

/**
 * Veins of a petal: some start at the base, fork again and again, and spread
 * to the margin. Red = main veins, green = the fine ones.
 */
function drawVeins(seed: number): HTMLCanvasElement {
	const canvas = document.createElement('canvas');
	canvas.width = canvas.height = SIZE;
	const context = canvas.getContext('2d')!;
	context.fillStyle = '#000';
	context.fillRect(0, 0, SIZE, SIZE);
	context.globalCompositeOperation = 'lighter';
	context.lineCap = context.lineJoin = 'round';
	const next = random(seed);

	const grow = (x: number, y: number, drift: number, order: number) => {
		const points = [[x, y]];
		const forkAt = y + (order === 0 ? 0.1 : 0.07) + 0.2 * next();
		const end = 0.93 + 0.05 * next();
		while (y < Math.min(forkAt, end) && Math.abs(x) < 0.97) {
			y += 0.012;
			// Outer veins bend more to the side.
			x += (drift + 0.22 * x * y) * 0.012 + 0.0016 * (next() - 0.5);
			drift *= 0.985;
			points.push([x, y]);
		}
		const width = 5.2 * 0.72 ** order * (1.15 - 0.6 * y);
		// Wide and weak below narrow and strong gives a soft side.
		for (const [scale, light] of [
			[2.4, 50],
			[1.5, 70],
			[0.8, 120]
		]) {
			context.strokeStyle = order < 3 ? `rgb(${light},0,0)` : `rgb(0,${light},0)`;
			context.lineWidth = Math.max(width * scale, 1);
			context.beginPath();
			for (const [px, py] of points) {
				context.lineTo((0.5 + 0.5 * px) * SIZE, (1 - py) * SIZE);
			}
			context.stroke();
		}
		if (y >= end || Math.abs(x) >= 0.97 || order > 6) return;
		const angle = 0.16 + 0.22 * next();
		const straight = 0.35 * (next() - 0.5);
		grow(x, y, drift + angle * (0.5 + straight), order + 1);
		grow(x, y, drift - angle * (0.5 - straight), order + 1);
	};
	const count = 9;
	for (let i = 0; i < count; i++) {
		const x = (2 * (i + 0.5)) / count - 1;
		grow(0.86 * x + 0.05 * (next() - 0.5), 0, 0.1 * x, 0);
	}
	return canvas;
}

export class Tissue {
	readonly blades = new THREE.WebGLArrayRenderTarget(SIZE, SIZE, PETAL_LAYERS + LEAF_LAYERS, {
		depthBuffer: false,
		generateMipmaps: true,
		minFilter: THREE.LinearMipmapLinearFilter,
		magFilter: THREE.LinearFilter
	});
	readonly skin = new THREE.WebGLRenderTarget(SKIN_SIZE, SKIN_SIZE, {
		depthBuffer: false,
		generateMipmaps: true,
		minFilter: THREE.LinearMipmapLinearFilter,
		wrapS: THREE.RepeatWrapping,
		wrapT: THREE.RepeatWrapping
	});

	constructor(renderer: THREE.WebGLRenderer) {
		this.blades.texture.anisotropy = 8;
		this.skin.texture.anisotropy = 8;
		const veins = { value: null as THREE.Texture | null };
		const seed = { value: 0 };
		const material = (code: string) =>
			new THREE.ShaderMaterial({
				uniforms: { veins, seed },
				vertexShader: VERTEX,
				fragmentShader: NOISE + code,
				depthTest: false
			});
		const [petal, leaf, skin] = [PETAL + SLOPE_MAIN, LEAF + SLOPE_MAIN, SKIN].map(material);
		const quad = new FullScreenQuad(petal);
		for (let layer = 0; layer < PETAL_LAYERS + LEAF_LAYERS; layer++) {
			seed.value = layer + 1;
			if (layer < PETAL_LAYERS) veins.value = new THREE.CanvasTexture(drawVeins(layer + 1));
			else quad.material = leaf;
			renderer.setRenderTarget(this.blades, layer);
			quad.render(renderer);
			if (layer < PETAL_LAYERS) veins.value?.dispose();
		}
		quad.material = skin;
		seed.value = 0;
		renderer.setRenderTarget(this.skin);
		quad.render(renderer);
		renderer.setRenderTarget(null);
		for (const m of [petal, leaf, skin]) m.dispose();
		quad.dispose();
	}

	dispose() {
		this.blades.dispose();
		this.skin.dispose();
	}
}
