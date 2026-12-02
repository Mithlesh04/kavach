// The one-idea pages (decision 0047), by course key. A key in
// lib/course.ts without an entry here or in content/chapters stays off
// the site until it is written.

import type { LessonDoc } from "@/lib/chapter";
import { blockGivenDoc, breakDoc, whileDoc, whileEndlessDoc, whilePlainDoc } from "./basics-while";
import { forDoc, forIndexDoc, forListDoc, forMapDoc, forRangeDoc, forTimesDoc } from "./basics-for";
import { commentsDoc, debugDoc, outputDoc, printDoc, valuesPrintDoc } from "./basics-output";
import { blocksDoc, keywordsDoc, mainFunctionDoc, namesDoc, sourceFilesDoc, syntaxDoc } from "./basics-syntax";
import { changeDoc, constDoc, destructuringDoc, letDoc, moduleConstDoc, tupleAssignDoc, variablesDoc } from "./basics-variables";
import { firstProgramDoc, homeDoc, smartDoc } from "./start";
import { editionsDoc, envDoc, layoutDoc, settingsDoc } from "./tools-settings";
import { taggedLiteralsDoc } from "./tools-literals";
import { embedDoc } from "./tools-embed";
import { shipDoc } from "./tools-ship";
import { watchDoc as kavachWatchDoc } from "./tools-watch";
import { limitsDoc } from "./limits";
import { chainsDoc, classesDoc, extendDoc } from "./types-oop";
import { ownOperatorsDoc } from "./types-operators";
import { agentModelDoc } from "./agents-model";
import { agentSettingsDoc } from "./agents-settings";
import { deprecateDoc } from "./functions-deprecate";
import { mistakesDoc } from "./start-mistakes";
import { classicDoc } from "./start-classic";
import { messagesRefDoc } from "./reference-messages";
import { commandsRefDoc, keywordsRefDoc, literalsRefDoc, methodsRefDoc, operatorsRefDoc } from "./reference";
import { stdModuleDocs, stdlibRefDoc } from "./reference-std";
import { testedDocs } from "./reference-tested";
import { stdlibLessons } from "./index-stdlib";
import { guideLessons } from "./index-guides";
import { pathsDoc } from "./start-paths";
import { conceptLessons } from "./index-concepts";
import { typesRefDoc } from "./reference-types";
import { bridgeDoc, cppDoc, goDoc, javascriptDoc, pythonDoc, rustDoc } from "./start-bridges";
import { buildDoc, whoDoc } from "./start-who";
import { faqDoc } from "./start-faq";
import { whyDoc } from "./start-why";
import { arenasDoc, automaticDoc, fastDoc, unsafeDoc, valuesDoc } from "./memory";
import { sharedDoc } from "./memory-shared";
import { registersDoc } from "./memory-registers";
import { fromJsPythonDoc } from "./memory-from";
import { freedDoc } from "./memory-freed";
import { memoryStepsDoc } from "./memory-steps";
import { errorKindsDoc } from "./errors-kinds";
import { nanDoc } from "./errors-nan";
import { monitorDoc } from "./agents-monitor";
import { practiceDoc } from "./agents-practice";
import {
  auditDoc as kavachAuditDoc, callingCDoc, cCallbacksDoc, cDotsDoc, cLoadedDoc, cNumbersDoc, cRecordsDoc, cTextDoc, libraryDoc,
} from "./other-languages";
import { cPointerCallsDoc, cRecordsBackDoc, cStateDoc, cUnionsDoc, cUtf16Doc, cVariablesDoc, systemApisDoc } from "./other-languages-system";
import {
  coresDoc, howFastDoc, nativeDoc, packedDoc, radixDoc, sizesDoc,
} from "./speed";
import {
  aiToolsDoc, contextDoc as aiContextDoc, mcpDoc, modulesDoc, outlineDoc, packagesDoc, pubDoc, queryDoc, smallFilesDoc, useDoc, workspacesDoc,
} from "./tools-project";
import {
  buildDoc as kavachBuildDoc, checkDoc, commandDoc, fixDoc, formatterDoc, newDoc, runDoc, testDoc,
} from "./tools-cli";
import { editorDoc } from "./tools-editor";
import {
  channelsDoc, deadlockDoc, leakDoc, manyDoc, putTakeDoc, racesDoc, sendersDoc, taskFailsDoc, tasksDoc,
  timeoutsDoc as taskTimeoutsDoc,
} from "./concurrency";
import { howTasksRunDoc, turnsDoc } from "./concurrency-running";
import { httpCallDoc, httpDoc, httpJsonDoc, httpServeDoc, httpSessionDoc, httpSocketsDoc } from "./networks-http";
import { frozenDoc, frozenKeyDoc } from "./types-frozen";
import { distinctDoc } from "./types-distinct";
import { withDoc } from "./types-with";
import { matricesDoc } from "./types-matrices";
import { aiWritesDoc } from "./tools-ai-writes";
import {
  grpcClientStreamDoc, grpcDoc, grpcProtoDoc, grpcServerStreamDoc, grpcTwoWayDoc, socketsDoc, tcpDoc, timeoutsDoc,
  tlsDoc, udpDoc,
} from "./networks-net";
import { sortingDoc, sortKeyDoc, sortNumbersDoc, sortTextDoc, sortTwoKeysDoc } from "./collections-sort";
import { swapListDoc } from "./collections-swap";
import { gpuCanDoc, gpuDoc, gpuFnDoc, gpuMapDoc, gpuRecordsDoc, gpuSameDoc, gpuUsesDoc, gpuWhereDoc } from "./speed-gpu";
import { gpuSumsDoc } from "./gpu-streams";
import { gpuChooseDoc } from "./speed-gpu-choose";
import { gpuDrawDoc } from "./speed-gpu-draw";
import {
  capabilitiesDoc, declareCapDoc, defaultCapsDoc, fsNarrowDoc, implementCapDoc, ownCapsDoc, pureDoc, refusedCapDoc, usesDoc,
} from "./agents-capabilities";
import {
  agentsDoc, canDoc, checksOrderDoc, declareAgentDoc, limitDoc, onDoc, runningDoc,
} from "./agents-core";
import { approveDoc } from "./agents-approve";
import { durableDoc, stateDoc } from "./agents-durable";
import { aiFailsDoc, askDoc, modelDoc, typedAnswersDoc } from "./agents-ai";
import { providersDoc } from "./agents-providers";
import { costsDoc } from "./agents-costs";
import { countDoc } from "./agents-count";
import {
  auditDoc, dryRunDoc, enforceDoc, modesDoc, observeDoc, suggestDoc,
} from "./agents-trust";
import { revealDoc, secretFieldsDoc, secretParamsDoc, secretResultsDoc, secretsDoc } from "./agents-secrets";
import { useCasesDoc } from "./agents-uses";
import {
  catchDoc, contextDoc, errorCatchAllDoc, errorsDoc, matchErrorsDoc, panicsDoc, panicsWhatDoc, stopsDoc, tryDoc,
} from "./errors";
import {
  checkedDoc, contractsDoc, ensureDoc, exampleDoc, fakesDoc, fromTypesDoc, invariantDoc, ownValuesDoc, requireDoc, testBlocksDoc,
  testingDoc,
} from "./contracts";
import {
  anonDoc, declareRecordDoc, declareUnionDoc, defaultsRecordDoc, interfacesDoc, interfaceValuesDoc,
  matchUnionDoc, methodsDoc, recordsDoc, unionsDoc, writingTypesDoc,
} from "./types";
import { optionalReadDoc, optionalsDoc, optionalWhatDoc } from "./types-optionals";
import { genericsDoc } from "./types-generics";
import {
  addRemoveDoc, changeListDoc, changeMapDoc, checkSetDoc, listsDoc, makeListDoc, makeMapDoc, makeSetDoc, mapsDoc,
  pipelineDoc, readListDoc, readMapDoc, setsDoc, sortListDoc, tuplesDoc, walkMapDoc,
} from "./collections";
import { capacityDoc, ringDoc } from "./collections-limits";
import { slicingDoc } from "./collections-slicing";
import { groupingDoc } from "./collections-grouping";
import { nestedDoc } from "./collections-nested";
import {
  declaringDoc, defaultsDoc, dotDoc, fnValuesDoc, functionsDoc, lambdasDoc, namedArgsDoc, namedDoc, parametersDoc,
  recursionDoc, resultsDoc, returningDoc, signatureDoc, writingLambdaDoc,
} from "./functions";
import { inoutDoc } from "./functions-inout";
import { orderDoc } from "./functions-order";
import { errorsIntroDoc, installDoc, programDoc, terminalDoc } from "./start-first-steps";
import { askNumberDoc, askPasswordDoc, askTextDoc, inputDoc } from "./basics-input";
import { bigintDoc, boolDoc, charDoc, convertDoc, dataTypesDoc, decimalDoc, floatDoc, intDoc, sizedDoc } from "./basics-types";
import { bitsDoc, rangeDoc } from "./basics-types-bits";
import { interpolationDoc, joinDoc, lengthDoc, makeStringsDoc, searchDoc, splitDoc, stringsDoc, textViewsDoc, tidyDoc, toNumbersDoc } from "./basics-strings";
import {
  arithmeticDoc, assignmentDoc, booleansDoc, comparisonDoc, logicalDoc, operatorsDoc, precedenceDoc,
} from "./basics-operators";
import { exactDoc, mathDoc, mathFunctionsDoc, roundingDoc } from "./basics-math";
import { constantsDoc, logsDoc, wholeMathDoc } from "./basics-math-more";
import { inlineUnionsDoc } from "./types-inline-unions";
import { elseIfDoc, guardsDoc, ifDoc, ifLetDoc, ifOnlyDoc, ifValueDoc, matchDoc, matchValuesDoc, patternsDoc } from "./basics-if";

export const lessons: Record<string, LessonDoc> = {
  "reference/keywords": keywordsRefDoc,
  "reference/operators": operatorsRefDoc,
  "reference/literals": literalsRefDoc,
  "reference/built-in-methods": methodsRefDoc,
  "reference/built-in-types": typesRefDoc,
  "std/all-modules": stdlibRefDoc,
  ...stdModuleDocs,
  ...testedDocs,
  "reference/commands": commandsRefDoc,
  "reference/compiler-messages": messagesRefDoc,
  "start/kavach-home": homeDoc,
  "start/learning-paths": pathsDoc,
  "start/why-kavach": whyDoc,
  "start/what-kavach-does-for-you": smartDoc,
  "start/classic-mistakes-fixed": classicDoc,
  "start/mistakes-caught-before-a-run": mistakesDoc,
  "start/who-kavach-is-for": whoDoc,
  "start/faq": faqDoc,
  "start/coming-from-another-language": bridgeDoc,
  "start/coming-from-another-language/python": pythonDoc,
  "start/coming-from-another-language/javascript": javascriptDoc,
  "start/coming-from-another-language/cpp": cppDoc,
  "start/coming-from-another-language/rust": rustDoc,
  "start/coming-from-another-language/go": goDoc,
  "start/what-you-can-build": buildDoc,
  "start/what-a-program-is": programDoc,
  "start/the-terminal": terminalDoc,
  "start/install": installDoc,
  "start/your-first-program": firstProgramDoc,
  "start/reading-errors": errorsIntroDoc,

  "basics/syntax": syntaxDoc,
  "basics/syntax/source-files": sourceFilesDoc,
  "basics/syntax/the-main-function": mainFunctionDoc,
  "basics/syntax/blocks-are-values": blocksDoc,
  "basics/syntax/names": namesDoc,
  "basics/syntax/keywords": keywordsDoc,
  "basics/output": outputDoc,
  "basics/output/print": printDoc,
  "basics/output/how-values-print": valuesPrintDoc,
  "basics/output/debug": debugDoc,
  "basics/comments": commentsDoc,
  "basics/variables": variablesDoc,
  "basics/variables/const": constDoc,
  "basics/variables/let": letDoc,
  "basics/variables/changing-a-value": changeDoc,
  "basics/variables/destructuring": destructuringDoc,
  "basics/variables/tuple-assignment": tupleAssignDoc,
  "basics/variables/module-constants": moduleConstDoc,
  "basics/user-input": inputDoc,
  "basics/user-input/ask-for-text": askTextDoc,
  "basics/user-input/ask-for-a-number": askNumberDoc,
  "basics/user-input/ask-for-a-password": askPasswordDoc,
  "basics/data-types": dataTypesDoc,
  "basics/data-types/int": intDoc,
  "basics/data-types/sized-integers": sizedDoc,
  "basics/data-types/any-bit-width": bitsDoc,
  "basics/data-types/ranged-integers": rangeDoc,
  "basics/data-types/float-and-float32": floatDoc,
  "basics/data-types/decimal": decimalDoc,
  "basics/data-types/bigint": bigintDoc,
  "basics/data-types/bool": boolDoc,
  "basics/data-types/char": charDoc,
  "basics/data-types/converting-types": convertDoc,
  "basics/operators": operatorsDoc,
  "basics/operators/arithmetic": arithmeticDoc,
  "basics/operators/assignment": assignmentDoc,
  "basics/operators/comparison": comparisonDoc,
  "basics/operators/logical": logicalDoc,
  "basics/operators/precedence": precedenceDoc,
  "basics/strings": stringsDoc,
  "basics/strings/making-strings": makeStringsDoc,
  "basics/strings/interpolation": interpolationDoc,
  "basics/strings/joining": joinDoc,
  "basics/strings/length-and-characters": lengthDoc,
  "basics/strings/searching": searchDoc,
  "basics/strings/splitting": splitDoc,
  "basics/strings/tidying-and-padding": tidyDoc,
  "basics/strings/strings-to-numbers": toNumbersDoc,
  "basics/strings/text-views-and-builders": textViewsDoc,
  "basics/math": mathDoc,
  "basics/math/math-functions": mathFunctionsDoc,
  "basics/math/constants": constantsDoc,
  "basics/math/logarithms-and-exponents": logsDoc,
  "basics/math/rounding": roundingDoc,
  "basics/math/whole-numbers": wholeMathDoc,
  "basics/math/exact-numbers": exactDoc,
  "basics/booleans": booleansDoc,
  "basics/if-else": ifDoc,
  "basics/if-else/if": ifOnlyDoc,
  "basics/if-else/else-if": elseIfDoc,
  "basics/if-else/if-as-a-value": ifValueDoc,
  "basics/if-let": ifLetDoc,
  "basics/match": matchDoc,
  "basics/match/matching-values": matchValuesDoc,
  "basics/match/patterns": patternsDoc,
  "basics/match/guards": guardsDoc,
  "basics/for-loop": forDoc,
  "basics/for-loop/over-a-list": forListDoc,
  "basics/for-loop/over-a-range": forRangeDoc,
  "basics/for-loop/over-a-map": forMapDoc,
  "basics/for-loop/with-an-index": forIndexDoc,
  "basics/for-loop/repeat-n-times": forTimesDoc,
  "basics/while-loop": whileDoc,
  "basics/while-loop/while": whilePlainDoc,
  "basics/while-loop/endless-loops": whileEndlessDoc,
  "basics/break-continue": breakDoc,
  "basics/blocks-given-to-a-call": blockGivenDoc,

  "functions/functions": functionsDoc,
  "functions/functions/declaring": declaringDoc,
  "functions/functions/parameters": parametersDoc,
  "functions/functions/returning-a-value": returningDoc,
  "functions/named-arguments": namedDoc,
  "functions/named-arguments/named-arguments": namedArgsDoc,
  "functions/named-arguments/default-values": defaultsDoc,
  "functions/using-results": resultsDoc,
  "functions/lambdas": lambdasDoc,
  "functions/lambdas/writing-a-lambda": writingLambdaDoc,
  "functions/lambdas/dot-shorthand": dotDoc,
  "functions/functions-as-values": fnValuesDoc,
  "functions/recursion": recursionDoc,
  "functions/inout-parameters": inoutDoc,
  "functions/evaluation-order": orderDoc,
  "functions/signatures": signatureDoc,
  "functions/deprecating-a-function": deprecateDoc,

  "collections/lists": listsDoc,
  "collections/indexing-and-slicing": slicingDoc,
  "collections/grouping-and-statistics": groupingDoc,
  "collections/lists/making-a-list": makeListDoc,
  "collections/lists/reading-by-index": readListDoc,
  "collections/lists/changing-items": changeListDoc,
  "collections/lists/swapping-items": swapListDoc,
  "collections/lists/adding-and-removing": addRemoveDoc,
  "collections/lists/sorting": sortListDoc,
  "collections/lists/map-filter-sum": pipelineDoc,
  "collections/dicts": mapsDoc,
  "collections/dicts/making-a-dict": makeMapDoc,
  "collections/dicts/reading-a-value": readMapDoc,
  "collections/dicts/adding-and-changing": changeMapDoc,
  "collections/dicts/looping-over-a-dict": walkMapDoc,
  "collections/sets": setsDoc,
  "collections/sets/making-a-set": makeSetDoc,
  "collections/sets/adding-and-checking": checkSetDoc,
  "collections/collections-with-a-limit": capacityDoc,
  "collections/rings": ringDoc,
  "collections/tuples": tuplesDoc,
  "collections/nested-and-mixed-collections": nestedDoc,
  "collections/sorting": sortingDoc,
  "collections/sorting/numbers": sortNumbersDoc,
  "collections/sorting/text": sortTextDoc,
  "collections/sorting/by-a-key": sortKeyDoc,
  "collections/sorting/two-keys": sortTwoKeysDoc,

  "types/records": recordsDoc,
  "types/records/declaring": declareRecordDoc,
  "types/records/default-values": defaultsRecordDoc,
  "types/records/updating-with-with": withDoc,
  "types/methods": methodsDoc,
  "types/method-chains": chainsDoc,
  "types/extend": extendDoc,
  "types/unions": unionsDoc,
  "types/unions/declaring": declareUnionDoc,
  "types/unions/matching-a-union": matchUnionDoc,
  "types/unions/inline-unions": inlineUnionsDoc,
  "types/optionals": optionalsDoc,
  "types/optionals/what-an-optional-is": optionalWhatDoc,
  "types/optionals/reading-one-safely": optionalReadDoc,
  "types/anonymous-records": anonDoc,
  "types/generics": genericsDoc,
  "types/interfaces": interfacesDoc,
  "types/interface-values": interfaceValuesDoc,
  "types/operators-for-your-types": ownOperatorsDoc,
  "types/frozen-values": frozenDoc,
  "types/frozen-values/sealed-with-a-key": frozenKeyDoc,
  "types/distinct-types": distinctDoc,
  "types/matrices": matricesDoc,
  "types/classes-and-inheritance": classesDoc,
  "types/writing-types": writingTypesDoc,

  "errors/kinds-of-errors": errorKindsDoc,
  "errors/errors": errorsDoc,
  "errors/try": tryDoc,
  "errors/catch": catchDoc,
  "errors/matching-errors": matchErrorsDoc,
  "errors/the-error-catch-all": errorCatchAllDoc,
  "errors/adding-context": contextDoc,
  "errors/panics": panicsDoc,
  "errors/panics/panics": panicsWhatDoc,
  "errors/panics/when-a-program-stops": stopsDoc,
  "errors/watching-for-nan": nanDoc,
  "errors/contracts": contractsDoc,
  "errors/contracts/require": requireDoc,
  "errors/contracts/ensure": ensureDoc,
  "errors/contracts/invariant": invariantDoc,
  "errors/contracts/example": exampleDoc,
  "errors/contracts/how-they-are-checked": checkedDoc,
  "errors/testing": testingDoc,
  "errors/testing/tests-from-types": fromTypesDoc,
  "errors/testing/your-own-values": ownValuesDoc,
  "errors/testing/test-blocks": testBlocksDoc,
  "errors/testing/fakes": fakesDoc,

  "memory/values-not-references": valuesDoc,
  "memory/values-not-references/coming-from-javascript-and-python": fromJsPythonDoc,
  "memory/automatic-memory": automaticDoc,
  "memory/automatic-memory/memory-step-by-step": memoryStepsDoc,
  "memory/automatic-memory/how-it-stays-fast": fastDoc,
  "memory/automatic-memory/freed-immediately": freedDoc,
  "memory/shared-state": sharedDoc,
  "memory/arenas": arenasDoc,
  "memory/unsafe": unsafeDoc,
  "memory/hardware-registers": registersDoc,

  ...stdlibLessons,
  ...guideLessons,
  ...conceptLessons,

  "speed/how-kavach-is-fast": howFastDoc,
  "speed/loops-on-all-cores": coresDoc,
  "speed/byte-packed-lists": packedDoc,
  "speed/fast-sorting": radixDoc,
  "speed/as-data-grows": sizesDoc,
  "speed/native-executables": nativeDoc,
  "speed/gpu": gpuDoc,
  "speed/gpu/gpu-fn": gpuFnDoc,
  "speed/gpu/map-on-the-gpu": gpuMapDoc,
  "speed/gpu/records-and-two-lists": gpuRecordsDoc,
  "speed/gpu/same-results-as-the-cpu": gpuSameDoc,
  "speed/gpu/cpu-or-gpu": gpuWhereDoc,
  "speed/gpu/can-i-use-it-on-the-gpu": gpuCanDoc,
  "speed/gpu/sums-in-a-loop": gpuSumsDoc,
  "speed/gpu/drawing-triangles": gpuDrawDoc,
  "speed/gpu/choosing-a-gpu": gpuChooseDoc,
  "speed/gpu/use-cases": gpuUsesDoc,
  "networks/http": httpDoc,
  "networks/http/calling-an-api": httpCallDoc,
  "networks/http/serving": httpServeDoc,
  "networks/http/json-over-http": httpJsonDoc,
  "networks/http/sessions": httpSessionDoc,
  "networks/http/websockets-and-events": httpSocketsDoc,
  "networks/sockets": socketsDoc,
  "networks/sockets/tcp": tcpDoc,
  "networks/sockets/udp": udpDoc,
  "networks/sockets/tls": tlsDoc,
  "networks/sockets/timeouts": timeoutsDoc,
  "networks/grpc": grpcDoc,
  "networks/grpc/server-streaming": grpcServerStreamDoc,
  "networks/grpc/client-streaming": grpcClientStreamDoc,
  "networks/grpc/two-way-and-conversations": grpcTwoWayDoc,
  "networks/grpc/kavach-proto": grpcProtoDoc,
  "concurrency/tasks": tasksDoc,
  "concurrency/tasks/when-a-task-fails": taskFailsDoc,
  "concurrency/tasks-never-leak": leakDoc,
  "concurrency/many-things-at-once": manyDoc,
  "concurrency/channels": channelsDoc,
  "concurrency/channels/put-and-take": putTakeDoc,
  "concurrency/channels/many-senders": sendersDoc,
  "concurrency/channels/deadlocks": deadlockDoc,
  "concurrency/no-data-races": racesDoc,
  "concurrency/timeouts-and-cancellation": taskTimeoutsDoc,
  "concurrency/taking-turns": turnsDoc,
  "concurrency/how-tasks-run": howTasksRunDoc,
  "other-languages/calling-c": callingCDoc,
  "other-languages/calling-c/numbers": cNumbersDoc,
  "other-languages/calling-c/text": cTextDoc,
  "other-languages/calling-c/callbacks": cCallbacksDoc,
  "other-languages/calling-c/records": cRecordsDoc,
  "other-languages/calling-c/more-arguments": cDotsDoc,
  "other-languages/calling-c/libraries-loaded-while-running": cLoadedDoc,
  "other-languages/system-apis-from-c": systemApisDoc,
  "other-languages/system-apis-from-c/utf-16-text": cUtf16Doc,
  "other-languages/system-apis-from-c/calls-through-a-pointer": cPointerCallsDoc,
  "other-languages/system-apis-from-c/state-for-a-callback": cStateDoc,
  "other-languages/system-apis-from-c/c-variables": cVariablesDoc,
  "other-languages/system-apis-from-c/c-unions": cUnionsDoc,
  "other-languages/system-apis-from-c/records-given-to-callbacks": cRecordsBackDoc,
  "other-languages/a-library-for-any-language": libraryDoc,
  "other-languages/kavach-audit": kavachAuditDoc,
  "agents/capabilities": capabilitiesDoc,
  "agents/capabilities/uses": usesDoc,
  "agents/capabilities/default-capabilities": defaultCapsDoc,
  "agents/capabilities/pure-functions": pureDoc,
  "agents/capabilities/narrower-file-access": fsNarrowDoc,
  "agents/your-own-capabilities": ownCapsDoc,
  "agents/your-own-capabilities/declaring-a-capability": declareCapDoc,
  "agents/your-own-capabilities/implementing-one": implementCapDoc,
  "agents/your-own-capabilities/when-a-call-is-refused": refusedCapDoc,
  "agents/agents": agentsDoc,
  "agents/agents/declaring-an-agent": declareAgentDoc,
  "agents/agents/can": canDoc,
  "agents/agents/limit": limitDoc,
  "agents/agents/approve": approveDoc,
  "agents/agents/model": agentModelDoc,
  "agents/agents/settings": agentSettingsDoc,
  "agents/agents/the-order-of-checks": checksOrderDoc,
  "agents/agents/on-events": onDoc,
  "agents/running-an-agent": runningDoc,
  "agents/ask": askDoc,
  "agents/ask/typed-answers": typedAnswersDoc,
  "agents/ask/when-the-ai-fails": aiFailsDoc,
  "agents/ask/choosing-the-model": modelDoc,
  "agents/ask/providers": providersDoc,
  "agents/ask/usage-and-cost": costsDoc,
  "agents/ask/counting-tokens": countDoc,
  "agents/agent-modes": modesDoc,
  "agents/agent-modes/observe": observeDoc,
  "agents/agent-modes/suggest": suggestDoc,
  "agents/agent-modes/enforce": enforceDoc,
  "agents/agent-modes/dry-runs": dryRunDoc,
  "agents/audit-log": auditDoc,
  "agents/monitoring-agents": monitorDoc,
  "agents/durable-agents": durableDoc,
  "agents/durable-agents/limits-across-restarts": stateDoc,
  "agents/secrets": secretsDoc,
  "agents/secrets/secret-fields": secretFieldsDoc,
  "agents/secrets/secret-parameters": secretParamsDoc,
  "agents/secrets/secret-results": secretResultsDoc,
  "agents/secrets/reveal": revealDoc,
  "agents/agent-use-cases": useCasesDoc,
  "agents/agents-in-practice": practiceDoc,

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
  "tools/the-kavach-command/build": kavachBuildDoc,
  "tools/the-kavach-command/test": testDoc,
  "tools/the-kavach-command/check": checkDoc,
  "tools/the-kavach-command/fix": fixDoc,
  "tools/shipping-an-app": shipDoc,
  "tools/formatter": formatterDoc,
  "tools/editor-setup": editorDoc,
  "tools/small-files": smallFilesDoc,
  "tools/tools-for-ai": aiToolsDoc,
  "tools/tools-for-ai/outline": outlineDoc,
  "tools/tools-for-ai/query": queryDoc,
  "tools/tools-for-ai/context": aiContextDoc,
  "tools/tools-for-ai/mcp": mcpDoc,
  "tools/how-well-ai-writes-kavach": aiWritesDoc,
  "tools/project-layout": layoutDoc,
  "tools/settings": settingsDoc,
  "tools/environment-variables": envDoc,
  "tools/editions": editionsDoc,
  "tools/limits-and-sizes": limitsDoc,
};
