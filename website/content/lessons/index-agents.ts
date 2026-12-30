import type { LessonDoc } from "@/lib/chapter";
import { agentModelDoc } from "./agents-model";
import { agentSettingsDoc } from "./agents-settings";
import { monitorDoc } from "./agents-monitor";
import { practiceDoc } from "./agents-practice";
import { capabilitiesDoc, defaultCapsDoc, fsNarrowDoc, netNarrowDoc, pureDoc, usesDoc } from "./agents-capabilities";
import { bodyCapDoc, declareCapDoc, implementCapDoc, ownCapsDoc, refusedCapDoc, twoNamesDoc } from "./agents-own-capabilities";
import {
  agentsDoc, canDoc, checksOrderDoc, declareAgentDoc, limitDoc, onDoc, runningDoc,
} from "./agents-core";
import { approveDoc } from "./agents-approve";
import { agentTasksDoc } from "./agents-at-once";
import { promptsDoc } from "./agents-prompts";
import { durableDoc, stateDoc } from "./agents-durable";
import { controlsCliDoc, controlsCodeDoc, controlsDoc, lifecycleDoc } from "./agents-controls";
import { aiFailsDoc, askDoc, modelDoc, typedAnswersDoc } from "./agents-ai";
import { providersDoc } from "./agents-providers";
import { costsDoc } from "./agents-costs";
import { countDoc } from "./agents-count";
import {
  auditDoc, dryRunDoc, enforceDoc, modesDoc, observeDoc, suggestDoc,
} from "./agents-trust";
import { revealDoc, secretErrorsDoc, secretFieldsDoc, secretKeysDoc, secretParamsDoc, secretResultsDoc, secretsDoc } from "./agents-secrets";
import { secretTasksDoc } from "./agents-secrets-tasks";
import { secretTypesDoc } from "./agents-secrets-types";
import { pluginsDoc } from "./agents-plugins";
import { useCasesDoc } from "./agents-uses";

// The pages of Agents, by address. Spread into the registry in index.ts, as
// index-networks.ts is.
export const agentLessons: Record<string, LessonDoc> = {
  "agents/capabilities": capabilitiesDoc,
  "agents/capabilities/uses": usesDoc,
  "agents/capabilities/default-capabilities": defaultCapsDoc,
  "agents/capabilities/pure-functions": pureDoc,
  "agents/capabilities/narrower-file-access": fsNarrowDoc,
  "agents/capabilities/narrower-network-access": netNarrowDoc,
  "agents/your-own-capabilities": ownCapsDoc,
  "agents/your-own-capabilities/declaring-a-capability": declareCapDoc,
  "agents/your-own-capabilities/implementing-one": implementCapDoc,
  "agents/your-own-capabilities/methods-with-their-own-code": bodyCapDoc,
  "agents/your-own-capabilities/when-a-call-is-refused": refusedCapDoc,
  "agents/your-own-capabilities/two-of-one-name": twoNamesDoc,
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
  "agents/running-an-agent/agents-and-tasks-cores-programs": agentTasksDoc,
  "agents/ask": askDoc,
  "agents/ask/system-user-and-roles": promptsDoc,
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
  "agents/controlling-agents": controlsDoc,
  "agents/controlling-agents/from-code": controlsCodeDoc,
  "agents/controlling-agents/the-command-line": controlsCliDoc,
  "agents/controlling-agents/lifecycle-events": lifecycleDoc,
  "agents/secrets": secretsDoc,
  "agents/secrets/secret-fields": secretFieldsDoc,
  "agents/secrets/secret-of-any-type": secretTypesDoc,
  "agents/secrets/secret-parameters": secretParamsDoc,
  "agents/secrets/secret-results": secretResultsDoc,
  "agents/secrets/secrets-and-tasks": secretTasksDoc,
  "agents/secrets/reveal": revealDoc,
  "agents/secrets/keys-in-the-program": secretKeysDoc,
  "agents/secrets/errors-and-panics": secretErrorsDoc,
  "agents/plugins": pluginsDoc,
  "agents/agent-use-cases": useCasesDoc,
  "agents/agents-in-practice": practiceDoc,
};
