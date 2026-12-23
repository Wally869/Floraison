import { describe, expect, it } from 'vitest';
import { hexToRgb, hsvToRgb, rgbToHex, rgbToHsv } from './colors';

describe('hue, saturation and value', () => {
	it.each(['#ff0000', '#00ff00', '#0000ff', '#714b4b', '#224466', '#ffffff', '#000000', '#f3e109'])(
		'%s survives the conversion',
		(hex) => {
			expect(rgbToHex(hsvToRgb(...rgbToHsv(hexToRgb(hex))))).toBe(hex);
		}
	);
});
