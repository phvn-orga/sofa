import { invoke } from "@tauri-apps/api/core";

const tiles = [...document.querySelectorAll<HTMLButtonElement>("#tiles button")];
const columns = 3;
let current = 0;

function focus(index: number) {
  current = Math.max(0, Math.min(tiles.length - 1, index));
  tiles[current].focus();
}

// The remote sends arrows and Enter through MagicRemoteService.
window.addEventListener("keydown", (event) => {
  const moves: Record<string, number> = {
    ArrowLeft: -1,
    ArrowRight: 1,
    ArrowUp: -columns,
    ArrowDown: columns,
  };
  if (event.key in moves) {
    event.preventDefault();
    focus(current + moves[event.key]);
  }
});

for (const [index, tile] of tiles.entries()) {
  tile.addEventListener("click", async () => {
    current = index;
    try {
      await invoke("launch", { id: tile.dataset.id });
    } catch (error) {
      document.querySelector("#error")!.textContent = String(error);
    }
  });
}

// Back from an app, the focus lands where it was.
window.addEventListener("focus", () => focus(current));
focus(0);
