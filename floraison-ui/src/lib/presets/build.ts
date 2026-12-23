/** Short notation for presets. */

import {
	flower,
	jitter,
	petal,
	pistil,
	receptacle,
	sepal,
	stamen,
	tube,
	whorl,
	type Color,
	type FlowerParams,
	type InflorescenceParams,
	type Jitter,
	type PetalParams,
	type PistilParams,
	type ReceptacleParams,
	type StamenParams,
	type TreeParams,
	type TubeParams,
	type Whorl
} from '../params';
import { hexToRgb } from '../utils/colors';

export interface Preset {
	name: string;
	/** Botanical name. */
	species: string;
	/** Form used to group the presets in the UI. */
	group:
		| 'Single flowers'
		| 'Heads'
		| 'Bells and trumpets'
		| 'Bilateral flowers'
		| 'Inflorescences'
		| 'Trees and shrubs';
	flower: FlowerParams;
	/** Flower models younger than `flower`, youngest first. */
	younger?: FlowerParams[];
	inflorescence?: InflorescenceParams;
	tree?: TreeParams;
}

export const hex = (value: string): Color => hexToRgb(value);

const rad = (degrees: number) => (degrees * Math.PI) / 180;

interface WhorlOptions {
	/** Angle of the first organ in degrees. */
	offset?: number;
	scale?: number;
	innerScale?: number;
	/** Geometry for this whorl only. */
	shape?: Partial<PetalParams>;
}

const options = ({ offset = 0, scale = 1, innerScale, shape }: WhorlOptions): Partial<Whorl> => ({
	rotation_offset: rad(offset),
	scale,
	inner_scale: innerScale ?? null,
	shape: shape ? petal(shape) : null
});

/** `count` organs in radial symmetry. `tilt`: 0 = upright, 90 = horizontal. */
export const ring = (count: number, radius: number, tilt: number, o: WhorlOptions = {}): Whorl =>
	whorl({ count, radius, tilt_angle: rad(tilt), ...options(o) });

/** One organ at `angle` degrees. In a bilateral flower, 90 = top, 270 = bottom. */
export const single = (angle: number, radius: number, tilt: number, o: WhorlOptions = {}): Whorl =>
	ring(1, radius, tilt, { ...o, offset: angle });

/** A left-right pair at `angle` and `180 - angle` degrees. */
export const pair = (angle: number, radius: number, tilt: number, o: WhorlOptions = {}): Whorl => ({
	...ring(2, radius, tilt, { ...o, offset: angle }),
	pattern: { CustomOffset: rad(180 - 2 * angle) }
});

/** Golden spiral over a region. Radius and tilt are [inner, outer]. */
export const spiral = (
	count: number,
	[inner, outer]: [number, number],
	[innerTilt, outerTilt]: [number, number],
	o: WhorlOptions = {}
): Whorl =>
	whorl({
		count,
		radius: outer,
		inner_radius: inner,
		tilt_angle: rad(outerTilt),
		inner_tilt: rad(innerTilt),
		pattern: 'GoldenSpiral',
		...options(o)
	});

/** Golden spiral with as many organs as fit in the region. */
export const fill = (
	radius: [number, number],
	tilt: [number, number],
	o: WhorlOptions = {}
): Whorl => ({ ...spiral(0, radius, tilt, o), indefinite: true });

interface FlowerSpec {
	petals?: Whorl[];
	sepals?: Whorl[];
	stamens?: Whorl[];
	pistils?: Whorl[];
	petal?: Partial<PetalParams>;
	sepal?: Partial<PetalParams>;
	stamen?: Partial<StamenParams>;
	pistil?: Partial<PistilParams>;
	receptacle?: Partial<ReceptacleParams>;
	tube?: Partial<TubeParams>;
	jitter?: Partial<Jitter>;
	/** Petal color of the buds. */
	bud?: Color;
}

/** Build a flower. Whorls that are not given are absent. */
export const build = (s: FlowerSpec): FlowerParams =>
	flower({
		diagram: {
			petal_whorls: s.petals ?? [],
			sepal_whorls: s.sepals ?? [],
			stamen_whorls: s.stamens ?? [],
			pistil_whorls: s.pistils ?? [],
			jitter: jitter(s.jitter)
		},
		petal: petal(s.petal),
		sepal: sepal(s.sepal),
		stamen: stamen(s.stamen),
		pistil: pistil(s.pistil),
		receptacle: receptacle(s.receptacle),
		tube: s.tube ? tube(s.tube) : null,
		color_bud: s.bud ?? null
	});
