/**
 * Material of the realistic style.
 *
 * It is the physically based BSDF of Three.js (GGX reflection, Lambert
 * diffuse, sheen) with three additions:
 * - Petals and leaves are thin sheets. Light from behind goes through them.
 * - Each surface kind has its own roughness, sheen and translucency.
 * - Veins, bark and pollen are calculated in the shader. No textures.
 */

import * as THREE from 'three';

/** Same order as `Surface` in floraison-core/src/mesh.rs. */
const KINDS = ['smooth', 'petal', 'leaf', 'stem', 'bark', 'pollen'] as const;

interface Look {
	roughness: number;
	/** Velvet look at grazing angles, from the cells of the surface. */
	sheen: number;
	/** Fraction of the diffuse light that goes through. */
	translucency: number;
	/** Depth of the fine relief. */
	relief: number;
}

const LOOKS: Record<(typeof KINDS)[number], Look> = {
	smooth: { roughness: 0.42, sheen: 0.1, translucency: 0.2, relief: 0 },
	petal: { roughness: 0.58, sheen: 0.35, translucency: 0.5, relief: 1 },
	leaf: { roughness: 0.44, sheen: 0.05, translucency: 0.38, relief: 1 },
	stem: { roughness: 0.55, sheen: 0.12, translucency: 0.08, relief: 0.6 },
	bark: { roughness: 0.92, sheen: 0, translucency: 0, relief: 1 },
	pollen: { roughness: 0.95, sheen: 0.4, translucency: 0, relief: 1 }
};

const VERTEX_PARS = /* glsl */ `
attribute float surface;
varying float vSurface;
varying vec3 vObjectPosition;
`;

const VERTEX = /* glsl */ `
vSurface = surface;
vObjectPosition = position;
`;

const FRAGMENT_PARS = /* glsl */ `
uniform vec4 looks[ ${KINDS.length} ];
uniform float modelScale;
uniform float skyFromMap;
varying float vSurface;
varying vec3 vObjectPosition;

float hash3( vec3 p ) {
	p = fract( p * 0.3183099 + 0.1 );
	p *= 17.0;
	return fract( p.x * p.y * p.z * ( p.x + p.y + p.z ) );
}

float noise3( vec3 p ) {
	vec3 i = floor( p );
	vec3 f = p - i;
	f = f * f * ( 3.0 - 2.0 * f );
	return mix(
		mix( mix( hash3( i ), hash3( i + vec3( 1, 0, 0 ) ), f.x ),
			mix( hash3( i + vec3( 0, 1, 0 ) ), hash3( i + vec3( 1, 1, 0 ) ), f.x ), f.y ),
		mix( mix( hash3( i + vec3( 0, 0, 1 ) ), hash3( i + vec3( 1, 0, 1 ) ), f.x ),
			mix( hash3( i + vec3( 0, 1, 1 ) ), hash3( i + vec3( 1, 1, 1 ) ), f.x ), f.y ),
		f.z );
}

/* 1 on a line of a repeated pattern, 0 between lines. It becomes flat before
   the lines are smaller than a pixel. */
float lines( float x, float width ) {
	float pixel = fwidth( x );
	float d = abs( fract( x ) - 0.5 ) * 2.0;
	float line = 1.0 - smoothstep( width, width + 0.25 + pixel * 2.0, 1.0 - d );
	return line * ( 1.0 - smoothstep( 0.25, 0.6, pixel ) );
}

/* x = height of the relief, y = change of the brightness. */
vec2 detail( int kind ) {
	float across = 2.0 * vUv.x - 1.0;
	if ( kind == 1 ) {
		// Petal: veins fan out from the base, and fine cells run along them.
		float bend = across * ( 1.0 + 0.25 * vUv.y ) + 0.03 * sin( vUv.y * 9.0 + across * 5.0 );
		float veins = lines( bend * 7.0, 0.05 ) * smoothstep( 1.0, 0.55, vUv.y );
		float cells = noise3( vec3( across * 60.0, vUv.y * 9.0, 1.0 ) );
		cells = mix( cells, 0.5, smoothstep( 0.3, 0.9, fwidth( across * 60.0 ) ) );
		return vec2( - 0.35 * veins + 0.4 * cells, 0.16 * ( cells - 0.5 ) - 0.09 * veins );
	}
	if ( kind == 2 ) {
		// Leaf: one strong midrib and side veins that point to the tip.
		float midrib = 1.0 - smoothstep( 0.015, 0.06 + fwidth( across ), abs( across ) );
		float side = lines( vUv.y * 9.0 - abs( across ) * 2.4, 0.05 );
		float mottle = noise3( vec3( across * 9.0, vUv.y * 22.0, 4.0 ) );
		return vec2( - 1.1 * midrib - 0.6 * side, 0.3 * midrib + 0.14 * side + 0.2 * ( mottle - 0.5 ) );
	}
	if ( kind == 3 ) {
		float ribs = noise3( vec3( vUv.x * 26.0, vUv.y * 5.0, 2.0 ) );
		return vec2( 0.5 * ribs, 0.2 * ( ribs - 0.5 ) );
	}
	if ( kind == 4 ) {
		// Bark: long plates with dark cracks between them.
		vec3 p = vObjectPosition * modelScale;
		p += 0.35 * ( noise3( p * 14.0 ) - 0.5 ) * vec3( 0.1, 0.4, 0.1 );
		float plates = noise3( p * vec3( 46.0, 9.0, 46.0 ) );
		float cracks = 1.0 - smoothstep( 0.0, 0.13, abs( plates - 0.5 ) );
		float grain = noise3( p * vec3( 130.0, 40.0, 130.0 ) );
		return vec2( 0.45 * grain - 1.3 * cracks, 0.5 * ( grain - 0.5 ) - 0.5 * cracks );
	}
	if ( kind == 5 ) {
		float grains = noise3( vec3( vUv * vec2( 26.0, 18.0 ), 3.0 ) );
		return vec2( grains, 0.55 * ( grains - 0.5 ) );
	}
	return vec2( 0.0 );
}

/* Turn the normal by the screen derivatives of a height. */
vec3 reliefNormal( vec3 normal, float height ) {
	vec3 dx = dFdx( - vViewPosition );
	vec3 dy = dFdy( - vViewPosition );
	vec3 a = cross( dy, normal );
	vec3 b = cross( normal, dx );
	float det = dot( dx, a );
	// Triangles seen from the side have no usable derivatives.
	if ( abs( det ) < 1e-3 * dot( dx, dx ) ) return normal;
	vec3 slope = sign( det ) * ( dFdx( height ) * a + dFdy( height ) * b );
	return normalize( abs( det ) * normal - slope );
}
`;

/** Light that comes from behind a sheet and goes through it. */
const THIN_SHEET = /* glsl */ `
float sheetTranslucency = 0.0;
vec3 sheetColor = vec3( 0.0 );

void RE_Direct_Sheet( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	RE_Direct_Physical( directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight );
	float behind = saturate( - dot( geometryNormal, directLight.direction ) );
	// More light continues in its direction than to the sides.
	float forward = 1.0 + 1.5 * pow( saturate( - dot( geometryViewDir, directLight.direction ) ), 4.0 );
	reflectedLight.directDiffuse += behind * forward * sheetTranslucency * directLight.color * BRDF_Lambert( sheetColor );
}

#undef RE_Direct
#define RE_Direct RE_Direct_Sheet
`;

export class PlantMaterial extends THREE.MeshPhysicalMaterial {
	private readonly shared = {
		looks: {
			value: KINDS.map((k) => {
				const { roughness, sheen, translucency, relief } = LOOKS[k];
				return new THREE.Vector4(roughness, sheen, translucency, relief);
			})
		},
		modelScale: { value: 1 },
		skyFromMap: { value: 1 }
	};

	declare defines: Record<string, string>;

	constructor() {
		super({
			vertexColors: true,
			side: THREE.DoubleSide,
			sheen: 1,
			sheenRoughness: 0.45,
			ior: 1.4
		});
		this.defines = { ...this.defines, USE_UV: '' };
	}

	/** The bark pattern has the same size on a small shrub and on a tall tree. */
	setModelRadius(radius: number) {
		this.shared.modelScale.value = 1 / radius;
	}

	/** False if a light in the scene gives the diffuse light of the sky. */
	setSkyFromMap(on: boolean) {
		this.shared.skyFromMap.value = Number(on);
	}

	override customProgramCacheKey() {
		return 'plant';
	}

	override onBeforeCompile(shader: THREE.WebGLProgramParametersWithUniforms) {
		Object.assign(shader.uniforms, this.shared);
		const chunk = THREE.ShaderChunk;

		shader.vertexShader = replaceAll(shader.vertexShader, {
			'#include <common>': `#include <common>\n${VERTEX_PARS}`,
			'#include <begin_vertex>': `#include <begin_vertex>\n${VERTEX}`,
			// A sheet has two lit sides. Move the shadow lookup to the light,
			// not along the normal, or the back would be in its own shadow.
			'#include <shadowmap_vertex>': chunk.shadowmap_vertex.replace(
				'shadowWorldNormal * directionalLightShadows[ i ].shadowNormalBias',
				'inverseTransformDirection( directionalLights[ i ].direction, viewMatrix ) * directionalLightShadows[ i ].shadowNormalBias'
			),
			'#include <shadowmap_pars_vertex>': `#include <shadowmap_pars_vertex>
#if NUM_DIR_LIGHTS > 0
	struct DirectionalLight { vec3 direction; vec3 color; };
	uniform DirectionalLight directionalLights[ NUM_DIR_LIGHTS ];
#endif`
		});

		shader.fragmentShader = replaceAll(shader.fragmentShader, {
			'#include <lights_physical_pars_fragment>': `#include <lights_physical_pars_fragment>\n${THIN_SHEET}`,
			'#include <clipping_planes_pars_fragment>': `#include <clipping_planes_pars_fragment>\n${FRAGMENT_PARS}`,
			'#include <color_fragment>': `#include <color_fragment>
				int kind = int( vSurface + 0.5 );
				vec4 look = looks[ kind ];
				vec2 relief = detail( kind );
				diffuseColor.rgb *= 1.0 + relief.y;`,
			'#include <roughnessmap_fragment>': 'float roughnessFactor = look.x;',
			'#include <normal_fragment_maps>': `
				float reliefDepth = look.w * ( kind == 4 ? 0.006 / modelScale : 0.0012 / modelScale );
				normal = reliefNormal( normal, relief.x * reliefDepth );`,
			'#include <lights_physical_fragment>': `#include <lights_physical_fragment>
				material.sheenColor = mix( vec3( 1.0 ), diffuseColor.rgb, 0.6 ) * look.y;
				sheetTranslucency = look.z;
				// The light crosses the pigment, so its color is stronger.
				float brightest = max3( diffuseColor.rgb );
				sheetColor = diffuseColor.rgb * mix( vec3( 1.0 ), diffuseColor.rgb / max( brightest, 1e-3 ), 0.6 );
				material.diffuseColor *= 1.0 - 0.35 * sheetTranslucency;`,
			// Reflections on edges can be much too bright for one pixel.
			'#include <opaque_fragment>': `outgoingLight = min( outgoingLight, vec3( 3.0 ) );
				#include <opaque_fragment>`,
			// The map always gives the reflections, but not always the diffuse light.
			'#include <lights_fragment_end>': `
				#ifdef USE_ENVMAP
					iblIrradiance *= skyFromMap;
				#endif
				#include <lights_fragment_end>
				#ifdef USE_ENVMAP
					reflectedLight.indirectDiffuse += skyFromMap * sheetTranslucency * getIBLIrradiance( - geometryNormal ) * BRDF_Lambert( sheetColor );
				#endif`
		});
	}
}

/** Fails if Three.js no longer has one of the chunks. */
function replaceAll(source: string, changes: Record<string, string>): string {
	for (const [from, to] of Object.entries(changes)) {
		if (!source.includes(from)) throw new Error(`Shader part not found: ${from}`);
		source = source.replace(from, () => to);
	}
	return source;
}
