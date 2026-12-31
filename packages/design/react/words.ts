/** The words the components share. A plain file, so code without components can use them too. */

/** What a colour says. It never says it alone: words stand beside it. */
export type Tone = 'neutral' | 'blue' | 'green' | 'amber' | 'red' | 'accent';

/** How far one step of a change is. */
export type StepState = 'waiting' | 'running' | 'done' | 'failed';
