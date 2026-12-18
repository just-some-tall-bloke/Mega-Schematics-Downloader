export type FileItem = { id: string; name: string; size: number };
export type Job = FileItem & {
  status:
    | "Queued"
    | "Downloading"
    | "Retrying"
    | "Cancelling"
    | "Cancelled"
    | "Failed"
    | "Saved";
  bytes: number;
  attempt: number;
  error: string;
};
export function pending(job: Job) {
  return ["Queued", "Downloading", "Retrying", "Cancelling"].includes(
    job.status,
  );
}
type Transfer = (
  id: string,
  signal: AbortSignal,
  progress: (bytes: number) => void,
) => Promise<void>;

function delay(ms: number, signal: AbortSignal) {
  return new Promise<void>((resolve) => {
    const timer = setTimeout(resolve, ms);
    signal.addEventListener(
      "abort",
      () => {
        clearTimeout(timer);
        resolve();
      },
      { once: true },
    );
  });
}

export class DownloadQueue {
  private jobs: Job[] = [];
  private active?: AbortController;
  private transfer: Transfer;
  private notify: (jobs: Job[]) => void;
  private saved: (id: string) => void;
  constructor(
    transfer: Transfer,
    notify: (jobs: Job[]) => void,
    saved: (id: string) => void,
  ) {
    this.transfer = transfer;
    this.notify = notify;
    this.saved = saved;
  }
  private publish() {
    this.notify(this.jobs.map((job) => ({ ...job })));
  }
  add({ id, name, size }: FileItem) {
    if (this.jobs.some((j) => j.id === id && pending(j))) return;
    this.jobs = this.jobs.filter((j) => j.id !== id);
    this.jobs.push({
      id,
      name,
      size,
      status: "Queued",
      bytes: 0,
      attempt: 0,
      error: "",
    });
    this.publish();
    void this.run();
  }
  clear() {
    this.jobs = this.jobs.filter(pending);
    this.publish();
  }
  cancel(id: string) {
    const job = this.jobs.find((j) => j.id === id);
    if (!job || !pending(job)) return;
    if (job.status === "Queued") job.status = "Cancelled";
    else {
      job.status = "Cancelling";
      this.active?.abort();
    }
    this.publish();
  }
  private async run() {
    if (this.active) return;
    const job = this.jobs.find((j) => j.status === "Queued");
    if (!job) return;
    this.active = new AbortController();
    const signal = this.active.signal;
    for (let attempt = 1; attempt <= 3; attempt++) {
      job.attempt = attempt;
      job.bytes = 0;
      job.error = "";
      job.status = "Downloading";
      this.publish();
      try {
        await this.transfer(job.id, signal, (bytes) => {
          if (job.status === "Downloading" && job.attempt === attempt) {
            job.bytes = bytes;
            this.publish();
          }
        });
        // A late cancellation can race with a successful atomic file commit.
        job.status = "Saved";
        job.bytes = job.size;
        this.saved(job.id);
        break;
      } catch (e) {
        const failure = e as { message?: string; retryable?: boolean };
        if (!signal.aborted && failure?.retryable && attempt < 3) {
          job.status = "Retrying";
          this.publish();
          await delay(attempt * 1000, signal);
          if (!signal.aborted) continue;
        }
        job.status = signal.aborted ? "Cancelled" : "Failed";
        if (!signal.aborted) job.error = failure?.message || String(e);
        break;
      }
    }
    this.active = undefined;
    this.publish();
    void this.run();
  }
}
