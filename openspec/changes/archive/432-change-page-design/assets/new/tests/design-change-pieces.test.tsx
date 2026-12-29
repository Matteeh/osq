import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { ActionBar, Button, OpenNotice, Raw, TaskList } from '../packages/design/react/index.js';

function drawPieces(): string {
  return renderToStaticMarkup(
    <ActionBar>
      <OpenNotice tone="red" word="Red" title="removes requirements">
        Changes list
      </OpenNotice>
      <Raw>{'first <b>line</b>\nsecond line'}</Raw>
      <TaskList
        tasks={[
          {
            title: 'Write the test',
            state: 'failed',
            note: '2 attempts',
            more: <Button>Retry task 1</Button>,
          },
        ]}
      />
    </ActionBar>,
  );
}

scenario('web-inspection', 'Shared pieces drawn', { covers: drawPieces }, async ({ run, then }) => {
  const html = run();
  await then(
    'the notice is a closed `details` with its word and title in the `summary` and its text below it',
    () => {
      const notice = html.slice(html.indexOf('<details'), html.indexOf('</details>'));
      assert.doesNotMatch(notice, /<details[^>]*\sopen[=>]/);
      const [summary, text] = notice.split('</summary>');
      assert.ok(summary.includes('>Red<') && summary.includes('>removes requirements<'));
      assert.ok(text.includes('Changes list'));
    },
  );
  await then('the raw text keeps its line break, and markup in it is shown as text', () =>
    assert.ok(html.includes('first &lt;b&gt;line&lt;/b&gt;\nsecond line</pre>')),
  );
  await then('the task says its title, its state, its note and its button, in that order', () => {
    const words = html.slice(html.indexOf('<ul')).replace(/<[^>]*>/g, '|');
    assert.match(words, /Write the test\|+, failed\|+2 attempts\|+Retry task 1/);
  });
});
