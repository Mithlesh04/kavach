// The one-idea pages (decision 0047), by course key. A key in
// lib/course.ts without an entry here or in content/chapters stays off
// the site until it is written.

import type { LessonDoc } from "@/lib/chapter";
import { blockGivenDoc, breakDoc, whileDoc, whileEndlessDoc, whilePlainDoc } from "./basics-while";
import { forDoc, forIndexDoc, forListDoc, forMapDoc, forRangeDoc, forTimesDoc } from "./basics-for";
import { commentsDoc, debugDoc, outputDoc, printDoc, valuesPrintDoc } from "./basics-output";
import { blocksDoc, keywordsDoc, mainFunctionDoc, namesDoc, sourceFilesDoc, syntaxDoc } from "./basics-syntax";
import { reuseNamesDoc } from "./basics-names";
import { limitedTextDoc } from "./basics-strings-limit";
import { changeDoc, constDoc, destructuringDoc, letDoc, moduleConstDoc, tupleAssignDoc, variablesDoc } from "./basics-variables";
import { firstProgramDoc, homeDoc, smartDoc } from "./start";
import { chainsDoc, classesDoc, extendDoc } from "./types-oop";
import { ownOperatorsDoc } from "./types-operators";
import { agentModelDoc } from "./agents-model";
import { agentSettingsDoc } from "./agents-settings";
import { deprecateDoc } from "./functions-deprecate";
import { mistakesDoc } from "./start-mistakes";
import { classicDoc } from "./start-classic";
import { messageCodeDocs, messagesRefDoc } from "./reference-messages";
import { commandsRefDoc, keywordsRefDoc, literalsRefDoc, methodsRefDoc, operatorsRefDoc } from "./reference";
import { stdModuleDocs, stdlibRefDoc } from "./reference-std";
import { testedDocs } from "./reference-tested";
import { stdlibLessons } from "./index-stdlib";
import { toolsLessons } from "./index-tools";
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
import { memoryErrorDoc } from "./errors-memory";
import { unknownDoc } from "./types-unknown";
import { monitorDoc } from "./agents-monitor";
import { practiceDoc } from "./agents-practice";
import {
  coresDoc, howFastDoc, nativeDoc, packedDoc, radixDoc, sizesDoc,
} from "./speed";
import {
  leakDoc, manyDoc, racesDoc, taskFailsDoc, tasksDoc,
} from "./concurrency";
import { channelsDoc, deadlockDoc, putTakeDoc, selectDoc, sendersDoc } from "./concurrency-channels";
import { timeoutsDoc as taskTimeoutsDoc } from "./concurrency-timeouts";
import { howTasksRunDoc, priorityDoc, turnsDoc } from "./concurrency-running";
import { httpLessons } from "./index-networks";
import { quicDoc, socketOptionsDoc } from "./networks-quic";
import { ipDoc, unixSocketsDoc } from "./networks-unix";
import { streamsDoc } from "./collections-streams";
import { madeTypesDoc } from "./types-made";
import { frozenDoc, frozenKeyDoc } from "./types-frozen";
import { distinctDoc } from "./types-distinct";
import { columnsDoc } from "./types-columns";
import { withDoc } from "./types-with";
import { matricesDoc } from "./types-matrices";
import {
  grpcClientStreamDoc, grpcDoc, grpcProtoDoc, grpcServerStreamDoc, grpcTwoWayDoc, socketsDoc, tcpDoc, timeoutsDoc,
  tlsDoc, udpDoc,
} from "./networks-net";
import { sortingDoc, sortKeyDoc, sortNumbersDoc, sortTextDoc, sortTwoKeysDoc } from "./collections-sort";
import { swapListDoc } from "./collections-swap";
import { gpuCanDoc, gpuDoc, gpuMapDoc, gpuRecordsDoc, gpuSameDoc, gpuUsesDoc, gpuWhereDoc } from "./speed-gpu";
import { gpuFnDoc } from "./speed-gpu-fn";
import { gpuSumsDoc } from "./gpu-streams";
import { gpuChooseDoc } from "./speed-gpu-choose";
import { gpuDrawDoc } from "./speed-gpu-draw";
import { gpuKernelsDoc } from "./speed-gpu-kernels";
import { gpuFeaturesDoc } from "./speed-gpu-features";
import { gpuGroupsDoc } from "./speed-gpu-groups";
import { gpuGroupDoc, gpuTensorsDoc } from "./speed-gpu-tensors";
import { gpuTexturesDoc } from "./speed-gpu-textures";
import {
  capabilitiesDoc, declareCapDoc, defaultCapsDoc, fsNarrowDoc, implementCapDoc, netNarrowDoc, ownCapsDoc, pureDoc, refusedCapDoc, usesDoc,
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
import { pluginsDoc } from "./agents-plugins";
import { useCasesDoc } from "./agents-uses";
import {
  catchDoc, contextDoc, errorCatchAllDoc, errorsDoc, matchErrorsDoc, panicsDoc, panicsWhatDoc, stopsDoc, tryDoc,
} from "./errors";
import {
  contractsDoc, ensureDoc, exampleDoc, fakesDoc, fromTypesDoc, invariantDoc, ownValuesDoc,
  testingDoc,
} from "./contracts";
import { checkedDoc, contractPlacesDoc, requireDoc } from "./contracts-checked";
import { testBlocksDoc } from "./testing-blocks";
import { windowsInTestsDoc } from "./testing-windows";
import { testsReachingCDoc } from "./testing-c";
import { agentsInTestsDoc } from "./testing-agents";
import {
  anonDoc, declareRecordDoc, declareUnionDoc, defaultsRecordDoc, interfacesDoc, interfaceValuesDoc,
  matchUnionDoc, methodsDoc, recordsDoc, unionsDoc, writingTypesDoc,
} from "./types";
import { optionalReadDoc, optionalsDoc, optionalWhatDoc } from "./types-optionals";
import { genericsDoc } from "./types-generics";
import {
  addRemoveDoc, changeListDoc, listsDoc, makeListDoc, pipelineDoc, readListDoc, sortListDoc,
} from "./collections";
import {
  changeMapDoc, checkSetDoc, makeMapDoc, makeSetDoc, mapsDoc, readMapDoc, setsDoc, tuplesDoc, walkMapDoc,
} from "./collections-dicts-sets";
import { capacityDoc, ringDoc } from "./collections-limits";
import { slicingDoc } from "./collections-slicing";
import { groupingDoc } from "./collections-grouping";
import { nestedDoc } from "./collections-nested";
import {
  declaringDoc, defaultsDoc, fnValuesDoc, functionsDoc, namedArgsDoc, namedDoc, parametersDoc, recursionDoc, resultsDoc,
  returningDoc, signatureDoc,
} from "./functions";
import { dotDoc, lambdasDoc, writingLambdaDoc } from "./functions-lambdas";
import { inoutDoc } from "./functions-inout";
import { orderDoc } from "./functions-order";
import { containDoc } from "./errors-contain";
import { hooksDoc } from "./functions-hooks";
import { providedDoc } from "./functions-provide";
import { manyParamsDoc } from "./functions-params";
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
  ...messageCodeDocs,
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
  "basics/syntax/reusing-names": reuseNamesDoc,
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
  "basics/strings/text-with-a-limit": limitedTextDoc,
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
  "functions/hooks": hooksDoc,
  "functions/provided-values": providedDoc,
  "functions/any-number-of-parameters": manyParamsDoc,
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
  "collections/streams": streamsDoc,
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
  "types/types-made-from-other-types": madeTypesDoc,
  "types/generics": genericsDoc,
  "types/interfaces": interfacesDoc,
  "types/interface-values": interfaceValuesDoc,
  "types/unknown": unknownDoc,
  "types/operators-for-your-types": ownOperatorsDoc,
  "types/frozen-values": frozenDoc,
  "types/frozen-values/sealed-with-a-key": frozenKeyDoc,
  "types/distinct-types": distinctDoc,
  "types/column-layouts": columnsDoc,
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
  "errors/panics/containing-a-panic": containDoc,
  "errors/watching-for-nan": nanDoc,
  "errors/running-out-of-memory": memoryErrorDoc,
  "errors/contracts": contractsDoc,
  "errors/contracts/require": requireDoc,
  "errors/contracts/ensure": ensureDoc,
  "errors/contracts/invariant": invariantDoc,
  "errors/contracts/example": exampleDoc,
  "errors/contracts/how-they-are-checked": checkedDoc,
  "errors/contracts/where-contracts-go": contractPlacesDoc,
  "errors/testing": testingDoc,
  "errors/testing/tests-from-types": fromTypesDoc,
  "errors/testing/your-own-values": ownValuesDoc,
  "errors/testing/test-blocks": testBlocksDoc,
  "errors/testing/fakes": fakesDoc,
  "errors/testing/windows-in-tests": windowsInTestsDoc,
  "errors/testing/tests-that-reach-c": testsReachingCDoc,
  "errors/testing/agents-in-tests": agentsInTestsDoc,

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
  ...toolsLessons,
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
  "speed/gpu/textures": gpuTexturesDoc,
  "speed/gpu/choosing-a-gpu": gpuChooseDoc,
  "speed/gpu/lists-kept-on-the-gpu": gpuKernelsDoc,
  "speed/gpu/filtering-and-grouping": gpuGroupDoc,
  "speed/gpu/tensors-on-the-gpu": gpuTensorsDoc,
  "speed/gpu/gpu-features": gpuFeaturesDoc,
  "speed/gpu/groups-in-unsafe-kernels": gpuGroupsDoc,
  "speed/gpu/use-cases": gpuUsesDoc,
  ...httpLessons,
  "networks/sockets": socketsDoc,
  "networks/sockets/tcp": tcpDoc,
  "networks/sockets/udp": udpDoc,
  "networks/sockets/tls": tlsDoc,
  "networks/sockets/timeouts": timeoutsDoc,
  "networks/sockets/socket-options": socketOptionsDoc,
  "networks/sockets/unix-sockets": unixSocketsDoc,
  "networks/sockets/ip-addresses-and-networks": ipDoc,
  "networks/sockets/quic": quicDoc,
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
  "concurrency/waiting-on-several-channels": selectDoc,
  "concurrency/no-data-races": racesDoc,
  "concurrency/timeouts-and-cancellation": taskTimeoutsDoc,
  "concurrency/taking-turns": turnsDoc,
  "concurrency/how-tasks-run": howTasksRunDoc,
  "concurrency/thread-priority": priorityDoc,
  "agents/capabilities": capabilitiesDoc,
  "agents/capabilities/uses": usesDoc,
  "agents/capabilities/default-capabilities": defaultCapsDoc,
  "agents/capabilities/pure-functions": pureDoc,
  "agents/capabilities/narrower-file-access": fsNarrowDoc,
  "agents/capabilities/narrower-network-access": netNarrowDoc,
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
  "agents/plugins": pluginsDoc,
  "agents/agent-use-cases": useCasesDoc,
  "agents/agents-in-practice": practiceDoc,

};
