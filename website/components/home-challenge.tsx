import fs from "node:fs";
import path from "node:path";
import { ChallengePlay } from "./challenge-play";
import { codeLines } from "./code-block";

// The challenge at the top of the home page: a checked sample
// (content/samples/home/challenge.kav) whose one line, `const answers`, the
// visitor writes by playing the AI. The real compiler runs it in the
// browser, and the agent's own limit refuses.
const FILE = "content/samples/home/challenge.kav";

/** The line the visitor's answers replace. */
const ANSWERS = /^ {4}const answers = \[.*\]$/m;

export async function HomeChallenge() {
  const source = fs.readFileSync(path.join(process.cwd(), FILE), "utf8").replace(/\r\n/g, "\n").trimEnd();
  const lines = source.split("\n");
  const at = (what: string, test: (l: string) => boolean) => {
    const i = lines.findIndex(test);
    if (i < 0) throw new Error(`${FILE}: no line with ${what}`);
    return i;
  };
  if (!ANSWERS.test(source)) throw new Error(`${FILE}: no \`const answers = […]\` line to fill in`);
  return (
    <ChallengePlay
      source={source}
      html={await codeLines(source)}
      answersAt={at("the answers", (l) => ANSWERS.test(l))}
      rules={[
        { rule: "cents > 0 and cents <= 200_00", at: at("the limit for one refund", (l) => l.trim() === "cents > 0 and cents <= 200_00") },
        { rule: "sum(cents) <= 500_00 per day", at: at("the limit for a day", (l) => l.trim() === "sum(cents) <= 500_00 per day") },
      ]}
    />
  );
}
