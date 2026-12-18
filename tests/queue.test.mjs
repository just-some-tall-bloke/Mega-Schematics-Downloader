import test from "node:test";
import assert from "node:assert/strict";
import { DownloadQueue, pending } from "../src/queue.ts";

function fixture(transfer) {
  let jobs = [];
  const saved = [];
  const queue = new DownloadQueue(
    transfer,
    (next) => (jobs = next),
    (id) => saved.push(id),
  );
  return {
    queue,
    saved,
    add: (id) => queue.add({ id, name: id, size: 100 }),
    jobs: () => jobs,
  };
}

test("FIFO, progress, duplicate suppression and queued cancellation", async () => {
  const order = [];
  let finish;
  const f = fixture(async (id, signal, progress) => {
    order.push(id);
    progress(42);
    if (id === "a") await new Promise((resolve) => (finish = resolve));
  });
  for (const id of ["a", "b", "a", "c"]) f.add(id);
  assert.deepEqual(order, ["a"]);
  assert.equal(f.jobs()[0].bytes, 42);
  f.queue.cancel("b");
  f.queue.clear();
  assert.deepEqual(
    f.jobs().map((j) => j.id),
    ["a", "c"],
  );
  finish();
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepEqual(f.saved, ["a", "c"]);
  assert.ok(!f.jobs().some(pending));
});

test("abort a running download and retry manually", async () => {
  let first = true;
  const f = fixture(async (id, signal) => {
    if (first) {
      first = false;
      await new Promise((_, reject) =>
        signal.addEventListener("abort", () => reject(Error("Cancelled"))),
      );
    }
  });
  f.add("a");
  f.add("b");
  f.queue.cancel("a");
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(f.jobs()[0].status, "Cancelled");
  f.queue.add(f.jobs()[0]);
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepEqual(f.saved, ["b", "a"]);
});

test("transient errors stop at three attempts, permanent errors fail immediately", async () => {
  const order = [];
  const f = fixture(async (id) => {
    order.push(id);
    throw { message: "error", retryable: id === "network" };
  });
  f.add("network");
  f.add("disk");
  await new Promise((resolve) => setTimeout(resolve, 3150));
  assert.deepEqual(order, ["network", "network", "network", "disk"]);
  assert.ok(
    f.jobs().every((j) => j.status === "Failed" && j.error === "error"),
  );
});

test("cancel during retry delay", async () => {
  const f = fixture(async () => {
    throw { retryable: true };
  });
  f.add("a");
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(f.jobs()[0].status, "Retrying");
  f.queue.cancel("a");
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(f.jobs()[0].status, "Cancelled");
});
