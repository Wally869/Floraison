/** Moss and soil below the plant, for the realistic style. It fades into the garden. */

import * as THREE from 'three';
import { FullScreenQuad } from 'three/examples/jsm/postprocessing/Pass.js';
import { NOISE, VERTEX } from './tissue';

const SIZE = 1024;
/** Half of the width of one repetition, in units of the plant. */
const TILE = 3.3;

const HEIGHT = /* glsl */ `
/* x = height, y = how much moss there is, z = one number for each tuft. */
vec3 land( vec2 p ) {
	vec2 bend = 0.012 * vec2( wave( p * 12.0, vec2( 12.0 ) ), wave( p * 12.0 + 6.0, vec2( 12.0 ) ) );
	float hills = wave( p * 4.0, vec2( 4.0 ) ) + 0.5 * wave( p * 9.0, vec2( 9.0 ) );
	float moss = smoothstep( - 0.35, 0.05, hills + 0.35 * wave( p * 23.0, vec2( 23.0 ) ) );
	float tufts = 0.0, own = 0.0;
	for ( float k = 0.0; k < 2.0; k ++ ) {
		float n = 38.0 + 47.0 * k;
		vec2 q = ( p + bend ) * n, i = floor( q );
		for ( int y = - 1; y <= 1; y ++ ) for ( int x = - 1; x <= 1; x ++ ) {
			vec2 id = mod( i + vec2( x, y ), vec2( n ) );
			vec2 r = q - i - vec2( x, y ) - hash2( id );
			float star = 0.75 + 0.25 * cos( 7.0 * atan( r.y, r.x ) + 40.0 * hash2( id + 5.0 ).x );
			float top = ( 1.0 - 0.35 * k ) * exp( - 3.2 * dot( r, r ) / star );
			if ( top > tufts ) { tufts = top; own = hash2( id + 2.0 ).y; }
		}
	}
	float crumbs = 0.25 * smoothstep( 0.0, 0.7, cellBorder( p * 44.0, vec2( 44.0 ) ) ) + 0.35 * wave( p * 61.0, vec2( 61.0 ) ) + 0.25 * wave( p * 127.0, vec2( 127.0 ) );
	return vec3( 0.014 * hills + mix( 0.006 * crumbs, 0.012 + 0.02 * tufts, moss ), moss, own * tufts );
}`;

const COLOR = /* glsl */ `
void main() {
	vec3 here = land( vPlace );
	float hills = wave( vPlace * 4.0, vec2( 4.0 ) ) + 0.5 * wave( vPlace * 9.0, vec2( 9.0 ) );
	float up = clamp( ( here.x - 0.014 * hills ) / 0.03, 0.0, 1.0 );
	float tone = wave( vPlace * 7.0 + 3.0, vec2( 7.0 ) );
	vec3 soil = mix( vec3( 0.008, 0.006, 0.004 ), vec3( 0.04, 0.028, 0.018 ), clamp( up * 5.0, 0.0, 1.0 ) );
	vec3 moss = mix( vec3( 0.006, 0.01, 0.004 ), vec3( 0.045, 0.06, 0.018 ), up * up );
	moss *= mix( vec3( 0.75, 0.9, 0.9 ), vec3( 1.2, 1.05, 0.8 ), clamp( 0.5 + tone + 0.5 * ( here.z - 0.3 ), 0.0, 1.0 ) );
	gl_FragColor = vec4( pow( mix( soil, moss, here.y ), vec3( 1.0 / 2.2 ) ), 1.0 );
}`;

const NORMAL = /* glsl */ `
void main() {
	const float e = 1.0 / ${SIZE}.0;
	vec2 slope = vec2( land( vPlace + vec2( e, 0.0 ) ).x, land( vPlace + vec2( 0.0, e ) ).x )
		- vec2( land( vPlace - vec2( e, 0.0 ) ).x, land( vPlace - vec2( 0.0, e ) ).x );
	gl_FragColor = vec4( 0.5 + 0.5 * normalize( vec3( - slope / ( 2.0 * e ), 1.0 ) ), 1.0 );
}`;

const FADE = /* glsl */ `
void main() {
	float r = 2.0 * length( vPlace - 0.5 );
	float edge = r + 0.12 * wave( vPlace * 9.0, vec2( 9.0 ) );
	gl_FragColor = vec4( vec3( 1.0 - smoothstep( 0.15, 0.7, edge ) ), 1.0 );
}`;

export class Ground {
	/** Lies at height 0 with a radius of 1. */
	readonly mesh: THREE.Mesh<THREE.PlaneGeometry, THREE.MeshStandardMaterial>;
	private maps: THREE.WebGLRenderTarget[];

	constructor(renderer: THREE.WebGLRenderer) {
		const bake = (code: string, size: number) => {
			const target = new THREE.WebGLRenderTarget(size, size, {
				depthBuffer: false,
				generateMipmaps: true,
				minFilter: THREE.LinearMipmapLinearFilter,
				wrapS: THREE.RepeatWrapping,
				wrapT: THREE.RepeatWrapping,
				anisotropy: 8
			});
			const quad = new FullScreenQuad(
				new THREE.ShaderMaterial({
					uniforms: { seed: { value: 5 } },
					vertexShader: VERTEX,
					fragmentShader: NOISE + HEIGHT + code
				})
			);
			renderer.setRenderTarget(target);
			quad.render(renderer);
			renderer.setRenderTarget(null);
			(quad.material as THREE.Material).dispose();
			quad.dispose();
			return target;
		};
		this.maps = [bake(COLOR, SIZE), bake(NORMAL, SIZE), bake(FADE, 256)];
		const [map, normalMap, alphaMap] = this.maps.map((m) => m.texture);
		const material = new THREE.MeshStandardMaterial({
			map,
			normalMap,
			alphaMap,
			roughness: 0.95,
			transparent: true,
			depthWrite: false,
			// Petals that lie on the ground stay in front of it.
			polygonOffset: true,
			polygonOffsetFactor: 1,
			polygonOffsetUnits: 4
		});
		material.onBeforeCompile = (shader) => {
			// The render target has no sRGB format, so decode the color here.
			shader.fragmentShader = shader.fragmentShader.replace(
				'#include <map_fragment>',
				`vec2 turned = mat2( 0.8, 0.6, - 0.6, 0.8 ) * vMapUv;
				// Three sizes together hide the repetition.
				vec3 land = texture2D( map, vMapUv ).rgb * 0.5 + texture2D( map, turned * 0.43 ).rgb * 0.3 + texture2D( map, turned.yx * 0.17 ).rgb * 0.2;
				diffuseColor.rgb *= pow( land, vec3( 2.2 ) );`
			);
		};
		this.mesh = new THREE.Mesh(new THREE.PlaneGeometry(2, 2).rotateX(-Math.PI / 2), material);
		this.mesh.receiveShadow = true;
		this.mesh.renderOrder = -1;
	}

	/** Put it below a plant. The moss has the same size for all plants. */
	place(position: THREE.Vector3, radius: number) {
		this.mesh.position.copy(position);
		this.mesh.scale.setScalar(radius);
		for (const map of this.maps.slice(0, 2))
			map.texture.repeat.setScalar(Math.max(radius / TILE, 1));
	}

	dispose() {
		for (const map of this.maps) map.dispose();
		this.mesh.geometry.dispose();
		this.mesh.material.dispose();
	}
}
