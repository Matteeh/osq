import { useState } from 'react';
import { Button } from '../react/index.js';
import { Basics } from './basics.js';
import { Demo } from './demo.js';
import { Forms } from './forms.js';
import { Section } from './parts.js';
import { Pieces } from './pieces.js';

/** Every component in every state. A new component or state goes here too. */
export function Gallery() {
  const [grey, setGrey] = useState(false);
  return (
    <main className="osq gallery">
      <h1 className="osq-title">osq design system</h1>
      <p className="osq-note">
        Every shared piece in every state. Sample data, nothing is saved. This page is not part of
        the shipped app.
      </p>
      <p className="osq-row">
        <Button
          onClick={() => {
            document.documentElement.style.filter = grey ? '' : 'grayscale(1)';
            setGrey(!grey);
          }}
        >
          {grey ? 'Show in colour' : 'Show in greyscale'}
        </Button>
        <span className="osq-note">
          If you can still tell every state apart, colour is not doing the work alone.
        </span>
      </p>
      <Section
        title="The same app in three frames"
        note="One component, three box sizes. The first two are how the app looks on a computer and a phone. The third is how a landing page could show it. Click around in any of them."
      >
        <div className="frame wide">
          <Demo />
        </div>
        <div className="frames">
          <div className="frame phone">
            <Demo />
          </div>
          <div className="frame hero">
            <Demo />
          </div>
        </div>
      </Section>
      <Basics />
      <Forms />
      <Pieces />
    </main>
  );
}
