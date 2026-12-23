/** Place of the pointer in an element. The top left is 0, 0 and the bottom right 1, 1. */
export function placeIn(element: Element, event: PointerEvent): [number, number] {
	const box = element.getBoundingClientRect();
	return [(event.clientX - box.left) / box.width, (event.clientY - box.top) / box.height];
}

/**
 * True if a pointer event is part of a drag: the button goes down or stays
 * down. The element then gets the events outside of it too.
 */
export function isDrag(event: PointerEvent & { currentTarget: Element }): boolean {
	if (event.type === 'pointerdown') event.currentTarget.setPointerCapture(event.pointerId);
	return event.type === 'pointerdown' || event.buttons > 0;
}
