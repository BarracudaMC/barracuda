// Barracuda status dashboard: polls the engine `/status` endpoint and renders
// a live overview. No framework, no runtime dependencies.

interface PlayerEntry {
  name: string;
  ping: number;
}

interface StatusResponse {
  online: number;
  max: number;
  tps: number;
  ram_mb: number;
  uptime_s: number;
  players: PlayerEntry[];
}

const REFRESH_MS = 2000;

function el<T extends HTMLElement>(id: string): T | null {
  return document.getElementById(id) as T | null;
}

function setText(id: string, value: string): void {
  const node = el<HTMLElement>(id);
  if (node) {
    node.textContent = value;
  }
}

function setConnection(ok: boolean): void {
  const node = el<HTMLElement>("conn");
  if (!node) {
    return;
  }
  node.textContent = ok ? "live" : "disconnected";
  node.className = ok ? "pill pill-good" : "pill pill-bad";
}

function formatUptime(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = Math.floor(seconds % 60);
  return `${h}h ${m}m ${s}s`;
}

function renderRoster(players: PlayerEntry[]): void {
  const list = el<HTMLUListElement>("roster");
  if (!list) {
    return;
  }
  list.replaceChildren();
  if (players.length === 0) {
    const empty = document.createElement("li");
    empty.className = "empty";
    empty.textContent = "No players online.";
    list.append(empty);
    return;
  }
  for (const player of players) {
    const item = document.createElement("li");
    item.className = "player";
    const name = document.createElement("span");
    name.textContent = player.name;
    const ping = document.createElement("span");
    ping.className = "ping";
    ping.textContent = `${player.ping} ms`;
    item.append(name, ping);
    list.append(item);
  }
}

function render(status: StatusResponse): void {
  setText("players", `${status.online} / ${status.max}`);
  setText("tps", status.tps.toFixed(1));
  setText("ram", `${status.ram_mb.toFixed(0)} MB`);
  setText("uptime", formatUptime(status.uptime_s));
  renderRoster(status.players);
}

async function poll(): Promise<void> {
  try {
    const response = await fetch("./status.json", { cache: "no-store" });
    if (!response.ok) {
      throw new Error(`status ${response.status}`);
    }
    const status = (await response.json()) as StatusResponse;
    render(status);
    setConnection(true);
  } catch {
    setConnection(false);
  }
}

function main(): void {
  setConnection(false);
  void poll();
  window.setInterval(() => void poll(), REFRESH_MS);
}

main();
