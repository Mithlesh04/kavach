import { SCENARIOS } from "../memory-scenarios";
import { callScene } from "./scene-call";
import { chainScene } from "./scene-chain";
import { channelScene } from "./scene-channel";
import { compilerScene } from "./scene-compiler";
import { dictLookupScene } from "./scene-dict-lookup";
import { factorialScene } from "./scene-factorial";
import { fileIoScene } from "./scene-file-io";
import { gpuDrawScene } from "./scene-gpu-draw";
import { gpuMapScene } from "./scene-gpu-map";
import { listBufferScene } from "./scene-list-buffer";
import { printScene } from "./scene-print";
import { httpsScene } from "./scene-https";
import { sortingScene } from "./scene-sorting";
import { spawnScene } from "./scene-spawn";
import { spawnKindsScene } from "./scene-spawn-kinds";
import { tickerScene } from "./scene-ticker";
import { turnsScene } from "./scene-turns";
import type { Scene, SceneInfo } from "./types";

// Every explainer scene on the site, by id: the ones the kit draws
// (KIT_SCENES), and the memory step-throughs, which keep their own
// picture (components/memory-blocks.tsx) and data (memory-scenarios.ts).
// A page shows a scene with <Explainer id="…" /> or <MemorySteps name="…" />;
// scene-pages.ts finds them there, for /explainers.txt and the page's data.

/** The scenes the kit draws, by id. */
export const KIT_SCENES: Record<string, Scene> = {
  [factorialScene.id]: factorialScene,
  [listBufferScene.id]: listBufferScene,
  [dictLookupScene.id]: dictLookupScene,
  [sortingScene.id]: sortingScene,
  [chainScene.id]: chainScene,
  [fileIoScene.id]: fileIoScene,
  [gpuMapScene.id]: gpuMapScene,
  [gpuDrawScene.id]: gpuDrawScene,
  [spawnScene.id]: spawnScene,
  [turnsScene.id]: turnsScene,
  [tickerScene.id]: tickerScene,
  [channelScene.id]: channelScene,
  [spawnKindsScene.id]: spawnKindsScene,
  [callScene.id]: callScene,
  [compilerScene.id]: compilerScene,
  [printScene.id]: printScene,
  [httpsScene.id]: httpsScene,
};

/** Each memory step-through's title and summary, by scenario name. */
const MEMORY: Record<string, { title: string; summary: string }> = {
  share: { title: "Does b = a take new memory?", summary: "Two names hold one list, and nothing is copied. A count says how many hold it. The compiler knows each name's last use, and lets go there." },
  move: { title: "A move: the last use hands the object over", summary: "The compiler sees that the old name isn't used again, so it hands the list over. Nothing is copied, and the count stays the same." },
  numbers: { title: "Numbers are copied, 8 bytes at a time", summary: "A number is small, so it is copied rather than shared. Changing one leaves the other as it was." },
  copy: { title: "A list changed while shared is copied then", summary: "Two names hold one list. When one of them changes it, the list is copied first, and then there are two." },
  text: { title: "Text is shared and copied as a list is", summary: "Text works as a list does: it is shared, and copied only when one name changes it." },
  loop: { title: "A list with one holder changes in place", summary: "Only one name holds the list, so push changes it in place, and nothing is copied." },
  dict: { title: "A dict keeps its entries in order, and an index past 8", summary: "A dict keeps its entries in order. A small one needs no index; a bigger one gets an index, so a key is found quickly." },
  "dict-copy": { title: "A dict changed while shared is copied then", summary: "Two names hold one dict. When one of them changes it, the dict is copied first." },
  set: { title: "A set is a dict with keys only", summary: "A set is a dict that has only keys. Adding a key it already has changes nothing." },
  fused: { title: "A fused chain reads the list as it was", summary: "map and filter run as one loop, with no list in between. Changing the list afterwards doesn't change the answer." },
  record: { title: "A record that never becomes an object", summary: "This record holds numbers and is used only here, so it never becomes an object in memory: each field has a place of its own. Copying it copies the fields." },
  freeze: { title: "Freezing costs nothing", summary: "Freezing a list copies nothing: it is the same list, and from then on the compiler refuses any change to it." },
  shared: { title: "Shared: two names, one changing value", summary: "Shared is one box that two names hold. A change made through one name is seen through both." },
};

/** The scene id of memory scenario `name`. */
export const memoryId = (name: string) => `memory-${name}`;

function memoryInfo(name: string): SceneInfo {
  const meta = MEMORY[name];
  if (!meta) throw new Error(`memory scenario ${name}: give it a title and a summary in components/explain/scenes.ts`);
  return { id: memoryId(name), ...meta, sample: `memory/step-${name}`, code: "main", steps: SCENARIOS[name] };
}

/** Every scene, by id, with what the text versions need. */
export const SCENES: Record<string, SceneInfo> = Object.fromEntries([
  ...Object.keys(SCENARIOS).map((name) => [memoryId(name), memoryInfo(name)] as const),
  ...Object.values(KIT_SCENES).map((s) => [s.id, { ...s, steps: s.frames }] as const),
]);

/** A scene's info, or a build error naming the file to fix. */
export function sceneInfo(id: string): SceneInfo {
  const info = SCENES[id];
  if (!info) throw new Error(`no explainer scene "${id}" (components/explain/scenes.ts)`);
  return info;
}
