import type { LessonDoc } from "@/lib/chapter";
import { debuggingDoc } from "./tools-debugging";
import { editionsDoc, envDoc, layoutDoc, settingsDoc } from "./tools-settings";
import { taggedLiteralsDoc } from "./tools-literals";
import { embedDoc } from "./tools-embed";
import { shipDoc } from "./tools-ship";
import { boardsDoc } from "./tools-boards";
import { watchDoc as kavachWatchDoc } from "./tools-watch";
import { recordDoc } from "./tools-record";
import { limitsDoc } from "./limits";
import {
  auditDoc as kavachAuditDoc, callingCDoc, cCallbacksDoc, cDotsDoc, cLoadedDoc, cNumbersDoc, cRecordsDoc, cTextDoc,
} from "./other-languages";
import { libraryDoc } from "./other-languages-library";
import { cPrebuiltDoc, cSourcesDoc } from "./other-languages-packages";
import { cPointerCallsDoc, cRecordsBackDoc, cStateDoc, cUnionsDoc, cUtf16Doc, cVariablesDoc, systemApisDoc } from "./other-languages-system";
import { modulesDoc, packagesDoc, pubDoc, useDoc, workspacesDoc } from "./tools-project";
import { aiToolsDoc, contextDoc as aiContextDoc, mcpDoc, outlineDoc, queryDoc } from "./tools-ai";
import { doDoc, editPlaceDoc, placesDoc, shortDoc } from "./tools-ai-places";
import { smallFilesDoc } from "./tools-small-files";
import { buildDoc as kavachBuildDoc } from "./tools-build";
import { checkDoc, commandDoc, fixDoc, formatterDoc, newDoc, runDoc, testDoc } from "./tools-cli";
import { editorDoc } from "./tools-editor";
import { apiCheckDoc, architectureDoc, auditDoc, editDoc } from "./tools-cli-code";
import { aiWritesDoc } from "./tools-ai-writes";
import { stabilityDoc } from "./tools-stability";

// The Tools and Other Languages parts of the course; index.ts spreads them into `lessons`.
export const toolsLessons: Record<string, LessonDoc> = {
  "other-languages/calling-c": callingCDoc,
  "other-languages/calling-c/numbers": cNumbersDoc,
  "other-languages/calling-c/text": cTextDoc,
  "other-languages/calling-c/callbacks": cCallbacksDoc,
  "other-languages/calling-c/records": cRecordsDoc,
  "other-languages/calling-c/more-arguments": cDotsDoc,
  "other-languages/calling-c/libraries-loaded-while-running": cLoadedDoc,
  "other-languages/calling-c/c-files-in-a-package": cSourcesDoc,
  "other-languages/calling-c/prebuilt-libraries": cPrebuiltDoc,
  "other-languages/system-apis-from-c": systemApisDoc,
  "other-languages/system-apis-from-c/utf-16-text": cUtf16Doc,
  "other-languages/system-apis-from-c/calls-through-a-pointer": cPointerCallsDoc,
  "other-languages/system-apis-from-c/state-for-a-callback": cStateDoc,
  "other-languages/system-apis-from-c/c-variables": cVariablesDoc,
  "other-languages/system-apis-from-c/c-unions": cUnionsDoc,
  "other-languages/system-apis-from-c/records-given-to-callbacks": cRecordsBackDoc,
  "other-languages/a-library-for-any-language": libraryDoc,
  "other-languages/kavach-audit": kavachAuditDoc,
  "tools/modules": modulesDoc,
  "tools/modules/use": useDoc,
  "tools/modules/pub": pubDoc,
  "tools/packages": packagesDoc,
  "tools/workspaces": workspacesDoc,
  "tools/tagged-literals": taggedLiteralsDoc,
  "tools/embedded-files": embedDoc,
  "tools/the-kavach-command": commandDoc,
  "tools/the-kavach-command/new": newDoc,
  "tools/the-kavach-command/run": runDoc,
  "tools/the-kavach-command/watch-and-hot": kavachWatchDoc,
  "tools/the-kavach-command/record-and-replay": recordDoc,
  "tools/the-kavach-command/build": kavachBuildDoc,
  "tools/the-kavach-command/test": testDoc,
  "tools/the-kavach-command/check": checkDoc,
  "tools/the-kavach-command/fix": fixDoc,
  "tools/the-kavach-command/audit": auditDoc,
  "tools/the-kavach-command/edit-and-rename": editDoc,
  "tools/the-kavach-command/api-check": apiCheckDoc,
  "tools/shipping-an-app": shipDoc,
  "tools/boards": boardsDoc,
  "tools/formatter": formatterDoc,
  "tools/editor-setup": editorDoc,
  "tools/debugging": debuggingDoc,
  "tools/small-files": smallFilesDoc,
  "tools/architecture-rules": architectureDoc,
  "tools/stable-and-experimental": stabilityDoc,
  "tools/tools-for-ai": aiToolsDoc,
  "tools/tools-for-ai/outline": outlineDoc,
  "tools/tools-for-ai/query": queryDoc,
  "tools/tools-for-ai/context": aiContextDoc,
  "tools/tools-for-ai/places": placesDoc,
  "tools/tools-for-ai/change-by-place": editPlaceDoc,
  "tools/tools-for-ai/short-answers": shortDoc,
  "tools/tools-for-ai/several-commands": doDoc,
  "tools/tools-for-ai/mcp": mcpDoc,
  "tools/how-well-ai-writes-kavach": aiWritesDoc,
  "tools/project-layout": layoutDoc,
  "tools/settings": settingsDoc,
  "tools/environment-variables": envDoc,
  "tools/editions": editionsDoc,
  "tools/limits-and-sizes": limitsDoc,
};
