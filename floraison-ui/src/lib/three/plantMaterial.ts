/**
 * Material of the realistic style: a BSDF for thin plant tissue.
 *
 * - Surface: rough reflection (GGX) with Fresnel.
 * - Inside: the sheet scatters light and its pigment absorbs it. The
 *   Kubelka-Munk equations give how much comes back and how much goes through,
 *   from the thickness and the pigment at each point. Red petals become deeper
 *   red against the light, and thick veins become dark.
 * - Reflected light leaves a rough surface (Oren-Nayar). Light that goes
 *   through is partly diffuse and partly a wide lobe around its direction.
 *
 * Reflected, transmitted and absorbed light together are never more than the
 * light that arrives. The maps of `tissue.ts` give thickness, veins and relief.
 */

import * as THREE from 'three';
import { LEAF_LAYERS, PETAL_LAYERS, type Tissue } from './tissue';

/** Same order as `Surface` in floraison-core/src/mesh.rs. */
const KINDS = ['smooth', 'petal', 'leaf', 'stem', 'bark', 'pollen'] as const;

interface Look {
	roughness: number;
	/** Optical thickness: how often light is scattered on its way through. */
	scatter: number;
	/** Pigment on the back as a fraction of the front. */
	back: number;
	/** Strength of the relief. */
	relief: number;
	/** Mirror-like reflection, as a fraction of that of a smooth wet surface. */
	gloss: number;
}

const LOOKS: Record<(typeof KINDS)[number], Look> = {
	smooth: { roughness: 0.68, scatter: 3.2, back: 1, relief: 1.6, gloss: 0.45 },
	petal: { roughness: 0.62, scatter: 1.3, back: 0.62, relief: 1, gloss: 1 },
	leaf: { roughness: 0.4, scatter: 1.15, back: 0.5, relief: 1, gloss: 1 },
	stem: { roughness: 0.62, scatter: 12, back: 1, relief: 1.1, gloss: 0.6 },
	bark: { roughness: 0.92, scatter: 40, back: 1, relief: 1, gloss: 1 },
	pollen: { roughness: 0.95, scatter: 9, back: 1, relief: 3.2, gloss: 0.12 }
};

const VERTEX_PARS = /* glsl */ `
attribute float surface;
attribute vec2 organ;
varying float vSurface;
varying vec2 vOrgan;
varying vec3 vObjectPosition;
`;

const VERTEX = /* glsl */ `
vSurface = surface;
vOrgan = organ;
vObjectPosition = position;
`;

const FRAGMENT_PARS = /* glsl */ `
precision highp sampler2DArray;
uniform vec4 looks[ ${KINDS.length} ];
uniform float gloss[ ${KINDS.length} ];
uniform float modelScale;
uniform float skyFromMap;
uniform sampler2DArray blades;
uniform sampler2D skin;
varying float vSurface;
varying vec2 vOrgan;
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

/* What the maps say about one point of the plant. */
struct Tissue {
	vec3 color;      // color of a very thick layer
	float thickness; // factor for the optical thickness
	float pigment;   // factor for the absorption
	vec2 slope;      // along the width and the length
	float height;    // for organs without a map
	float roughness; // factor
};

Tissue readBlade( vec3 color, bool isLeaf, bool isBack ) {
	Tissue t;
	float seed = floor( vOrgan.x * 4096.0 + 0.5 );
	float across = vUv.x;
	float ratio = abs( vOrgan.y );
	// A tube is a ring of petals that have grown together.
	bool isTube = vOrgan.y < 0.0;
	float flip = 1.0;
	if ( isTube ) {
		float turn = fract( vUv.x * 2.5 ) * 2.0;
		flip = turn > 1.0 ? - 1.0 : 1.0;
		across = turn > 1.0 ? 2.0 - turn : turn;
	} else if ( mod( seed, 2.0 ) > 0.5 ) {
		across = 1.0 - across;
		flip = - 1.0;
	}
	// The rows of the mesh are denser near the tip.
	float along = isTube ? vUv.y : 1.0 - pow( 1.0 - min( vUv.y, 0.99999 ), 1.5 );
	// Long narrow leaves, as of tulips and grasses, have parallel veins.
	bool isNet = isLeaf && ratio > 0.4;
	float layer = isNet ? ${PETAL_LAYERS}.0 + mod( seed, ${LEAF_LAYERS}.0 ) : mod( floor( seed / 2.0 ), ${PETAL_LAYERS}.0 );
	vec4 blade = texture( blades, vec3( across, along, layer ) );

	vec2 place = vec2( vUv.x * ratio, along ) + vec2( fract( seed * 0.137 ), fract( seed * 0.731 ) );
	vec4 cells = texture2D( skin, place * ( isLeaf ? 5.0 : 4.0 ) );
	vec4 patches = texture2D( skin, place * 0.9 + 0.37 );
	float uneven = 2.0 * patches.a - 1.0;
	float fine = 2.0 * cells.a - 1.0;

	t.slope = ( blade.rg * 2.0 - 1.0 ) * vec2( flip, 1.0 ) * ( isLeaf ? 0.9 : 0.42 );
	t.slope += ( cells.rg * 2.0 - 1.0 ) * ( isLeaf ? 0.4 : 0.22 );
	t.height = 0.0;
	t.thickness = 2.0 * blade.b * ( 1.0 + 0.2 * uneven );
	t.color = color;
	float edge = max( abs( 2.0 * vUv.x - 1.0 ) * ( isTube ? 0.0 : 1.0 ), along );
	float own = fract( seed * 0.6180339 );
	if ( isLeaf ) {
		// Leaves absorb nearly all blue light.
		t.color *= vec3( 1.1, 1.0, 0.45 );
		// Veins have little chlorophyll.
		t.pigment = ( 1.0 + 0.55 * uneven + 0.25 * fine ) * ( 1.0 - 0.62 * blade.a ) * mix( 0.8, 1.25, own );
		t.roughness = 1.0 + 0.35 * fine + 0.3 * blade.a;
		if ( isBack ) t.roughness *= 1.6;
	} else {
		t.pigment = ( 1.0 + 0.6 * uneven + 0.22 * fine ) * ( 1.0 + 0.85 * blade.a ) * mix( 0.75, 1.3, own );
		t.roughness = 1.0 + 0.25 * fine;
		// The base is a little green.
		t.color = mix( t.color, vec3( 0.5, 0.58, 0.16 ), 0.4 * smoothstep( 0.16, 0.0, along ) );
	}
	// Some margins are dry and brown, and some points are bruised.
	float dry = smoothstep( 0.9, 1.0, edge + 0.09 * uneven + 0.03 * fine - 0.05 * ( 1.0 - own ) );
	float spots = smoothstep( 0.45, 0.62, 2.0 * texture2D( skin, place * 1.7 + 0.61 ).a - 1.0 + 0.12 * own );
	t.color = mix( t.color, vec3( 0.27, 0.13, 0.045 ), 0.5 * dry * own + 0.22 * spots * own );
	if ( isBack ) {
		t.pigment *= looks[ isLeaf ? 2 : 1 ].z;
		t.slope *= - 1.0;
	}
	return t;
}

Tissue readOther( vec3 color, int kind ) {
	Tissue t = Tissue( color, 1.0, 1.0, vec2( 0.0 ), 0.0, 1.0 );
	float own = fract( vOrgan.x * 7.31 );
	float shift = 40.0 * vOrgan.x;
	if ( kind == 0 ) {
		// Long cells, soft fibers and cloudy pigment.
		float cells = noise3( vec3( vUv.x * 44.0, vUv.y * 90.0, shift ) );
		float fibers = noise3( vec3( vUv.x * 20.0, vUv.y * 4.0, shift + 5.0 ) );
		float clouds = noise3( vec3( vUv.x * 4.0, vUv.y * 9.0, shift + 9.0 ) );
		t.height = 0.45 * cells + 0.55 * fibers;
		t.pigment = ( 0.35 + 0.35 * cells + 0.5 * fibers + 0.9 * clouds ) * mix( 0.75, 1.3, own );
		t.roughness = 0.85 + 0.4 * cells;
	} else if ( kind == 3 ) {
		float ribs = noise3( vec3( vUv.x * 26.0, vUv.y * 5.0, 2.0 ) );
		float patches = noise3( vObjectPosition * modelScale * 14.0 );
		t.height = 0.5 * ribs;
		t.pigment = 0.6 + 0.4 * ribs + 0.5 * patches;
	} else if ( kind == 4 ) {
		// Bark: long plates with dark cracks between them.
		vec3 p = vObjectPosition * modelScale;
		p += 0.35 * ( noise3( p * 14.0 ) - 0.5 ) * vec3( 0.1, 0.4, 0.1 );
		float plates = noise3( p * vec3( 46.0, 9.0, 46.0 ) );
		float cracks = 1.0 - smoothstep( 0.0, 0.13, abs( plates - 0.5 ) );
		float grain = noise3( p * vec3( 130.0, 40.0, 130.0 ) );
		t.height = 0.45 * grain - 1.3 * cracks;
		t.pigment = 0.7 + 0.9 * ( 1.0 - grain ) + 1.2 * cracks;
	} else {
		// Grains on grains. The gaps between them are dark.
		float grains = noise3( vec3( vUv * vec2( 30.0, 22.0 ), shift ) );
		float dust = noise3( vec3( vUv * vec2( 74.0, 52.0 ), shift + 3.0 ) );
		float clouds = noise3( vec3( vUv * vec2( 5.0, 4.0 ), shift + 7.0 ) );
		t.height = 0.7 * grains + 0.3 * dust;
		t.pigment = ( 0.15 + 0.9 * ( 1.0 - grains ) + 0.3 * dust + 0.5 * clouds ) * mix( 0.7, 1.35, own );
		t.color = color * ( 0.78 + 0.42 * smoothstep( 0.15, 0.6, grains ) );
	}
	return t;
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

/* Turn the normal by a slope in the directions of the width and the length. */
vec3 slopeNormal( vec3 normal, vec2 slope ) {
	vec3 dx = dFdx( - vViewPosition ), dy = dFdy( - vViewPosition );
	vec2 ux = dFdx( vUv ), uy = dFdy( vUv );
	vec3 a = cross( dy, normal ), b = cross( normal, dx );
	float det = dot( dx, a );
	if ( abs( det ) < 1e-3 * dot( dx, dx ) ) return normal;
	vec3 width = sign( det ) * ( a * ux.x + b * uy.x );
	vec3 length_ = sign( det ) * ( a * ux.y + b * uy.y );
	vec3 turn = slope.x * normalize( width + 1e-9 ) + slope.y * normalize( length_ + 1e-9 );
	vec3 bent = normalize( normal - turn );
	// The visible side of a bump never looks away from the camera.
	vec3 view = normalize( vViewPosition );
	return normalize( bent + view * max( 0.12 - dot( bent, view ), 0.0 ) );
}

/* Kubelka-Munk: light that a sheet sends back and lets through. "color" is
   what a very thick layer looks like. */
void sheetLight( vec3 color, float scatter, float pigment, out vec3 back, out vec3 through ) {
	color = clamp( color, 0.004, 0.965 );
	// A thin sheet looks paler than a thick layer. More pigment corrects this,
	// so that the reflected light has the hue of the color.
	vec3 absorb = pigment * ( 1.0 + 1.7 * color ) * ( 1.0 - color ) * ( 1.0 - color ) / ( 2.0 * color );
	vec3 a = 1.0 + absorb;
	vec3 b = sqrt( a * a - 1.0 );
	vec3 x = min( b * scatter, 30.0 );
	vec3 rise = tanh( x );
	vec3 down = a * rise + b;
	back = rise / down;
	through = b / ( down * cosh( x ) );
}
`;

const BSDF = /* glsl */ `
vec3 sheetBack = vec3( 0.0 );
vec3 sheetThrough = vec3( 0.0 );
/* Light in the shadow of another petal. It has gone through that petal. */
vec3 throughOthers = vec3( 0.0 );

float fresnelIn( float c ) { return 1.0 - ( 0.028 + 0.972 * pow( 1.0 - c, 5.0 ) ); }

/* Rough diffuse reflection (Oren-Nayar in the form of Fujii, with constant energy). */
float roughDiffuse( float nl, float nv, float lv ) {
	const float sigma = 0.55;
	const float a = 1.0 / ( PI + ( PI / 2.0 - 2.0 / 3.0 ) * sigma );
	float s = lv - nl * nv;
	float t = s > 0.0 ? max( max( nl, nv ), 1e-3 ) : 1.0;
	return max( a * ( 1.0 + sigma * s / t ), 0.0 );
}

void RE_Direct_Tissue( const in IncidentLight directLight, const in vec3 geometryPosition, const in vec3 geometryNormal, const in vec3 geometryViewDir, const in vec3 geometryClearcoatNormal, const in PhysicalMaterial material, inout ReflectedLight reflectedLight ) {
	vec3 l = directLight.direction;
	float nl = dot( geometryNormal, l );
	float nv = max( dot( geometryNormal, geometryViewDir ), 1e-3 );
	vec3 light = abs( nl ) * directLight.color;
	// The light goes through the surface two times.
	float enter = 1.08 * fresnelIn( abs( nl ) ) * fresnelIn( nv );
	if ( nl > 0.0 ) {
		reflectedLight.directSpecular += light * BRDF_GGX( l, geometryViewDir, geometryNormal, material );
		reflectedLight.directDiffuse += light * enter * sheetBack * roughDiffuse( nl, nv, dot( l, geometryViewDir ) );
	} else {
		// The lobe is the reflection of a rough mirror, seen from the other side.
		vec3 h = normalize( l - 2.0 * nl * geometryNormal + geometryViewDir );
		const float alpha = 0.42;
		float lobe = D_GGX( alpha, saturate( dot( geometryNormal, h ) ) ) * V_GGX_SmithCorrelated( alpha, - nl, nv );
		reflectedLight.directDiffuse += light * enter * sheetThrough * mix( RECIPROCAL_PI, lobe, 0.45 );
	}
}

#undef RE_Direct
#define RE_Direct RE_Direct_Tissue
`;

export class PlantMaterial extends THREE.MeshPhysicalMaterial {
	private readonly shared = {
		looks: {
			value: KINDS.map((k) => {
				const { roughness, scatter, back, relief } = LOOKS[k];
				return new THREE.Vector4(roughness, scatter, back, relief);
			})
		},
		gloss: { value: KINDS.map((k) => LOOKS[k].gloss) },
		modelScale: { value: 1 },
		skyFromMap: { value: 1 },
		blades: { value: null as THREE.Texture | null },
		skin: { value: null as THREE.Texture | null }
	};

	declare defines: Record<string, string>;

	constructor(tissue: Tissue) {
		super({ vertexColors: true, side: THREE.DoubleSide, ior: 1.4 });
		this.defines = { ...this.defines, USE_UV: '' };
		this.shared.blades.value = tissue.blades.texture;
		this.shared.skin.value = tissue.skin.texture;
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
			'#include <shadowmap_vertex>': replaceAll(chunk.shadowmap_vertex, {
				'shadowWorldNormal * directionalLightShadows[ i ].shadowNormalBias':
					'inverseTransformDirection( directionalLights[ i ].direction, viewMatrix ) * directionalLightShadows[ i ].shadowNormalBias'
			}),
			'#include <shadowmap_pars_vertex>': `#include <shadowmap_pars_vertex>
#if NUM_DIR_LIGHTS > 0
	struct DirectionalLight { vec3 direction; vec3 color; };
	uniform DirectionalLight directionalLights[ NUM_DIR_LIGHTS ];
#endif`
		});

		shader.fragmentShader = replaceAll(shader.fragmentShader, {
			'#include <lights_physical_pars_fragment>': `#include <lights_physical_pars_fragment>\n${BSDF}`,
			'#include <clipping_planes_pars_fragment>': `#include <clipping_planes_pars_fragment>\n${FRAGMENT_PARS}`,
			'#include <color_fragment>': `#include <color_fragment>
				int kind = int( vSurface + 0.5 );
				vec4 look = looks[ kind ];
				bool isBlade = kind == 1 || kind == 2;
				Tissue tissue;
				if ( isBlade ) tissue = readBlade( diffuseColor.rgb, kind == 2, ! gl_FrontFacing );
				else tissue = readOther( diffuseColor.rgb, kind );`,
			'#include <roughnessmap_fragment>':
				'float roughnessFactor = clamp( look.x * tissue.roughness, 0.05, 1.0 );',
			'#include <normal_fragment_maps>': `
				if ( isBlade ) normal = slopeNormal( normal, look.w * tissue.slope );
				else normal = reliefNormal( normal, look.w * tissue.height * ( kind == 4 ? 0.006 : 0.0012 ) / modelScale );`,
			'#include <lights_physical_fragment>': `#include <lights_physical_fragment>
				sheetLight( tissue.color, look.y * tissue.thickness, max( tissue.pigment, 0.05 ), sheetBack, sheetThrough );
				throughOthers = isBlade || kind == 0 ? 0.75 * sheetThrough : vec3( 0.0 );
				material.specularColor *= gloss[ kind ];
				material.specularF90 *= gloss[ kind ];
				material.diffuseColor = sheetBack;`,
			'#include <lights_fragment_begin>': replaceAll(chunk.lights_fragment_begin, {
				'directLight.color *= ( directLight.visible && receiveShadow ) ? getShadow( directionalShadowMap[ i ]':
					'directLight.color *= mix( throughOthers, vec3( 1.0 ), ( directLight.visible && receiveShadow ) ? getShadow( directionalShadowMap[ i ]',
				'vDirectionalShadowCoord[ i ] ) : 1.0;': 'vDirectionalShadowCoord[ i ] ) : 1.0 );'
			}),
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
					reflectedLight.indirectDiffuse += skyFromMap * getIBLIrradiance( - geometryNormal ) * BRDF_Lambert( sheetThrough );
				#endif`
		});
	}
}

/** Fails if Three.js no longer has one of the parts. */
function replaceAll(source: string, changes: Record<string, string>): string {
	for (const [from, to] of Object.entries(changes)) {
		if (!source.includes(from)) throw new Error(`Shader part not found: ${from}`);
		source = source.replace(from, () => to);
	}
	return source;
}
