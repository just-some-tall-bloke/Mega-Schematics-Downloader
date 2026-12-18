<script lang="ts">
  import { onMount } from "svelte";
  import { Channel, invoke } from "@tauri-apps/api/core";
  import { DownloadQueue, pending, type Job } from "./queue";
  import {
    Folder,
    FolderOpen,
    FileText,
    ArrowLeft,
    ChevronRight,
    RefreshCw,
    Search,
    Download,
    CloudUpload,
    House,
    FolderInput,
    ExternalLink,
    LoaderCircle,
    ListTodo,
    ChevronDown,
  } from "@lucide/svelte";
  import "./style.css";

  type Entry = {
    id: string;
    parent: string | null;
    name: string;
    folder: boolean;
    size: number;
    saved: boolean;
  };
  type Listing = { base: string; entries: Entry[]; fallback: boolean };
  let jobs: Job[] = [];
  let expanded = false;
  $: outstanding = jobs.filter(pending);
  $: inQueue = new Set(outstanding.map((j) => j.id));
  $: active = outstanding[0];
  let entries: Entry[] = [];
  let base = "",
    current = "",
    query = "",
    busy = "",
    error = "",
    message = "";
  let limit = 100;
  const sort = new Intl.Collator(undefined, {
    numeric: true,
    sensitivity: "base",
  });
  $: byId = new Map(entries.map((e) => [e.id, e]));
  $: root = entries.find((e) => !e.parent);
  $: crumbs = trail(current, byId);
  $: term = query.trim().toLowerCase();
  $: rows = entries.filter((e) =>
    term
      ? !e.folder && e.name.toLowerCase().includes(term)
      : e.parent === current,
  );
  $: folders = rows.filter((e) => e.folder).length;

  function trail(id: string, index: Map<string, Entry>) {
    const parts: Entry[] = [];
    let item = index.get(id);
    while (item?.parent && parts.length < 128) {
      parts.unshift(item);
      item = index.get(item.parent);
    }
    return parts;
  }
  function go(id: string) {
    current = id;
    query = "";
    limit = 100;
    document.querySelector("main")?.scrollTo(0, 0);
  }
  async function load(change = false) {
    if (busy || outstanding.length) return;
    busy = change ? "Choosing folder…" : "Reading MEGA library…";
    error = message = "";
    try {
      const data = await invoke<Listing | null>(
        change ? "destination" : "refresh",
      );
      if (!data) return;
      if (change || data.base !== base) queue.clear();
      if (data.fallback)
        error =
          "Your saved folder is unavailable. Using Downloads until you choose another folder or restart.";
      base = data.base;
      entries = data.entries.sort(
        (a, b) =>
          Number(b.folder) - Number(a.folder) || sort.compare(a.name, b.name),
      );
      if (!change) go(entries.find((e) => !e.parent)!.id);
    } catch (e) {
      error = String(e);
    } finally {
      busy = "";
    }
  }
  async function action(command: string, args: Record<string, string> = {}) {
    error = "";
    try {
      await invoke(command, args);
    } catch (e) {
      error = String(e);
    }
  }
  const queue = new DownloadQueue(
    async (id, signal, report) => {
      const request = crypto.randomUUID();
      const progress = new Channel<number>();
      const cancel = () => {
        void action("cancel", { request });
      };
      let ready = false;
      progress.onmessage = (bytes) => {
        if (!ready) {
          ready = true;
          if (signal.aborted) cancel();
          else signal.addEventListener("abort", cancel, { once: true });
        }
        report(bytes);
      };
      try {
        await invoke("download", { id, request, progress });
      } finally {
        signal.removeEventListener("abort", cancel);
      }
    },
    (next) => (jobs = next),
    (id) => {
      entries = entries.map((e) => (e.id === id ? { ...e, saved: true } : e));
      message = "Saved " + byId.get(id)?.name;
    },
  );
  function percent(job: Job) {
    return job.status === "Saved"
      ? 100
      : Math.min(99, Math.floor((job.bytes * 100) / Math.max(1, job.size)));
  }
  function size(bytes: number) {
    if (bytes < 1024) return bytes + " B";
    if (bytes < 1048576) return (bytes / 1024).toFixed(1) + " KB";
    return (bytes / 1048576).toFixed(1) + " MB";
  }
  onMount(() => {
    void load();
  });
</script>

<header>
  <div class="brand"><img src="/schematics.svg" width="28" height="28" alt="" /> Schematics</div>
  <label>
    <Search size={18} /><input
      type="search"
      placeholder="Search all files by model or board number"
      aria-label="Search all files"
      bind:value={query}
      on:input={() => {
        limit = 100;
        document.querySelector("main")?.scrollTo(0, 0);
      }}
    />
  </label>
  <button disabled={!!busy || !!active} on:click={() => load()}>
    <RefreshCw size={16} />Refresh
  </button>
</header>
<section>
  <aside>
    <small>COLLECTION</small>
    <button class="active" on:click={() => go(root?.id ?? "")}>
      <House />Library
    </button>
    <button disabled={!root} on:click={() => action("reveal")}>
      <FolderOpen />Open folder
    </button>
    <button
      class:active={expanded}
      aria-expanded={expanded}
      on:click={() => (expanded = !expanded)}
    >
      <ListTodo />Downloads {outstanding.length || ""}
    </button>
    <button on:click={() => action("link", { page: "upload" })}>
      <CloudUpload />Submit files
    </button>
    <div class="push"></div>
    <small>SAVE LOCATION</small>
    <p title={base}>{base || "Downloads"}</p>
    <button disabled={!!busy || !root || !!active} on:click={() => load(true)}>
      <FolderInput />Change folder
    </button>
    <hr />
    {#each [["github", "GitHub"], ["issues", "Report file"], ["updates", "Releases"]] as link}
      <button class="link" on:click={() => action("link", { page: link[0] })}>
        {link[1]}<ExternalLink size={14} />
      </button>
    {/each}
  </aside>
  <article>
    <nav>
      <button
        aria-label="Back"
        disabled={!term && !crumbs.length}
        on:click={() =>
          go(term ? current : (byId.get(current)?.parent ?? current))}
      >
        <ArrowLeft size={18} />
      </button>
      <button on:click={() => go(root?.id ?? "")}>Library</button>
      {#each crumbs as part}
        <ChevronRight size={14} /><button on:click={() => go(part.id)}>
          {part.name}
        </button>
      {/each}
    </nav>
    <h1>
      {term ? "Search results" : (crumbs.at(-1)?.name ?? "All schematics")}
    </h1>
    <div class="count">
      {folders} folders · {(rows.length - folders).toLocaleString()} files {term
        ? "across the library"
        : ""}
    </div>
    {#if error}<div role="alert">{error}</div>{/if}
    <main>
      <div class="row heading">
        <small>NAME</small><small>SIZE</small><small>ACTION</small>
      </div>
      {#each rows.slice(0, limit) as item (item.id)}
        <div class="row">
          {#if item.folder}
            <button class="name" on:click={() => go(item.id)}>
              <Folder class="folder" />{item.name}
            </button>
            <span>—</span><button
              aria-label={"Browse " + item.name}
              on:click={() => go(item.id)}
            >
              <ChevronRight size={17} />
            </button>
          {:else}
            <div class="name">
              <FileText size={19} />
              <div>
                {item.name}
                {#if term}<button
                    class="path"
                    on:click={() => go(item.parent!)}
                  >
                    {trail(item.parent!, byId)
                      .map((e) => e.name)
                      .join(" / ") || "Library"}
                  </button>{/if}
              </div>
            </div>
            <span>{size(item.size)}</span>
            {#if item.saved}
              <button on:click={() => action("reveal", { id: item.id })}>
                <FolderOpen size={16} />Show
              </button>
            {:else if inQueue.has(item.id)}
              <button on:click={() => (expanded = true)}>
                {active?.id === item.id ? percent(active) + "%" : "Queued"}
              </button>
            {:else}
              <button
                class="save"
                disabled={!!busy}
                on:click={() => {
                  queue.add(item);
                  expanded = true;
                }}
              >
                <Download size={15} />Download
              </button>
            {/if}
          {/if}
        </div>
      {:else}
        <div class="empty">
          {busy ||
            (!root
              ? "Refresh to load the collection"
              : term
                ? "No matching files"
                : "This folder is empty")}
        </div>
      {/each}
      {#if rows.length > limit}<button on:click={() => (limit += 100)}>
          Show more
        </button>{/if}
    </main>
    {#if expanded}
      <div class="manager">
        <div class="manager-head">
          <strong>Downloads</strong><span>{outstanding.length} pending</span>
          <div class="push"></div>
          <button
            disabled={jobs.length === outstanding.length}
            on:click={() => queue.clear()}
          >
            Clear finished
          </button>
          <button
            aria-label="Collapse downloads"
            on:click={() => (expanded = false)}
          >
            <ChevronDown size={18} />
          </button>
        </div>
        <div class="tasks">
          {#each [...outstanding, ...jobs
              .filter((j) => !pending(j))
              .reverse()] as job (job.id)}
            <div class="task">
              <div>
                <div class="filename" title={job.name}>{job.name}</div>
                <progress aria-label={job.name} value={percent(job)} max="100"
                ></progress>
                <span>
                  {job.status} · {percent(job)}% · {size(job.bytes)} / {size(
                    job.size,
                  )}
                  {job.attempt > 1 ? " · Attempt " + job.attempt + " of 3" : ""}
                </span>
                {#if job.error}<div class="failure">{job.error}</div>{/if}
              </div>
              {#if pending(job)}
                <button
                  disabled={job.status === "Cancelling"}
                  on:click={() => queue.cancel(job.id)}
                >
                  Cancel
                </button>
              {:else if job.status === "Saved"}
                <button on:click={() => action("reveal", { id: job.id })}>
                  Show
                </button>
              {:else}
                <button
                  class="save"
                  disabled={!!busy}
                  on:click={() => queue.add(job)}
                >
                  Retry
                </button>
              {/if}
            </div>
          {:else}
            <p>Select Download beside a file to add it here.</p>
          {/each}
        </div>
      </div>
    {/if}
  </article>
</section>
<footer role="status">
  {#if busy || active}<LoaderCircle class="spin" size={16} />{/if}{busy ||
    (active && active.status + " " + percent(active) + "% · " + active.name) ||
    (jobs.some((j) => j.status === "Failed") &&
      "Download failed. Open Downloads to retry.") ||
    message ||
    (root ? "MEGA connected" : "Offline")}
  <div class="push"></div>
  {entries.length.toLocaleString()} entries
</footer>
