import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  EXECUTOR_STEPS,
  MANAGED_PLANNER_BLOCK,
  RESULT_HEADINGS,
} from '../src/core/foundation/init-blocks.js';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/** Collapse the block's line wrapping so a quoted sentence can be asserted. */
function flatten(text: string): string {
  return text.replace(/\s+/g, ' ').trim();
}

const STEP_2 =
  "2. Can't finish within your task's `scope`, or too big for one pass? Write what you need under `## Blocked` in `.run/results/<n>.md`, and exit without code.";

const PLANNER_RULE_BULLETS = [
  '- A file belongs to one task. Name files in `scope` rather than a broad glob. Globs resolve again at every audit, so a glob also captures files that later tasks create.',
  "- When a later task must extend another task's file, order that later task after the owner, put the file in its `scope` too, and name the shared file in the proposal. The watcher then recertifies the owner by itself when the owner's `verify` still passes.",
  "- Any other change to a done task's files halts the change until a human runs `osq retry`. Before each later task, the watcher re-hashes the resolved `scope` of every done task.",
  "- When a task reads what an outside program prints, run that program before you plan, save its real output in the change folder, and make it the test's fixture. A guessed format passes its own test and fails in use.",
  "- When an unlanded change already modifies a requirement this change modifies, put that change in `depends_on` and start from its text. A delta holds the requirement's whole text, so the one that archives last replaces the other's.",
];

describe('executor and planner wording', () => {
  it('executor step 2 tells a blocked executor what to write and to exit without code', () => {
    assert.equal(EXECUTOR_STEPS[1], STEP_2);
  });

  it('result headings place ## Blocked between ## Outside scope and ## Next', () => {
    assert.deepEqual(
      RESULT_HEADINGS.map(({ heading }) => heading),
      [
        '## Changed',
        '## Deviated',
        '## Missing context',
        '## Outside scope',
        '## Blocked',
        '## Next',
      ],
    );
    assert.equal(
      RESULT_HEADINGS.find(({ heading }) => heading === '## Blocked')?.purpose,
      'for the human: what you need before this task can be finished within its scope.',
    );
  });

  it('the managed planner block carries the five rule bullets and drops the retry line', () => {
    const block = flatten(MANAGED_PLANNER_BLOCK);

    for (const bullet of PLANNER_RULE_BULLETS) {
      assert.ok(block.includes(bullet), `must carry: ${bullet}`);
    }
    assert.equal(block.includes('list the expected `osq retry`'), false);
  });

  it('both PLANNER.md copies carry the five rule bullets', async () => {
    for (const relative of ['PLANNER.md', 'templates/PLANNER.md']) {
      const text = flatten(await fs.readFile(path.join(REPO_ROOT, relative), 'utf8'));
      for (const bullet of PLANNER_RULE_BULLETS) {
        assert.ok(text.includes(bullet), `${relative} must carry: ${bullet}`);
      }
    }
  });

  it('AGENTS.md carries the ## Blocked heading', async () => {
    const text = await fs.readFile(path.join(REPO_ROOT, 'AGENTS.md'), 'utf8');
    assert.ok(text.includes('## Blocked'));
  });
});
