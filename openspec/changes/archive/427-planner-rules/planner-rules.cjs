// Puts the new planner rules into every file that holds the managed planner
// block, and prints each one. Run it from the project root:
//   node openspec/changes/<this change>/planner-rules.cjs
const fs = require('node:fs');

const RULES = [
  [
    `- A file belongs to one task. Before each later task, the watcher re-hashes the
  resolved \`scope\` of every done task. When a later task must extend a file,
  order that later task after the owner, put the file in its \`scope\` too, and
  name the shared file in the proposal; the watcher then recertifies the owner
  by itself when the owner's \`verify\` still passes. Any other change to a done
  task's files halts the change until a human runs \`osq retry\`. Globs resolve again
  at every audit, so a broad glob also captures files that later tasks create.
`,
    `- A file belongs to one task. Name files in \`scope\` rather than a broad glob.
  Globs resolve again at every audit, so a glob also captures files that later
  tasks create.
- When a later task must extend another task's file, order that
  later task after the owner, put the file in its \`scope\` too, and
  name the shared file in the proposal. The watcher then recertifies the owner
  by itself when the owner's \`verify\` still passes.
- Any other change to a done task's files halts the change until a human runs
  \`osq retry\`. Before each later task, the watcher re-hashes the resolved
  \`scope\` of every done task.
- When a task reads what an outside program prints, run that program before you
  plan, save its real output in the change folder, and make it the test's
  fixture. A guessed format passes its own test and fails in use.
`,
  ],
  [
    "- Replacing a requirement's behavior is a REMOVED",
    `- When an unlanded change already modifies a requirement this change modifies,
  put that change in \`depends_on\` and start from its text. A delta holds the
  requirement's whole text, so the one that archives last replaces the other's.
- Replacing a requirement's behavior is a REMOVED`,
  ],
];

const GOLDEN = 'crates/features/init/tests/fixtures/golden';
const plain = (text) => text;
const template = (text) => text.replaceAll('`', '\\`');
const json = (text) => JSON.stringify(text).slice(1, -1);
const FILES = [
  ['src/core/foundation/init-blocks.ts', template],
  ['templates/PLANNER.md', plain],
  ['PLANNER.md', plain],
  ['crates/core/src/managed/planner-block.txt', plain],
  ['crates/features/doctor/tests/fixtures/managed/planner-block.txt', plain],
  ...fs
    .readdirSync(GOLDEN)
    .filter((name) => name.endsWith('.txt'))
    .map((name) => [`${GOLDEN}/${name}`, json]),
];

for (const [file, written] of FILES) {
  const before = fs.readFileSync(file, 'utf8');
  if (file.startsWith(GOLDEN) && !before.includes(written(RULES[0][0]))) continue;
  let after = before;
  for (const [from, to] of RULES) {
    const [head, tail, ...rest] = after.split(written(from));
    if (tail === undefined || rest.length > 0) throw new Error(`${file}: expected one place for: ${from}`);
    after = head + written(to) + tail;
  }
  fs.writeFileSync(file, after);
  console.log(file);
}
