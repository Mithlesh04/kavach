// The Standard Library's pages, by course key: spread into the lessons of
// index.ts, which would pass the 500-line limit with them. lib/sample-pages.ts
// reads this file too.

import type { LessonDoc } from "@/lib/chapter";
import { base64Doc, cryptoDoc } from "./stdlib-crypto";
import { compressDoc } from "./stdlib-compress";
import { windowDoc } from "./stdlib-window";
import { windowAppsDoc, coveredDoc } from "./stdlib-window-apps";
import { pixelsDoc } from "./stdlib-window-pixels";
import { preferencesDoc } from "./stdlib-window-prefs";
import { windowStateDoc } from "./stdlib-window-state";
import { dragOutDoc } from "./stdlib-window-drag-out";
import { accessibilityDoc } from "./stdlib-window-access";
import { menusDoc } from "./stdlib-window-menus";
import { processDoc } from "./stdlib-process";
import { systemDoc } from "./stdlib-system";
import { gamepadDoc } from "./stdlib-input";
import { soundDoc } from "./stdlib-audio";
import { soundDevicesDoc, soundTimeDoc } from "./stdlib-audio-mixer";
import { opusDoc } from "./stdlib-audio-opus";
import { vecDoc } from "./stdlib-vec";
import { imageDoc } from "./stdlib-image";
import { imageFloatsDoc, imageFramesDoc, imagePhotosDoc, imageSixteenDoc } from "./stdlib-image-frames";
import { appDoc } from "./stdlib-app";
import { fontDoc } from "./stdlib-font";
import { fontInstalledDoc, fontSystemDoc } from "./stdlib-font-installed";
import { reflectDoc } from "./stdlib-reflect";
import { tensorDoc } from "./stdlib-tensor";
import { tensorQuantDoc } from "./stdlib-tensor-quant";
import { timePeriodsDoc } from "./stdlib-time-periods";
import { uuidDoc } from "./stdlib-uuid";
import { memoDoc } from "./stdlib-memo";
import { videoDoc } from "./stdlib-video";
import { tensorIndexDoc, tensorMakeDoc } from "./stdlib-tensor-make";
import { tensorMasksDoc, tensorMathDoc } from "./stdlib-tensor-math";
import { tensorShapesDoc } from "./stdlib-tensor-shapes";
import { tensorReduceDoc, tensorSoftmaxDoc, tensorSortDoc } from "./stdlib-tensor-reduce";
import { randomKeysDoc } from "./stdlib-random-keys";
import { tensorFftDoc, tensorLinalgDoc } from "./stdlib-tensor-linalg";
import { tableCsvDoc, tableDoc } from "./stdlib-table";
import { loggingDoc } from "./stdlib-log";
import { gpuScreenDoc } from "./stdlib-gpu";
import { presentModesDoc } from "./stdlib-gpu-present";
import { softwareGpuDoc } from "./stdlib-gpu-software";
import { gpuUiDoc } from "./stdlib-gpu-ui";
import { gpuLimitsDoc } from "./stdlib-gpu-limits";
import { gpuLostDoc } from "./stdlib-gpu-lost";
import { textCollectionsDoc } from "./stdlib-text";
import { jsonBuildingDoc, jsonDoc, jsonNestedDoc, jsonReadingDoc, jsonValuesDoc } from "./stdlib-json";
import { jsonDecodingDoc } from "./stdlib-json-decode";
import { jsonNamesDoc } from "./stdlib-json-names";
import { bytesDoc } from "./stdlib-bytes";
import {
  argumentsDoc, cliDoc, commandsDoc, fileInfoDoc, filesDoc, foldersDoc, readingDoc, watchDoc, writingDoc,
} from "./stdlib-files";
import { clipboardDoc, colorsDoc, devicesDoc, promptsDoc, randomDoc, regexDoc, termDoc } from "./stdlib-tools";
import { timeDoc } from "./stdlib-time";
import { timePatternsDoc } from "./stdlib-time-patterns";
import { agentsStdDoc } from "./stdlib-agents";

export const stdlibLessons: Record<string, LessonDoc> = {
  "standard-library/files": filesDoc,
  "standard-library/files/reading": readingDoc,
  "standard-library/files/writing": writingDoc,
  "standard-library/files/folders": foldersDoc,
  "standard-library/files/details-and-permissions": fileInfoDoc,
  "standard-library/files/watching-for-changes": watchDoc,
  "standard-library/command-line-programs": cliDoc,
  "standard-library/command-line-programs/arguments": argumentsDoc,
  "standard-library/command-line-programs/commands": commandsDoc,
  "standard-library/the-terminal": termDoc,
  "standard-library/the-terminal/colors-and-styles": colorsDoc,
  "standard-library/the-terminal/prompts": promptsDoc,
  "standard-library/time": timeDoc,
  "standard-library/time/patterns": timePatternsDoc,
  "standard-library/time/periods": timePeriodsDoc,
  "standard-library/uuids": uuidDoc,
  "standard-library/memos": memoDoc,
  "standard-library/video": videoDoc,
  "standard-library/random-numbers": randomDoc,
  "standard-library/random-numbers/keys": randomKeysDoc,
  "standard-library/regex": regexDoc,
  "standard-library/text-and-collections": textCollectionsDoc,
  "standard-library/logging": loggingDoc,
  "standard-library/agents": agentsStdDoc,
  "standard-library/clipboard": clipboardDoc,
  "standard-library/devices": devicesDoc,
  "standard-library/cryptography": cryptoDoc,
  "standard-library/base64": base64Doc,
  "standard-library/compression": compressDoc,
  "standard-library/windows": windowDoc,
  "standard-library/windows/windows-for-applications": windowAppsDoc,
  "standard-library/windows/desktop-preferences": preferencesDoc,
  "standard-library/windows/pixels-without-a-gpu": pixelsDoc,
  "standard-library/windows/window-state": windowStateDoc,
  "standard-library/windows/dragging-out-and-gestures": dragOutDoc,
  "standard-library/windows/accessibility": accessibilityDoc,
  "standard-library/windows/menus": menusDoc,
  "standard-library/windows/covered-windows": coveredDoc,
  "standard-library/running-programs": processDoc,
  "standard-library/gpu-screens": gpuScreenDoc,
  "standard-library/gpu-screens/drawing-for-user-interfaces": gpuUiDoc,
  "standard-library/gpu-screens/present-modes": presentModesDoc,
  "standard-library/gpu-screens/drawing-without-a-usable-gpu": softwareGpuDoc,
  "standard-library/gpu-screens/what-the-gpu-can-do": gpuLimitsDoc,
  "standard-library/gpu-screens/a-lost-gpu": gpuLostDoc,
  "standard-library/the-machine": systemDoc,
  "standard-library/gamepads": gamepadDoc,
  "standard-library/sound": soundDoc,
  "standard-library/sound/sound-at-an-exact-time": soundTimeDoc,
  "standard-library/sound/sound-devices-and-channels": soundDevicesDoc,
  "standard-library/sound/opus-for-voice-chat": opusDoc,
  "standard-library/vectors": vecDoc,
  "standard-library/images": imageDoc,
  "standard-library/images/animated-images": imageFramesDoc,
  "standard-library/images/photos": imagePhotosDoc,
  "standard-library/images/pictures-of-floats": imageFloatsDoc,
  "standard-library/images/pictures-of-16-bit-parts": imageSixteenDoc,
  "standard-library/desktop-apps": appDoc,
  "standard-library/fonts": fontDoc,
  "standard-library/fonts/installed-fonts": fontInstalledDoc,
  "standard-library/fonts/system-fonts": fontSystemDoc,
  "standard-library/reflection": reflectDoc,
  "standard-library/tensors": tensorDoc,
  "standard-library/tensors/making-tensors": tensorMakeDoc,
  "standard-library/tensors/shapes-in-types": tensorShapesDoc,
  "standard-library/tensors/indexing": tensorIndexDoc,
  "standard-library/tensors/arithmetic-and-broadcasting": tensorMathDoc,
  "standard-library/tensors/masks": tensorMasksDoc,
  "standard-library/tensors/reductions": tensorReduceDoc,
  "standard-library/tensors/softmax-and-sampling": tensorSoftmaxDoc,
  "standard-library/tensors/sorting-and-joining": tensorSortDoc,
  "standard-library/tensors/linear-algebra": tensorLinalgDoc,
  "standard-library/tensors/the-fft": tensorFftDoc,
  "standard-library/tensors/quantized-tensors": tensorQuantDoc,
  "standard-library/tables": tableDoc,
  "standard-library/tables/csv": tableCsvDoc,
  "standard-library/json": jsonDoc,
  "standard-library/json/json-values": jsonValuesDoc,
  "standard-library/json/nested-data": jsonNestedDoc,
  "standard-library/json/reading": jsonReadingDoc,
  "standard-library/json/building": jsonBuildingDoc,
  "standard-library/json/decoding-into-a-type": jsonDecodingDoc,
  "standard-library/json/json-names": jsonNamesDoc,
  "standard-library/bytes": bytesDoc,
};
