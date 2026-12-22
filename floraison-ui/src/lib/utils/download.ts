/** Save a blob as `floraison_<name>_<time>.<extension>`. */
export function download(blob: Blob, name: string, extension: string) {
	const time = new Date().toISOString().slice(0, 19).replace(/:/g, '-');
	const link = document.createElement('a');
	link.href = URL.createObjectURL(blob);
	link.download = `floraison_${name}_${time}.${extension}`;
	link.click();
	URL.revokeObjectURL(link.href);
}
