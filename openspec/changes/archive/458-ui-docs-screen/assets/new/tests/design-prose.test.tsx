import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { Prose, plainWords } from '../packages/design/react/index.js';

const draw = (text: string): string =>
  renderToStaticMarkup(<Prose>{text}</Prose>).replace(/<\/?span>/g, '');

const TEXT = `## Decision

One paragraph with \`code\` and **a \`strong\` word**,
written over two lines.

### Steps

3. Read the file.
4. Then:
   - one,
     still one;
   - two.

   A last word.

| Layer | Knows |
| --- | --- |
| http | requests |

\`\`\`ts
const a = '**not strong**';
\`\`\`
`;

scenario('web-inspection', 'Written text drawn', { covers: draw }, async ({ run, then }) => {
  const html = run(TEXT);
  await then('`## Decision` is an `h3` and `### Steps` is an `h4`', () => {
    assert.match(html, /<h3>Decision<\/h3>/);
    assert.match(html, /<h4>Steps<\/h4>/);
  });
  await then('the two lines are one paragraph, with its code and its strong words marked', () =>
    assert.ok(
      html.includes(
        '<p>One paragraph with <code>code</code> and <b>a <code>strong</code> word</b>, written over two lines.</p>',
      ),
    ),
  );
  await then(
    'the numbered list starts at 3, and its second item holds a list and a paragraph',
    () =>
      assert.ok(
        html.includes(
          '<ol start="3"><li>Read the file.</li><li>Then:<ul><li>one, still one;</li><li>two.</li></ul><p>A last word.</p></li></ol>',
        ),
      ),
  );
  await then(
    'the table has one row of headings and one row of cells, and can be scrolled with the keyboard',
    () => {
      assert.match(html, /<section class="wide" aria-label="Table: Layer, Knows" tabindex="0">/i);
      assert.equal((html.match(/<th /g) ?? []).length, 2);
      assert.match(html, /<tbody><tr><td>http<\/td><td>requests<\/td><\/tr><\/tbody>/);
    },
  );
  await then('the fenced code is shown as it was written', () =>
    assert.ok(html.includes('<pre>const a = &#x27;**not strong**&#x27;;</pre>')),
  );
  await then('markup of any other kind stays as the words it was written in', () => {
    assert.equal(
      draw('<b>no</b> [link](x) *'),
      '<div class="osq-prose"><p>&lt;b&gt;no&lt;/b&gt; [link](x) *</p></div>',
    );
    assert.equal(plainWords('A **`strong`** word'), 'A strong word');
  });
});
