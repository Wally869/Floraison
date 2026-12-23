import type { Color } from '../params';

/** `[1, 0.5, 0]` to `#ff8000`. */
export const rgbToHex = (rgb: Color): string =>
	'#' +
	rgb
		.map((c) =>
			Math.round(Math.min(Math.max(c, 0), 1) * 255)
				.toString(16)
				.padStart(2, '0')
		)
		.join('');

/** `#ff8000` to `[1, 0.5, 0]`. */
export const hexToRgb = (hex: string): Color => {
	const n = parseInt(hex.replace('#', ''), 16);
	return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
};

/** Hue, saturation and value from 0 to 1. */
export const hsvToRgb = (h: number, s: number, v: number): Color => {
	const channel = (n: number) => {
		const k = (n + h * 6) % 6;
		return v - v * s * Math.max(0, Math.min(k, 4 - k, 1));
	};
	return [channel(5), channel(3), channel(1)];
};

export const rgbToHsv = ([r, g, b]: Color): [number, number, number] => {
	const v = Math.max(r, g, b);
	const range = v - Math.min(r, g, b);
	if (range === 0) return [0, 0, v];
	const h =
		v === r ? ((g - b) / range + 6) % 6 : v === g ? (b - r) / range + 2 : (r - g) / range + 4;
	return [h / 6, range / v, v];
};

/** Hue, saturation and lightness from 0 to 1. The hue wraps around. */
export const hslToRgb = (h: number, s: number, l: number): Color => {
	const a = s * Math.min(l, 1 - l);
	const channel = (n: number) => {
		const k = (((n + h * 12) % 12) + 12) % 12;
		return l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1));
	};
	return [channel(0), channel(8), channel(4)];
};
