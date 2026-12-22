import type { MeshArrays, WorkerReply } from './generation.worker';
import GenerationWorker from './generation.worker?worker';

interface Job {
	json: string;
	reframe: boolean;
}

interface Handlers {
	onMesh: (mesh: MeshArrays, reframe: boolean, milliseconds: number) => void;
	onError: (message: string) => void;
	onBusy: (busy: boolean) => void;
}

/**
 * Sends jobs to the worker, one at a time. A job that waits is replaced by the
 * next one, so fast slider moves do not make a queue.
 */
export class Generator {
	private worker = new GenerationWorker();
	private running: Job | null = null;
	private waiting: Job | null = null;

	constructor(private handlers: Handlers) {
		this.worker.onmessage = ({ data }: MessageEvent<WorkerReply>) => {
			if ('error' in data) handlers.onError(data.error);
			else handlers.onMesh(data.mesh, this.running?.reframe ?? false, data.milliseconds);
			this.next();
		};
		this.worker.onerror = (event) => {
			handlers.onError(event.message || 'The generation worker did not start');
			this.next();
		};
	}

	request(job: Job) {
		// Do not lose the camera request of a job that is replaced.
		if (this.waiting?.reframe) job.reframe = true;
		this.waiting = job;
		if (!this.running) this.next();
	}

	private next() {
		this.running = this.waiting;
		this.waiting = null;
		if (this.running) this.worker.postMessage(this.running.json);
		this.handlers.onBusy(this.running !== null);
	}

	dispose() {
		this.worker.terminate();
	}
}
