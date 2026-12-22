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

/** Hue, saturation and lightness from 0 to 1. The hue wraps around. */
export const hslToRgb = (h: number, s: number, l: number): Color => {
	const a = s * Math.min(l, 1 - l);
	const channel = (n: number) => {
		const k = (((n + h * 12) % 12) + 12) % 12;
		return l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1));
	};
	return [channel(0), channel(8), channel(4)];
};
